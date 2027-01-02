//! Runtime types (RTI) in the lowering: recipes, the type of each
//! generic object and the `is`/`as` tests with type arguments.
//!
//! The design is dart2js's (`sdk/lib/_internal/js_runtime/lib/rti.dart`) and
//! lives in the runtime (`crates/runtime/src/types.rs`): a type is an id of a
//! canonical universe; the compiler describes each type by a **recipe**
//! (a short text, grammar in `types.rs`), which the runtime reads once — each
//! recipe has a lazy global (`dfr.<hash>`) and its getter
//! (`df.rti.<hash>`). A recipe with variables (`P<i>`: type parameter of the
//! class of the current code; `M<i>`: type argument of the current function)
//! is evaluated in the environment (`dartforge_rti_eval`: the type of `this` seen
//! as the class, and the tuple of the function).
//!
//! **Where the type is stored** (in the slot metadata, `Heap::metadata`):
//! at the creation of an instance of a generic class (the static type of the
//! creation, `C<T…>`), in collection literals with an element type, and in
//! closures (the signature). An object without a stored type has the raw type of the
//! class (`dynamic` arguments).
//!
//! **Where it is read:** `is`/`as`, `catch (e) on T`, type and
//! collection patterns with arguments. The test by class (`dartforge_is_subclass`)
//! stays where it is enough (a class without type arguments): there the answer is the
//! same and there is no type read.
//!
//! The classes that the recipes cite and their supertypes are registered at the
//! entry (`register_universe`), only when the program uses some recipe:
//! whoever does not use RTI pays nothing.

use super::fn_builder::FnBuilder;
use super::typed_entry::EntryCheck;
use crate::context::Context;
use crate::hir::*;
use dartforge_abi::image_symbols::RTI_START;
use dartforge_elements::model::{ClassId, Element};
use dartforge_frontend::ast::{self, TypeKind};
use dartforge_intern::SymbolId;
use dartforge_types::override_checks::Forwarder;
use dartforge_types::table::{Type as T, TypeId, TypeParamId, TypeParamOwner};
use std::collections::{BTreeSet, HashMap};

/// Heap class id of the `Type` object (`types.rs`, the type class constant).
pub const TYPE_CLASS: i64 = 0x3FFF_FF01;

/// The class `name` of `dart:core`.
fn core_class(ctx: &Context, name_str: &str) -> Option<ClassId> {
    let core = ctx.program.core?;
    let sym = ctx.interner.lookup(name_str)?;
    match ctx.program.lookup(core, sym)?.getter? {
        Element::Class(c) => Some(c),
        _ => None,
    }
}

/// `text` (a recipe written at level 0) with each bound variable `B<n>`
/// moved to `B<n + by>`, for a recipe placed under `by` enclosing generic
/// function binders; those below `from`, bound around the whole recipe, stay.
/// A name of a named parameter or record field (followed
/// by `:`) is left as it is.
fn shift_bound_levels(text: &str, from: usize, by: usize) -> String {
    if by == 0 || !text.contains('B') {
        return text.to_string();
    }
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len() + 4);
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let starts_token = i == 0 || matches!(bytes[i - 1], b'<' | b',' | b';' | b':');
        if c == b'B' && starts_token {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && bytes.get(j) != Some(&b':') {
                let n: usize = text[i + 1..j].parse().unwrap_or(0);
                out.push_str(&format!("B{}", if n < from { n } else { n + by }));
                i = j;
                continue;
            }
        }
        out.push(c as char);
        i += 1;
    }
    out
}

/// Stable hash (FNV-1a 64) of a recipe: the name of its global.
fn recipe_hash(r: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in r.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// A recipe and whether it has variables (`P<i>`/`M<i>`) to evaluate.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub text: String,
    pub variables: bool,
}

impl Recipe {
    /// The recipe reads a variable of the kind `letter`: `P`, the class's, or `M`, the
    /// function's. A name before `:`, of a named parameter or of a record field, is not
    /// one.
    pub(super) fn reads(&self, letter: char) -> bool {
        self.variables
            && self.text.split(['<', ',', ';', '>']).any(|part| {
                let ty = part.rsplit(':').next().unwrap_or(part);
                ty.strip_prefix(letter)
                    .is_some_and(|i| i.starts_with(|c: char| c.is_ascii_digit()))
            })
    }

    /// The recipe of `T?` for that of `T`.
    fn or_null(mut self) -> Recipe {
        match self.text.as_bytes().last() {
            // `Never?` is `Null`.
            Some(b'N') => self.text = "U".to_string(),
            Some(b'D' | b'V' | b'U' | b'?') => {}
            _ => self.text.push('?'),
        }
        self
    }
}

impl Context<'_> {
    /// The RTI id of a class: the heap class id for those of the program
    /// (and those from source); for those of the SDK, the range `0x2000_0000 +` the order of the
    /// stable path; `Object` is 0 (its heap class id).
    pub fn id_rti(&self, c: ClassId) -> i64 {
        if let Some(id) = self.class_id_of(c) {
            return i64::from(id);
        }
        if Some(c) == self.core.object_class {
            return 0;
        }
        self.sdk_rti_ids
            .get(&c)
            .map_or(0, |&k| 0x2000_0000 + i64::from(k))
    }

    /// The class of an RTI id (the inverse of `id_rti`).
    pub fn rti_id_class(&self, id: i64) -> Option<ClassId> {
        if id == 0 {
            return self.core.object_class;
        }
        if id >= 0x2000_0000 {
            let k = u32::try_from(id - 0x2000_0000).ok()?;
            return self
                .sdk_rti_ids
                .iter()
                .find(|(_, v)| **v == k)
                .map(|(c, _)| *c);
        }
        self.class_ids
            .iter()
            .position(|x| *x == Some(id as u32))
            .map(|i| ClassId(i as u32))
    }
}

/// What [`FnBuilder::write_type`] writes in place of type parameters.
#[derive(Default)]
struct Replacements<'r> {
    params: Option<&'r HashMap<TypeParamId, Recipe>>,
    /// The generic function binders around the type written: its own begin at
    /// this level, and so do those of the replacements.
    level: usize,
}

impl<'r> From<&'r HashMap<TypeParamId, Recipe>> for Replacements<'r> {
    fn from(params: &'r HashMap<TypeParamId, Recipe>) -> Self {
        Replacements {
            params: Some(params),
            level: 0,
        }
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Index of `p` in the type parameters of its owner, with the letter of the
    /// variable: `P` (class of the current code) or `M` (current function, or
    /// the class in a factory, where the arguments come in the tuple).
    fn variable_of(&self, p: TypeParamId) -> Option<(char, usize)> {
        // That of an enclosing generic closure (or the current one).
        if let Some(&(_, _, i)) = self.local_params.iter().rev().find(|(_, x, _)| *x == p) {
            return Some(('M', i));
        }
        match self.ctx.table.param(p).owner {
            TypeParamOwner::Class(c) => {
                let i = self
                    .ctx
                    .outline
                    .classes
                    .get(c.0 as usize)?
                    .type_params
                    .iter()
                    .position(|&x| x == p)?;
                // Those of an extension type always come in the tuple (there is no
                // object that keeps them).
                Some((
                    if self.class_by_tuple || self.ctx.is_extension_type(c) {
                        'M'
                    } else {
                        'P'
                    },
                    i,
                ))
            }
            // In the tuple of an extension member, the parameters of the extension
            // come before those of the member (`type_params_of`).
            TypeParamOwner::Function(f) => {
                let i = self
                    .ctx
                    .outline
                    .functions
                    .get(f.0 as usize)?
                    .type_params
                    .iter()
                    .position(|&x| x == p)?;
                let base = self.receiver_pattern(f.0 as usize).map_or(0, |(n, _)| n);
                Some(('M', base + i))
            }
            TypeParamOwner::Extension(e) => {
                let i = self
                    .ctx
                    .outline
                    .extensions
                    .get(e.0 as usize)?
                    .type_params
                    .iter()
                    .position(|&x| x == p)?;
                Some(('M', i))
            }
            _ => None,
        }
    }

    /// Where the current code finds the argument of `p`, or the name of `p` when it is
    /// not one of the parameters of this code (that of a generic function type).
    pub(super) fn place_of_type_parameter(&self, p: TypeParamId) -> String {
        match (self.ctx.table.get_param(p), self.variable_of(p)) {
            (_, Some((letter, i))) => format!("{letter}{i}"),
            (Some(data), None) => self.ctx.symbol_name(data.name).to_string(),
            (None, None) => "?".to_string(),
        }
    }

    /// Recipe of a type from `crates/types`.
    pub fn type_recipe(&self, t: TypeId) -> Recipe {
        let mut r = Recipe {
            text: String::new(),
            variables: false,
        };
        self.write_type(t, &mut Vec::new(), &Replacements::default(), &mut r);
        r
    }

    /// The recipe of `t` with the type parameters of `subst` replaced, all at
    /// once, by the given recipes: a replacement that mentions one of them
    /// (`o.f` with `o` a `C<List<T>>`, inside `C<T>`) is not replaced again.
    pub(super) fn substituted_type_recipe(
        &self,
        t: TypeId,
        subst: &HashMap<TypeParamId, Recipe>,
    ) -> Recipe {
        let mut r = Recipe {
            text: String::new(),
            variables: false,
        };
        self.write_type(t, &mut Vec::new(), &subst.into(), &mut r);
        r
    }

    /// The recipes of `args`, each the replacement of the parameter of
    /// `params` in its position.
    pub(super) fn replacements(
        &self,
        params: &[TypeParamId],
        args: &[TypeId],
    ) -> HashMap<TypeParamId, Recipe> {
        params
            .iter()
            .zip(args)
            .map(|(&p, &a)| (p, self.type_recipe(a)))
            .collect()
    }

    fn write_type(
        &self,
        t: TypeId,
        linked_set: &mut Vec<TypeParamId>,
        subst: &Replacements<'_>,
        r: &mut Recipe,
    ) {
        // An extension type is, at runtime, that of the representation.
        if matches!(self.ctx.table.get(t), T::ExtensionType { .. }) {
            let erased = self.ctx.erase(t);
            if erased != t {
                return self.write_type(erased, linked_set, subst, r);
            }
        }
        let nullable = self.ctx.table.get(t).is_declared_nullable();
        match self.ctx.table.get(t) {
            T::Dynamic => r.text.push('D'),
            T::Void => r.text.push('V'),
            T::Never => r.text.push('N'),
            T::Null => r.text.push('U'),
            // The class `Null` named as a type (`Null` as a type literal) is
            // the `Null` type itself: the same `Type` as `null.runtimeType`.
            T::Interface { class, .. } if Some(*class) == self.ctx.core.null_class => {
                r.text.push('U')
            }
            T::Interface { class, args, .. } => {
                r.text.push_str(&format!("C{}", self.ctx.id_rti(*class)));
                if !args.is_empty() {
                    r.text.push('<');
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            r.text.push(',');
                        }
                        self.write_type(*a, linked_set, subst, r);
                    }
                    r.text.push('>');
                }
            }
            T::FutureOr { arg, .. } => {
                r.text.push_str("O<");
                self.write_type(*arg, linked_set, subst, r);
                r.text.push('>');
            }
            // `X & B` (a promoted type variable) only exists in the static
            // analysis; reified, it is `X` itself (as in dart2js and in the
            // NORM of the inference specification).
            T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
                if let Some(s) = subst.params.and_then(|m| m.get(param)) {
                    // Under generic function binders (`TTT extends TT`), the
                    // replacement's bound variables move down as many levels.
                    let moved = shift_bound_levels(&s.text, subst.level, linked_set.len());
                    r.text.push_str(&moved);
                    r.variables |= s.variables;
                } else if let Some(i) = linked_set.iter().rposition(|x| x == param) {
                    r.text.push_str(&format!("B{}", subst.level + i));
                } else if let Some((letter, i)) = self.variable_of(*param) {
                    r.text.push_str(&format!("{letter}{i}"));
                    r.variables = true;
                } else {
                    r.text.push('D');
                }
            }
            T::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                let n = linked_set.len();
                linked_set.extend(type_params.iter().copied());
                r.text.push_str(&format!("F<{}", type_params.len()));
                self.write_bounds(type_params, linked_set, subst, r);
                r.text.push(';');
                self.write_type(*ret, linked_set, subst, r);
                r.text.push_str(&format!(";{};", positional.len()));
                for (i, p) in positional.iter().chain(optional.iter()).enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    self.write_type(*p, linked_set, subst, r);
                }
                r.text.push(';');
                for (i, (name_str, p, req)) in named.iter().enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    r.text.push_str(self.ctx.symbol_name(*name_str));
                    r.text.push(':');
                    self.write_type(*p, linked_set, subst, r);
                    if *req {
                        r.text.push('!');
                    }
                }
                r.text.push('>');
                linked_set.truncate(n);
            }
            T::Record {
                positional, named, ..
            } => {
                r.text.push_str("R<");
                for (i, p) in positional.iter().enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    self.write_type(*p, linked_set, subst, r);
                }
                r.text.push(';');
                for (i, (name_str, p)) in named.iter().enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    r.text.push_str(self.ctx.symbol_name(*name_str));
                    r.text.push(':');
                    self.write_type(*p, linked_set, subst, r);
                }
                r.text.push('>');
            }
            T::ExtensionType { .. } => r.text.push('D'),
        }
        let null_class = matches!(self.ctx.table.get(t),
            T::Interface { class, .. } if Some(*class) == self.ctx.core.null_class);
        if nullable
            && !null_class
            && !matches!(self.ctx.table.get(t), T::Dynamic | T::Void | T::Null)
        {
            r.text.push('?');
        }
    }

    /// The position in the tuple (`M<i>`) of the type parameter `sym` of a
    /// generic closure in scope (the innermost with that name).
    pub(super) fn local_type_index(&self, sym: SymbolId) -> Option<usize> {
        self.local_params
            .iter()
            .rev()
            .find(|(s, _, _)| *s == sym)
            .map(|&(_, _, i)| i)
    }

    /// The position in the tuple (`M<i>`) of the type parameter `sym` of the current
    /// function (the last with that name).
    pub(super) fn function_type_index(&self, sym: SymbolId) -> Option<usize> {
        (self.function_type_params.iter()).rposition(|&p| self.ctx.table.param(p).name == sym)
    }

    /// How many type arguments the current tuple carries: those of the function
    /// (and of the extension), those of the class in a factory, those of the enclosing generic
    /// closures. Zero without a tuple.
    pub(super) fn tuple_size(&self) -> usize {
        if self.type_tuple.is_none() {
            return 0;
        }
        let class = if self.class_by_tuple {
            self.class_params().len()
        } else {
            0
        };
        let locals = self
            .local_params
            .iter()
            .map(|&(_, _, i)| i + 1)
            .max()
            .unwrap_or(0);
        self.function_type_params.len().max(class).max(locals)
    }

    /// The names of the type parameters of the enclosing class (in order). None in an
    /// extension, where that class is the one of the receiver, and its names are out of
    /// scope.
    pub(super) fn class_params(&self) -> Vec<SymbolId> {
        if self.this_extension.is_some() {
            return Vec::new();
        }
        let Some(c) = self.enclosing_class else {
            return Vec::new();
        };
        self.ctx
            .outline
            .classes
            .get(c.0 as usize)
            .map(|d| {
                d.type_params
                    .iter()
                    .map(|&p| self.ctx.table.param(p).name)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Recipe of a type annotation of the code (`x is List<T>`), resolved
    /// through the scope: type variables of the function and of the class, the scope of the
    /// library (with a prefix). `None` when the name does not resolve.
    pub fn annotation_recipe(&self, a: &ast::TypeAnnotation) -> Option<Recipe> {
        let mut r = Recipe {
            text: String::new(),
            variables: false,
        };
        self.write_annotation(a, &mut Vec::new(), &mut r)?;
        Some(r)
    }

    /// Reified arguments of an annotated type, for the ABI of a redirecting
    /// factory. The recipe uses the environment of the source factory:
    /// `Impl<T>` needs to read `T` from the tuple it received.
    pub fn annotation_tuple(&mut self, a: &ast::TypeAnnotation) -> Option<Operand> {
        let TypeKind::Named { args, .. } = &a.kind else {
            return None;
        };
        if args.is_empty() {
            return None;
        }
        let args = args.clone();
        let mut r = Recipe {
            text: "L<".to_string(),
            variables: false,
        };
        for (i, arg) in args.iter().enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
            let sub = self.annotation_recipe(unit_ast.ty(*arg))?;
            r.text.push_str(&sub.text);
            r.variables |= sub.variables;
        }
        r.text.push('>');
        Some(self.recipe_rti(&r))
    }

    /// Recipe of a type variable in scope, by name: of the function (and of the
    /// extension), then of the class. `None` when `sym` is none of them. A
    /// member's own parameter shadows the extension's of the same name (the
    /// last of the tuple wins).
    pub fn type_variable_recipe(&self, sym: SymbolId) -> Option<Recipe> {
        let text = if let Some(i) = self.local_type_index(sym) {
            format!("M{i}")
        } else if let Some(i) = self.function_type_index(sym) {
            format!("M{i}")
        } else {
            let i = self.class_params().iter().position(|s| *s == sym)?;
            format!("{}{i}", if self.class_by_tuple { 'M' } else { 'P' })
        };
        Some(Recipe {
            text,
            variables: true,
        })
    }

    /// The last part of `name` when it names a type of `dart:core` or `dart:async`
    /// (`dynamic` and `Never`, without an element, included); empty for any other type: a
    /// program may declare its own `num`, `Null` or `Never`. The type variables come
    /// before, and are not looked at.
    pub fn core_type_name(&self, name: &[ast::Name]) -> &'c str {
        let (program, unit) = (self.ctx.program, self.unit_id);
        let (binding, last) = match name {
            [p, t] => (program.lookup_prefixed_in_unit(unit, p.sym, t.sym), t.sym),
            [t] => (program.lookup_in_unit(unit, t.sym), t.sym),
            _ => return "",
        };
        let text = self.ctx.symbol_name(last);
        let core = match binding.and_then(|b| b.getter) {
            None => matches!(text, "dynamic" | "Never"),
            Some(Element::Class(c)) => matches!(
                program.library(program.class(c).library).uri.as_str(),
                "dart:core" | "dart:async"
            ),
            Some(_) => false,
        };
        if core { text } else { "" }
    }

    /// The type argument `t` is written `dynamic` or `Object?`: the test by class is
    /// enough, whatever arguments the value has. Not a type variable of that name.
    pub fn is_top_argument(&self, t: &ast::TypeAnnotation) -> bool {
        let TypeKind::Named { name, args } = &t.kind else {
            return false;
        };
        let top = match self.core_type_name(name) {
            "dynamic" => true,
            "Object" => t.nullable,
            _ => false,
        };
        top && args.is_empty()
            && !(name.len() == 1 && self.type_variable_recipe(name[0].sym).is_some())
    }

    fn write_annotation(
        &self,
        a: &ast::TypeAnnotation,
        linked_set: &mut Vec<SymbolId>,
        r: &mut Recipe,
    ) -> Option<()> {
        let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
        match &a.kind {
            TypeKind::Void => r.text.push('V'),
            TypeKind::Named { name, args } => {
                let last_one = name.last()?;
                let core_name = self.core_type_name(name);
                let simple = name.len() == 1;
                if simple && let Some(i) = linked_set.iter().rposition(|s| *s == last_one.sym) {
                    r.text.push_str(&format!("B{i}"));
                } else if simple && let Some(i) = self.local_type_index(last_one.sym) {
                    r.text.push_str(&format!("M{i}"));
                    r.variables = true;
                } else if simple && let Some(i) = self.function_type_index(last_one.sym) {
                    r.text.push_str(&format!("M{i}"));
                    r.variables = true;
                } else if simple
                    && let Some(i) = self.class_params().iter().position(|s| *s == last_one.sym)
                {
                    r.text.push_str(&format!(
                        "{}{i}",
                        if self.class_by_tuple { 'M' } else { 'P' }
                    ));
                    r.variables = true;
                } else if core_name == "dynamic" {
                    r.text.push('D');
                } else if core_name == "Never" {
                    r.text.push('N');
                } else if core_name == "Null" {
                    r.text.push('U');
                } else if core_name == "FutureOr" {
                    r.text.push_str("O<");
                    match args.first() {
                        Some(x) => self.write_annotation(unit_ast.ty(*x), linked_set, r)?,
                        None => r.text.push('D'),
                    }
                    r.text.push('>');
                } else {
                    let lib = self.ctx.program.unit(self.unit_id).library;
                    let b = match &name[..] {
                        [p, t] => self.ctx.program.lookup_prefixed(lib, p.sym, t.sym),
                        _ => self.ctx.program.lookup(lib, last_one.sym),
                    }?;
                    match b.getter? {
                        // Extension type: the recipe of the representation, with
                        // the written arguments (like a typedef).
                        Element::Class(c) if self.ctx.is_extension_type(c) => {
                            let this = *self.ctx.te.this.get(&c)?;
                            let params = self
                                .ctx
                                .outline
                                .classes
                                .get(c.0 as usize)?
                                .type_params
                                .clone();
                            let mut sub = Recipe {
                                text: String::new(),
                                variables: false,
                            };
                            let mut strings = Vec::new();
                            for x in args.iter() {
                                sub.text.clear();
                                self.write_annotation(unit_ast.ty(*x), linked_set, &mut sub)?;
                                strings.push(sub.text.clone());
                            }
                            r.variables |= sub.variables;
                            if args.is_empty() {
                                for b in self.raw_arguments(&params, linked_set.len()) {
                                    r.variables |= b.variables;
                                    strings.push(b.text);
                                }
                            }
                            let mut target = self.type_recipe_under(
                                self.ctx.erase(this),
                                &params,
                                &strings,
                                linked_set.len(),
                            );
                            r.variables |= target.variables;
                            if a.nullable && !target.text.ends_with('?') {
                                target.text.push('?');
                            }
                            r.text.push_str(&target.text);
                            return Some(());
                        }
                        Element::Class(c) => {
                            r.text.push_str(&format!("C{}", self.ctx.id_rti(c)));
                            let params: &[TypeParamId] = (self.ctx.outline.classes)
                                .get(c.0 as usize)
                                .map_or(&[], |d| &d.type_params);
                            if !params.is_empty() {
                                r.text.push('<');
                                for (i, x) in args.iter().enumerate() {
                                    if i > 0 {
                                        r.text.push(',');
                                    }
                                    self.write_annotation(unit_ast.ty(*x), linked_set, r)?;
                                }
                                // `C` for `C<num>`, with `C<T extends num>`.
                                if args.is_empty() {
                                    let raw = self.raw_arguments(params, linked_set.len());
                                    for (i, b) in raw.iter().enumerate() {
                                        if i > 0 {
                                            r.text.push(',');
                                        }
                                        r.text.push_str(&b.text);
                                        r.variables |= b.variables;
                                    }
                                }
                                r.text.push('>');
                            }
                        }
                        Element::Typedef(td) => {
                            let data = self.ctx.outline.typedefs.get(td.0 as usize)?;
                            // The arguments of the typedef enter through the recipe of
                            // each one (sub-recipes written as text).
                            let mut sub = Recipe {
                                text: String::new(),
                                variables: false,
                            };
                            let mut strings = Vec::new();
                            for x in args.iter() {
                                sub.text.clear();
                                self.write_annotation(unit_ast.ty(*x), linked_set, &mut sub)?;
                                strings.push(sub.text.clone());
                            }
                            r.variables |= sub.variables;
                            // Without arguments, the instantiation to bounds
                            // (`TEST_TYPEDEF` for `TEST_TYPEDEF<T Function<T>(T)>`).
                            if args.is_empty() && !data.type_params.is_empty() {
                                for b in self.raw_arguments(&data.type_params, linked_set.len()) {
                                    r.variables |= b.variables;
                                    strings.push(b.text);
                                }
                            }
                            let mut target = self.type_recipe_under(
                                data.target_type,
                                &data.type_params,
                                &strings,
                                linked_set.len(),
                            );
                            r.variables |= target.variables;
                            if a.nullable {
                                target.text.push('?');
                            }
                            r.text.push_str(&target.text);
                            return Some(());
                        }
                        _ => return None,
                    }
                }
            }
            TypeKind::Function {
                return_type,
                type_params,
                parameters,
            } => {
                let n = linked_set.len();
                linked_set.extend(type_params.iter().map(|p| p.name.sym));
                r.text.push_str(&format!("F<{}", type_params.len()));
                if type_params.iter().any(|p| p.bound.is_some()) {
                    r.text.push(':');
                    // An absent bound is the implicit `Object?` (`write_bounds`).
                    let top = self.type_recipe(self.ctx.core.object_nullable).text;
                    for (i, p) in type_params.iter().enumerate() {
                        if i > 0 {
                            r.text.push(',');
                        }
                        match p.bound {
                            Some(b) => self.write_annotation(unit_ast.ty(b), linked_set, r)?,
                            None => r.text.push_str(&top),
                        }
                    }
                }
                r.text.push(';');
                match return_type {
                    Some(x) => self.write_annotation(unit_ast.ty(*x), linked_set, r)?,
                    None => r.text.push('D'),
                }
                let oblig = parameters
                    .iter()
                    .filter(|p| p.kind == ast::ParameterKind::Required)
                    .count();
                r.text.push_str(&format!(";{oblig};"));
                let mut first_one = true;
                for p in parameters
                    .iter()
                    .filter(|p| p.kind != ast::ParameterKind::Named)
                {
                    if !first_one {
                        r.text.push(',');
                    }
                    first_one = false;
                    match p.ty {
                        Some(x) => self.write_annotation(unit_ast.ty(x), linked_set, r)?,
                        None => r.text.push('D'),
                    }
                }
                r.text.push(';');
                let mut first_one = true;
                for p in parameters
                    .iter()
                    .filter(|p| p.kind == ast::ParameterKind::Named)
                {
                    if !first_one {
                        r.text.push(',');
                    }
                    first_one = false;
                    r.text.push_str(self.ctx.symbol_name(p.name?.sym));
                    r.text.push(':');
                    match p.ty {
                        Some(x) => self.write_annotation(unit_ast.ty(x), linked_set, r)?,
                        None => r.text.push('D'),
                    }
                    if p.required {
                        r.text.push('!');
                    }
                }
                r.text.push('>');
                linked_set.truncate(n);
            }
            TypeKind::Record { positional, named } => {
                r.text.push_str("R<");
                for (i, x) in positional.iter().enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    self.write_annotation(unit_ast.ty(*x), linked_set, r)?;
                }
                r.text.push(';');
                let mut fields: Vec<&(ast::Name, ast::TypeId)> = named.iter().collect();
                fields.sort_by_key(|(n, _)| self.ctx.symbol_name(n.sym).to_string());
                for (i, (n, x)) in fields.into_iter().enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    r.text.push_str(self.ctx.symbol_name(n.sym));
                    r.text.push(':');
                    self.write_annotation(unit_ast.ty(*x), linked_set, r)?;
                }
                r.text.push('>');
            }
        }
        // `Never?` is `Null` (NORM of the subtyping specification).
        if a.nullable && r.text.ends_with('N') {
            r.text.pop();
            r.text.push('U');
        }
        let is_nullable_by_itself = matches!(r.text.as_bytes().last(), Some(b'D' | b'V' | b'U'));
        if a.nullable && !is_nullable_by_itself {
            r.text.push('?');
        }
        Some(())
    }

    /// The type arguments of a generic type written without them, under
    /// `level` generic function binders: the instantiation to bounds.
    fn raw_arguments(&self, params: &[TypeParamId], level: usize) -> Vec<Recipe> {
        let mut recipes = self.bounds_instantiation(params);
        for r in &mut recipes {
            r.text = shift_bound_levels(&r.text, 0, level);
        }
        recipes
    }

    /// Recipe of `t` with the parameters `params` replaced by the recipes
    /// `args` (those of a typedef).
    pub(super) fn type_recipe_with(
        &self,
        t: TypeId,
        params: &[TypeParamId],
        args: &[String],
    ) -> Recipe {
        self.type_recipe_under(t, params, args, 0)
    }

    /// [`Self::type_recipe_with`] under `level` generic function binders, which
    /// `args` may mention.
    fn type_recipe_under(
        &self,
        t: TypeId,
        params: &[TypeParamId],
        args: &[String],
        level: usize,
    ) -> Recipe {
        // Without its argument, a parameter is `dynamic`: a typedef's is
        // neither of a class nor of a function.
        let subst: HashMap<TypeParamId, Recipe> = params
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let text = args.get(i).map_or("D", String::as_str).to_string();
                let variables = false;
                (p, Recipe { text, variables })
            })
            .collect();
        let subst = Replacements {
            params: Some(&subst),
            level,
        };
        let mut r = Recipe {
            text: String::new(),
            variables: false,
        };
        self.write_type(t, &mut Vec::new(), &subst, &mut r);
        r
    }

    /// The `Type` object of a core type written as an expression by its name alone.
    pub fn core_type_literal(&mut self, name: &str) -> Option<Operand> {
        let text = match name {
            "dynamic" => "D",
            "Never" => "N",
            "Null" => "U",
            _ => return None,
        };
        let typ = self.recipe_rti(&Recipe {
            text: text.to_string(),
            variables: false,
        });
        Some(self.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_object_type".to_string(),
                args: vec![(typ, Type::I64)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        ))
    }

    /// The type of the recipe, as `I64`, in the current environment.
    pub fn recipe_rti(&mut self, r: &Recipe) -> Operand {
        let h = recipe_hash(&r.text);
        // The same recipe may appear in the program and in several libraries of the
        // SDK. Each library has its own lazy cache; distinct
        // names avoid multiple definitions in the ThinLTO link.
        let lib = self.ctx.program.unit(self.unit_id).library;
        let owner = crate::context::escape_str(&self.ctx.library_name(lib));
        let getter = format!("df.rti.{h}.{owner}");
        let global = format!("dfr.{h}.{owner}");
        if !self.done_entries.contains(&getter) {
            self.done_entries.insert(getter.clone());
            let mut g = FnBuilder::new(
                self.ctx,
                self.unit_id,
                getter.clone(),
                "rti".to_string(),
                Type::I64,
            );
            let ok = g.emit(
                Instruction::LoadGlobal {
                    symbol: format!("{global}$ok"),
                    ty: Type::I8,
                },
                Type::I8,
            );
            let ready = g.emit(
                Instruction::ICmp(ICmpOp::Ne, ok, Operand::Constant(Constant::Int(0))),
                Type::I1,
            );
            let b_ready = g.new_block();
            let b_read = g.new_block();
            g.terminate(Terminator::CondBranch {
                cond: ready,
                then_block: b_ready,
                else_block: b_read,
            });
            g.set_block(b_ready);
            let v = g.emit(
                Instruction::LoadGlobal {
                    symbol: global.clone(),
                    ty: Type::I64,
                },
                Type::I64,
            );
            g.terminate(Terminator::Return(Some(v)));
            g.set_block(b_read);
            let s = g.emit(
                Instruction::Const(Constant::String(r.text.clone())),
                Type::Ref,
            );
            let t = g.emit(
                Instruction::CallRuntime {
                    name: "dartforge_rti_recipe".to_string(),
                    args: vec![(s, Type::Ref)],
                    ret_ty: Type::I64,
                },
                Type::I64,
            );
            g.emit(
                Instruction::StoreGlobal {
                    symbol: global.clone(),
                    val: t.clone(),
                    ty: Type::I64,
                    root: None,
                },
                Type::Void,
            );
            g.emit(
                Instruction::StoreGlobal {
                    symbol: format!("{global}$ok"),
                    val: Operand::Constant(Constant::Int(1)),
                    ty: Type::I8,
                    root: None,
                },
                Type::Void,
            );
            g.terminate(Terminator::Return(Some(t)));
            if self.ctx.arc_memory {
                self.arc_rti_caches.insert(global.clone());
            }
            self.extra_globals.push((0, Type::I64, global.clone()));
            self.absorb(g);
        }
        let base = if self.ctx.arc_memory || self.is_terminated() {
            self.emit(
                Instruction::CallStatic {
                    symbol: getter,
                    args: Vec::new(),
                    ret_ty: Type::I64,
                },
                Type::I64,
            )
        } else {
            // The read of the cache inline, the getter only the first time: the
            // call per use (a `List.[]=` covariance check, 8% of a sort of
            // objects) cost more than the flag and the two loads of the area.
            let ok = self.emit(
                Instruction::LoadGlobal {
                    symbol: format!("{global}$ok"),
                    ty: Type::I8,
                },
                Type::I8,
            );
            let ready = self.emit(
                Instruction::ICmp(ICmpOp::Ne, ok, Operand::Constant(Constant::Int(0))),
                Type::I1,
            );
            let b_ready = self.new_block();
            let b_first = self.new_block();
            let b_end = self.new_block();
            self.terminate(Terminator::CondBranch {
                cond: ready,
                then_block: b_ready,
                else_block: b_first,
            });
            self.set_block(b_ready);
            let cached = self.emit(
                Instruction::LoadGlobal {
                    symbol: global.clone(),
                    ty: Type::I64,
                },
                Type::I64,
            );
            self.terminate(Terminator::Branch(b_end));
            self.set_block(b_first);
            let first = self.emit(
                Instruction::CallStatic {
                    symbol: getter,
                    args: Vec::new(),
                    ret_ty: Type::I64,
                },
                Type::I64,
            );
            self.terminate(Terminator::Branch(b_end));
            self.set_block(b_end);
            self.emit(
                Instruction::Phi {
                    incoming: vec![(b_ready, cached), (b_first, first)],
                    ty: Type::I64,
                },
                Type::I64,
            )
        };
        if !r.variables {
            return base;
        }
        let this = if self.class_by_tuple {
            Operand::Constant(Constant::Null)
        } else {
            self.this_param
                .clone()
                .map_or(Operand::Constant(Constant::Null), |t| {
                    self.coerce(t, Type::Ref)
                })
        };
        let class = self.enclosing_class.map_or(0, |c| self.ctx.id_rti(c));
        let tuple = self
            .type_tuple
            .clone()
            .unwrap_or(Operand::Constant(Constant::Int(0)));
        self.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_eval".to_string(),
                args: vec![
                    (base, Type::I64),
                    (this, Type::Ref),
                    (Operand::Constant(Constant::Int(class)), Type::I64),
                    (tuple, Type::I64),
                ],
                ret_ty: Type::I64,
            },
            Type::I64,
        )
    }

    /// The type `t` from `crates/types`, as `I64`, in the current environment.
    pub fn type_rti(&mut self, t: TypeId) -> Operand {
        let r = self.type_recipe(t);
        self.recipe_rti(&r)
    }

    /// Stores the runtime type of an object (`Ref`).
    pub fn define_rti(&mut self, obj: Operand, ty: Operand) {
        self.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_set".to_string(),
                args: vec![(obj, Type::Ref), (ty, Type::I64)],
                ret_ty: Type::Void,
            },
            Type::Void,
        );
    }

    /// Stores in `obj` the static type `t` when it says something that the class
    /// does not say (it has type arguments, or it is a function type).
    pub fn define_rti_if_generic(&mut self, obj: Operand, t: TypeId) {
        let useful = match self.ctx.table.get(t) {
            T::Interface { args, .. } => args.iter().any(|a| *a != self.ctx.core.dynamic_),
            T::Function { .. } => true,
            _ => false,
        };
        if useful {
            let ty = self.type_rti(t);
            self.define_rti(obj, ty);
        }
    }

    /// The collection literal `l` with the static type of the expression (when the
    /// literal did not terminate the block).
    pub fn literal_rti(&mut self, l: Operand, expr: ast::ExprId) -> Operand {
        if !self.is_terminated()
            && self.operand_type(&l) == Type::Ref
            && let Some(t) = self.ctx.get_type(self.unit_id, expr)
        {
            self.define_rti_if_generic(l.clone(), t);
        }
        l
    }

    /// `op is <ty>` (I1) through the RTI.
    pub fn test_rti(&mut self, op: Operand, ty: Operand) -> Operand {
        let v = self.coerce(op, Type::Ref);
        let r = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_e".to_string(),
                args: vec![(v, Type::Ref), (ty, Type::I64)],
                ret_ty: Type::I8,
            },
            Type::I8,
        );
        self.emit(
            Instruction::ICmp(ICmpOp::Ne, r, Operand::Constant(Constant::Int(0))),
            Type::I1,
        )
    }

    /// `op as <ty>` through the RTI: a pending `TypeError` if it fails.
    pub fn cast_rti(&mut self, op: Operand, ty: Operand) {
        self.cast_rti_in(op, ty, CastContext::How);
    }

    /// [`Self::cast_rti`] with the context that gives the end of the VM's message.
    ///
    /// The check goes first through `is` (`dartforge_rti_e`, which the emitter
    /// turns into the use-site cache, `emit_rti_test_cached`: three loads and
    /// two compares on a hit) in every context; only the failure path calls
    /// `dartforge_rti_as_with_context`, which decides with the same test
    /// (`test_without_value` + `value_key`, the same memo) and builds the
    /// `TypeError` with the VM's text — so `null` still fails a non-nullable
    /// `as` there, with the same message. Before, only the parameter context
    /// tested first; `v as Map<String, dynamic>` was an unconditional call to
    /// the runtime (661 instructions) per element of a JSON loop. The name
    /// of the parameter is also only built on the failure path (before, every
    /// covariant or dynamic entry — the `[]=` of `_List`, the adapters of the
    /// method table — paid a `dartforge_string_new` per parameter on each call).
    pub fn cast_rti_in(&mut self, op: Operand, ty: Operand, context: CastContext) {
        let v = self.coerce(op, Type::Ref);
        let ok = self.test_rti(v.clone(), ty.clone());
        let b_fail = self.new_block();
        let b_end = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: ok,
            then_block: b_end,
            else_block: b_fail,
        });
        self.set_block(b_fail);
        let (code, name_str) = match context {
            CastContext::How => (0, Operand::Constant(Constant::Null)),
            CastContext::Implicit => (1, Operand::Constant(Constant::Null)),
            CastContext::Parameter(n) => (
                2,
                self.emit(Instruction::Const(Constant::String(n)), Type::Ref),
            ),
        };
        self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_rti_as_with_context".to_string(),
                args: vec![
                    (v, Type::Ref),
                    (ty, Type::I64),
                    (Operand::Constant(Constant::Int(code)), Type::I64),
                    (name_str, Type::Ref),
                ],
                ret_ty: Type::Void,
            },
            Type::Void,
        );
        if !self.is_terminated() {
            self.terminate(Terminator::Branch(b_end));
        }
        self.set_block(b_end);
    }

    /// At the entry of a dynamic call (tear-off, adapter of the method
    /// table), checks each argument against the type of the parameter before
    /// converting it, like the VM: "type 'S' is not a subtype of type 'T' of
    /// 'name'". The parameters of a class, function, record or `FutureOr`
    /// type and the class covariant ones; the others (`dynamic`, `Object?`
    /// and type parameters of the function) keep the usual conversion.
    pub fn check_entry_arguments(&mut self, fid: usize, vals: &[Operand]) {
        self.check_entry_arguments_with(fid, vals, false);
    }

    /// [`Self::check_entry_arguments`]; at the typed entry
    /// (`only_covariants`, `typed_entry.rs`), only the covariant
    /// parameters: the static caller already guaranteed the others.
    pub fn check_entry_arguments_with(
        &mut self,
        fid: usize,
        vals: &[Operand],
        only_covariants: bool,
    ) {
        // With the type arguments of the call (`check_method_type_arguments`).
        if self.generic_function(fid) && !self.ctx.outline.functions[fid].type_params.is_empty() {
            return;
        }
        for check in self.entry_checks(fid, only_covariants) {
            // Without type parameters there are no bounds.
            let EntryCheck::Parameter(i) = check else {
                continue;
            };
            let Some(v) = vals.get(i) else { continue };
            let (ty, name) = self.parameter_check(fid, i);
            if !super::typed_entry::checked_at_entry(self.ctx, fid, ty) {
                continue;
            }
            let ty = self.parameter_rti(fid, i, ty);
            self.cast_rti_in(v.clone(), ty, CastContext::Parameter(name));
        }
    }

    fn entry_checks(&self, fid: usize, only_covariants: bool) -> Vec<EntryCheck> {
        let created_in = self.forwarder.map(|m| m.class).or(self.created_in);
        super::typed_entry::entry_checks(self.ctx, fid, created_in, only_covariants)
    }

    /// The runtime type that the argument of the parameter `i` of `fid`, of type
    /// `ty`, is checked against.
    fn parameter_rti(&mut self, fid: usize, i: usize, ty: TypeId) -> Operand {
        let mut recipe = self.type_recipe(self.combined_parameter(fid, i).unwrap_or(ty));
        if (self.forwarder).is_some_and(|m| self.omitted_is_null(m.class, fid, i)) {
            recipe = recipe.or_null();
        }
        self.recipe_rti(&recipe)
    }

    /// Here, in the method that passes `fid` to `noSuchMethod`: its function type, the
    /// one of the combined member, and the class whose type parameters it has.
    pub(super) fn combined_type(&self, fid: usize) -> Option<(ClassId, &'c T)> {
        let made = (self.forwarder).filter(|m| m.function.0 as usize == fid)?;
        Some((made.class, self.ctx.table.get(made.ty?)))
    }

    /// The type of the parameter `i` of `fid` in [`Self::combined_type`].
    pub(super) fn combined_parameter(&self, fid: usize, i: usize) -> Option<TypeId> {
        let (
            _,
            T::Function {
                positional,
                optional,
                named,
                ..
            },
        ) = self.combined_type(fid)?
        else {
            return None;
        };
        let parameter = self.ctx.outline.functions[fid].parameters.get(i);
        match parameter.filter(|p| p.kind == ast::ParameterKind::Named) {
            Some(p) => (named.iter())
                .find(|(n, _, _)| Some(*n) == p.external_name)
                .map(|(_, t, _)| *t),
            None => positional.iter().chain(optional.iter()).nth(i).copied(),
        }
    }

    /// What `fid` returns in [`Self::combined_type`].
    pub(super) fn combined_return(&self, fid: usize) -> Option<TypeId> {
        match self.combined_type(fid)?.1 {
            T::Function { ret, .. } => Some(*ret),
            _ => None,
        }
    }

    /// The type parameters of the generic method `fid`: here, in the method that passes it
    /// to `noSuchMethod`, those of the combined member, with its bounds.
    pub(super) fn method_type_params(&self, fid: usize) -> Vec<TypeParamId> {
        match self.combined_type(fid) {
            Some((_, T::Function { type_params, .. })) => type_params.to_vec(),
            _ => self.ctx.outline.functions[fid].type_params.to_vec(),
        }
    }

    /// The parameter `i` of `fid` takes `null` whatever its type is, in the method made
    /// for class `c` that passes the call to `noSuchMethod`: an optional one without a
    /// default is `null` when it is omitted. Not a covariant one, whose type is checked
    /// (`_createNoSuchMethodForwarder` of the CFE).
    fn omitted_is_null(&self, c: ClassId, fid: usize, i: usize) -> bool {
        let p = &self.ctx.outline.functions[fid].parameters[i];
        p.kind != ast::ParameterKind::Required
            && !p.required
            && (self.ast_parameters(fid).and_then(|(_, p)| p.get(i)))
                .is_some_and(|p| p.default_value.is_none())
            && !super::typed_entry::covariant_in_forwarder(self.ctx, c, fid, i)
    }

    /// The type of the parameter `i` of `fid`, and its name in the message.
    fn parameter_check(&self, fid: usize, i: usize) -> (TypeId, String) {
        let p = &self.ctx.outline.functions[fid].parameters[i];
        let name = p.name.map(|n| self.ctx.symbol_name(n).to_string());
        (p.ty, name.unwrap_or_default())
    }

    /// In the entry of a tear-off of the constructor `fid`: checks each argument
    /// against the type of its parameter, as the VM does in a dynamic call. The
    /// class created (`concrete`, a mixin application, or the constructor's own)
    /// has the type arguments `class_args`, recipes over the current tuple.
    pub(super) fn check_constructor_arguments(
        &mut self,
        fid: usize,
        concrete: Option<ClassId>,
        class_args: &[String],
        vals: &[Operand],
    ) {
        let Some(owner) = self.ctx.program.functions[fid].class else {
            return;
        };
        // The parameters are written in the constructor's class: its type
        // arguments, seen from the mixin application that forwards it.
        let mut args = class_args.to_vec();
        let mut c = concrete.unwrap_or(owner);
        while c != owner {
            let data = &self.ctx.outline.classes[c.0 as usize];
            let Some(T::Interface {
                class, args: up, ..
            }) = data.supertype.map(|t| self.ctx.table.get(t))
            else {
                return;
            };
            args = up
                .iter()
                .map(|&a| self.type_recipe_with(a, &data.type_params, &args).text)
                .collect();
            c = *class;
        }
        // The omitted optional parameter of a redirecting factory takes the
        // default of the target, which may be `null` whatever its own type
        // (`factory P.r({int z}) = P;` with `P({z})`).
        let redirects = self.redirected_target(fid).is_some();
        let class_params = &self.ctx.outline.classes[owner.0 as usize].type_params;
        let checks: Vec<(Recipe, String)> = self.ctx.outline.functions[fid]
            .parameters
            .iter()
            .map(|p| {
                let name = p.name.map(|n| self.ctx.symbol_name(n).to_string());
                let mut recipe = self.argument_recipe(p.ty, class_params, &args);
                if redirects && !p.required && p.kind != ast::ParameterKind::Required {
                    recipe = recipe.or_null();
                }
                (recipe, name.unwrap_or_default())
            })
            .collect();
        for ((recipe, name), v) in checks.into_iter().zip(vals) {
            self.check_argument(recipe, name, v);
        }
    }

    /// The recipe of the parameter type `t` with `params` replaced by `args`,
    /// recipes over the current tuple.
    pub(super) fn argument_recipe(
        &self,
        t: TypeId,
        params: &[TypeParamId],
        args: &[String],
    ) -> Recipe {
        let t = self.ctx.erase(t);
        let mut r = self.type_recipe_with(t, params, args);
        r.variables |= self.type_recipe_with(t, params, &[]).text != r.text;
        r
    }

    /// The argument `v` of the parameter `name` against its type `recipe`.
    pub(super) fn check_argument(&mut self, recipe: Recipe, name: String, v: &Operand) {
        let top = self.type_recipe(self.ctx.core.object_nullable).text;
        if matches!(recipe.text.as_str(), "D" | "V") || recipe.text == top {
            return;
        }
        let ty = self.recipe_rti(&recipe);
        self.cast_rti_in(v.clone(), ty, CastContext::Parameter(name));
    }

    /// In the uniform entry of the generic method `fid`, with the call's type
    /// argument tuple: checks each parameter with the method's own
    /// type variables (`S x` of `m<S>`) and those of the class (`R f(E x)` of
    /// `map<R>`), in place of [`Self::check_entry_arguments`] — a dynamic call
    /// is checked against the instantiation it passes, like the VM's dynamic
    /// entry —, and the type arguments against their bounds, unless the caller knows
    /// that they fit (`passed`: the ones of the call, zero without them). At the typed
    /// entry (`only_covariants`), only what is covariant.
    pub fn check_method_type_arguments(
        &mut self,
        fid: usize,
        vals: &[Operand],
        recv: Option<Operand>,
        tuple: Operand,
        passed: Option<Operand>,
        only_covariants: bool,
    ) {
        let checks = self.entry_checks(fid, only_covariants);
        if checks.is_empty() {
            return;
        }
        self.with_member_type_context(fid, recv, Some(tuple), |b| {
            let params = b.method_type_params(fid);
            let mut checks = checks.into_iter().peekable();
            while let Some(check) = checks.next() {
                let i = match check {
                    EntryCheck::Parameter(i) => i,
                    EntryCheck::Bound(i) => {
                        let mut bounded = vec![params[i]];
                        while let Some(&EntryCheck::Bound(i)) = checks.peek() {
                            bounded.push(params[i]);
                            checks.next();
                        }
                        if let Some(passed) = passed.clone() {
                            b.check_passed_type_argument_bounds(passed, &params, &bounded);
                        }
                        continue;
                    }
                };
                if let Some(v) = vals.get(i) {
                    let (ty, name) = b.parameter_check(fid, i);
                    let rti = b.parameter_rti(fid, i, ty);
                    b.cast_rti_in(v.clone(), rti, CastContext::Parameter(name));
                }
            }
        });
    }

    /// In the entry of a constructor tear-off whose function type has the type
    /// parameters `params`: the type arguments of the call (`own`, the hidden
    /// slot) checked against their bounds, or the instantiation to bounds when it
    /// passed none. They become the current tuple.
    pub(super) fn constructor_type_arguments(
        &mut self,
        own: Operand,
        params: &[TypeParamId],
    ) -> Operand {
        let tuple = self.arguments_or_bounds(params, own.clone());
        self.type_tuple = Some(tuple.clone());
        // They are read by identity: a bound may name another one (`B extends
        // List<A>`), and there is no receiver to read those of the class from.
        let scope = params.iter().enumerate();
        let scope = scope.map(|(i, &p)| (self.ctx.table.param(p).name, p, i));
        let saved = std::mem::replace(&mut self.local_params, scope.collect());
        self.check_passed_type_argument_bounds(own, params, params);
        self.local_params = saved;
        tuple
    }

    /// [`Self::tuple_or_bounds`] in the type of the receiver `recv` of the
    /// method `fid` (the bounds that use the class's type parameters).
    pub fn tuple_or_bounds_of(&mut self, fid: usize, own: Operand, recv: &Operand) -> Operand {
        if self.ctx.program.functions[fid]
            .class
            .is_none_or(|c| self.ctx.is_extension_type(c))
        {
            return self.tuple_or_bounds(fid, own);
        }
        let saved = (self.this_param.replace(recv.clone()), self.enclosing_class);
        self.enclosing_class = match self.combined_type(fid) {
            Some((class, _)) => Some(class),
            None => self.ctx.program.functions[fid].class,
        };
        let t = self.tuple_or_bounds(fid, own);
        (self.this_param, self.enclosing_class) = saved;
        t
    }

    /// The type argument tuple a call of the generic function `fid` passed
    /// (`own`), or, when it passed none, the instantiation to bounds of `fid`'s
    /// own type parameters (`dynamic` without a bound), as the VM's dynamic
    /// call does.
    pub fn tuple_or_bounds(&mut self, fid: usize, own: Operand) -> Operand {
        let params = self.method_type_params(fid);
        self.arguments_or_bounds(&params, own)
    }

    /// [`Self::tuple_or_bounds`] of the type parameters `params`.
    fn arguments_or_bounds(&mut self, params: &[TypeParamId], own: Operand) -> Operand {
        let mut text = String::from("L<");
        let mut variables = false;
        // The instantiation to bounds, as the VM's dynamic call without type
        // arguments (`Q2 extends Q1` takes `Q1`'s). A bound that uses the
        // class's type parameters (`Q1 extends P`) is read in the receiver's
        // type when there is one (`this_param`): `A<int>().foo()` gives `Q1`
        // = `int`; without a receiver it stays `dynamic`.
        let receiver = self.this_param.is_some() && !self.class_by_tuple;
        for (k, r) in self.bounds_instantiation(params).into_iter().enumerate() {
            if k > 0 {
                text.push(',');
            }
            // Only the class's variables (`P<i>`) are read here; one of an
            // enclosing function (`M<i>`) has no tuple at this entry.
            if r.variables && (!receiver || r.reads('M')) {
                text.push('D');
            } else {
                variables |= r.variables;
                text.push_str(&r.text);
            }
        }
        text.push('>');
        // A passed tuple is already an interned tuple of the method's arity
        // (the caller checked it), so `dartforge_rti_tuple_join(0, 0, own,
        // bounds)` would only intern it again: use it as is, and build the
        // bounds only when nothing was passed.
        let passed = self.emit(
            Instruction::ICmp(
                ICmpOp::Sgt,
                own.clone(),
                Operand::Constant(Constant::Int(0)),
            ),
            Type::I1,
        );
        let b_passed = self.current_block;
        let b_bounds = self.new_block();
        let b_join = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: passed,
            then_block: b_join,
            else_block: b_bounds,
        });
        self.set_block(b_bounds);
        let pattern = self.recipe_rti(&Recipe { text, variables });
        let b_bounds_end = self.current_block;
        self.terminate(Terminator::Branch(b_join));
        self.set_block(b_join);
        self.emit(
            Instruction::Phi {
                incoming: vec![(b_passed, own), (b_bounds_end, pattern)],
                ty: Type::I64,
            },
            Type::I64,
        )
    }

    /// The type arguments a dynamic call passed for the type parameters `bounded` of
    /// `params` (in scope, through the current tuple) against their bounds:
    /// a `TypeError` "type 'S' is not a subtype of type 'B' of 'U'", as the
    /// VM's dynamic entry.
    /// [`Self::check_type_argument_bounds`] of all of them when the call passed a
    /// tuple (`own` nonzero). Without one, the default types satisfy every bound
    /// but those in a cycle (`T extends Iterable<T>` gives `Iterable<dynamic>`,
    /// which is no `Iterable<Iterable<dynamic>>`) and those of a parameter in a
    /// contravariant position (`T extends void Function(T)`).
    pub fn check_passed_type_argument_bounds(
        &mut self,
        own: Operand,
        params: &[TypeParamId],
        bounded: &[TypeParamId],
    ) {
        if bounded.iter().all(|&p| {
            let d = self.ctx.table.param(p);
            !d.explicit || super::typed_entry::is_top(self.ctx, d.bound)
        }) {
            return;
        }
        let unsatisfied: Vec<TypeParamId> = (bounded.iter().copied())
            .filter(|&p| {
                self.ctx.table.param(p).default_type.is_some()
                    || (self.bounds_reached(p, params).iter()).any(|&q| {
                        super::typed_entry::mentions_params(
                            self.ctx,
                            self.ctx.table.param(q).bound,
                            &[p],
                        )
                    })
            })
            .collect();
        let passed = self.emit(
            Instruction::ICmp(ICmpOp::Ne, own, Operand::Constant(Constant::Int(0))),
            Type::I1,
        );
        let b_check = self.new_block();
        let b_end = self.new_block();
        let b_bounds = if unsatisfied.is_empty() {
            b_end
        } else {
            self.new_block()
        };
        self.terminate(Terminator::CondBranch {
            cond: passed,
            then_block: b_check,
            else_block: b_bounds,
        });
        if b_bounds != b_end {
            self.set_block(b_bounds);
            self.check_type_argument_bounds(&unsatisfied);
            if !self.is_terminated() {
                self.terminate(Terminator::Branch(b_end));
            }
        }
        self.set_block(b_check);
        self.check_type_argument_bounds(bounded);
        if !self.is_terminated() {
            self.terminate(Terminator::Branch(b_end));
        }
        self.set_block(b_end);
    }

    pub fn check_type_argument_bounds(&mut self, params: &[TypeParamId]) {
        for &p in params {
            let d = self.ctx.table.param(p);
            if !d.explicit || super::typed_entry::is_top(self.ctx, d.bound) {
                continue;
            }
            let (name, bound) = (d.name, d.bound);
            let Some(arg) = self.type_variable_recipe(name) else {
                continue;
            };
            let arg = self.recipe_rti(&arg);
            let bound = self.type_rti(bound);
            let text = self.emit(
                Instruction::Const(Constant::String(self.ctx.symbol_name(name).to_string())),
                Type::Ref,
            );
            self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_rti_bound".to_string(),
                    args: vec![(arg, Type::I64), (bound, Type::I64), (text, Type::Ref)],
                    ret_ty: Type::Void,
                },
                Type::Void,
            );
        }
    }

    /// Runs `body` with the type context of the member `fid` of the receiver
    /// `recv` (its class's type variables and, with `tuple`, the method's own):
    /// what a uniform entry needs to type a check as the member's body would.
    pub fn with_member_type_context<R>(
        &mut self,
        fid: usize,
        recv: Option<Operand>,
        tuple: Option<Operand>,
        body: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let saved = (
            self.type_tuple.take(),
            std::mem::take(&mut self.function_type_params),
            self.this_param.take(),
            self.enclosing_class,
            std::mem::take(&mut self.local_params),
        );
        if let Some(t) = tuple {
            self.type_tuple = Some(t);
            self.function_type_params = match self.combined_type(fid) {
                // The combined type may have type parameters of its own, which no
                // declaration has: they are read by identity.
                Some(_) => {
                    let params = self.method_type_params(fid);
                    let scope = params.iter().enumerate();
                    let scope = scope.map(|(i, &p)| (self.ctx.table.param(p).name, p, i));
                    self.local_params = scope.collect();
                    params
                }
                None => self.type_params_of(fid),
            };
        }
        self.this_param = recv;
        if let Some((class, _)) = self.combined_type(fid) {
            self.enclosing_class = Some(class);
        } else if super::extension_types::instance_owner(self.ctx, fid).is_none() {
            self.enclosing_class = self.ctx.program.functions[fid].class;
        }
        let result = body(self);
        (
            self.type_tuple,
            self.function_type_params,
            self.this_param,
            self.enclosing_class,
            self.local_params,
        ) = saved;
        result
    }

    /// Builds the type argument tuple of the call `expr` to the function `fid`
    /// (if it is generic): the written ones (`f<int>(…)`), or the inferred ones,
    /// matching the declared return with the static type of the call and each
    /// parameter with the type of the argument. What cannot be deduced stays `dynamic`.
    pub fn arm_tuple(&mut self, fid: usize, expr: ast::ExprId, arguments: &ast::Arguments) {
        self.arm_tuple_with_receiver(fid, None, Some((expr, arguments)));
    }

    /// `arm_tuple` of an extension member: the type arguments of the
    /// extension come from the static type of the receiver matched with the `on` (as
    /// in the inference of the extension application), those of the member from the call.
    /// Without `call` (getter, setter, operator), only the extension part.
    pub fn arm_tuple_with_receiver(
        &mut self,
        fid: usize,
        receiver: Option<TypeId>,
        call: Option<(ast::ExprId, &ast::Arguments)>,
    ) {
        let access = self.extension_access.take();
        if !self.generic_function(fid) {
            return;
        }
        self.call_site = call.map(|(_, arguments)| (fid, arguments.span.start));
        let params = self.type_params_of(fid);
        let extension = self.receiver_pattern(fid);
        let n_ext = extension.map_or(0, |(n, _)| n);
        let mut found_items: Vec<Option<TypeId>> = vec![None; params.len()];
        // The extension's type arguments as inference solved them for the
        // access (the least upper bound when the `on` type mentions a parameter
        // twice, `E4<T> on Pair<T, T>` with a `Pair<int, double>` gives `num`);
        // without them, matched against the receiver's type.
        let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
        let solved = access
            .and_then(|site| unit.extension_arguments_at(site))
            .filter(|args| args.len() == n_ext);
        if let Some(solved) = solved {
            for (i, t) in solved.iter().enumerate() {
                found_items[i] = Some(*t);
            }
        } else if let (Some((_, on)), Some(r)) = (extension, receiver) {
            self.unify(on, r, &params, &mut found_items);
        }
        let data = &self.ctx.outline.functions[fid];
        let mut written_set: Vec<Recipe> = Vec::new();
        // The member's own type arguments as inference instantiated the call
        // (written or inferred, `set_instantiation`): those are the CFE's,
        // matching the declared types with the arguments' would not see the
        // context (`f<T>(T x)` called as `Object y = f(1)` is `f<Object>`).
        let inferred = call.and_then(|(_, arguments)| {
            self.ctx.bodies.units[self.unit_id.0 as usize]
                .instantiation(arguments.span.start)
                .filter(|t| t.len() == params.len() - n_ext)
                .map(<[TypeId]>::to_vec)
        });
        if let Some(inferred) = &inferred {
            for (i, &t) in inferred.iter().enumerate() {
                found_items[n_ext + i] = Some(t);
            }
        } else if let Some((expr, arguments)) = call {
            let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
            if !arguments.type_args.is_empty() {
                for a in &arguments.type_args {
                    let x = self.annotation_recipe(unit_ast.ty(*a));
                    written_set.push(x.unwrap_or(Recipe {
                        text: "D".to_string(),
                        variables: false,
                    }));
                }
            } else {
                if let Some(real) = self.ctx.get_type_raw(self.unit_id, expr) {
                    self.unify(data.return_type, real, &params, &mut found_items);
                }
                let mut positionals = arguments.args.iter().filter(|a| a.name.is_none());
                for p in data.parameters.iter() {
                    let arg = if p.kind == ast::ParameterKind::Named {
                        arguments
                            .args
                            .iter()
                            .find(|a| a.name.map(|n| n.sym) == p.external_name)
                    } else {
                        positionals.next()
                    };
                    if let Some(a) = arg
                        && let Some(real) = self.ctx.get_type_raw(self.unit_id, a.value)
                    {
                        self.unify(p.ty, real, &params, &mut found_items);
                    }
                }
            }
        }
        // A top type matched for a parameter with a bound that is not
        // (`T extends Object` against `dynamic` or `void`): inference resolves
        // it to the bound, which the top does not satisfy.
        for (i, found) in found_items.iter_mut().enumerate() {
            // What inference recorded for the member is in its bounds already, and
            // a bound that is a parameter of the class means nothing here.
            if i >= n_ext && inferred.is_some() {
                continue;
            }
            let Some(&p) = params.get(i) else { continue };
            let bound = self.ctx.table.param(p).bound;
            if found.is_some_and(|t| super::typed_entry::is_top(self.ctx, t))
                && !super::typed_entry::is_top(self.ctx, bound)
                && !super::typed_entry::mentions_params(self.ctx, bound, &params)
            {
                *found = Some(bound);
            }
        }
        let mut r = Recipe {
            text: "L<".to_string(),
            variables: false,
        };
        for (i, found) in found_items.iter().enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            let x = match written_set
                .get(i.wrapping_sub(n_ext))
                .filter(|_| i >= n_ext)
            {
                Some(e) => e.clone(),
                None => self.type_recipe(found.unwrap_or(self.ctx.core.dynamic_)),
            };
            r.text.push_str(&x.text);
            r.variables |= x.variables;
        }
        r.text.push('>');
        let t = self.recipe_rti(&r);
        self.armed_tuple = Some(t);
        // The written type arguments, as inference recorded them.
        if let Some(written) = call.and_then(|(_, arguments)| {
            self.ctx.bodies.units[self.unit_id.0 as usize].instantiation(arguments.span.start)
        }) {
            for (i, &w) in written.iter().enumerate() {
                if let Some(slot) = found_items.get_mut(n_ext + i) {
                    *slot = Some(w);
                }
            }
        }
        self.call_types = Some((fid, found_items));
    }

    /// Matches the declared type `decl` (with the parameters `params`) with the
    /// real type `real`, storing in `found_items` what each parameter is worth.
    /// If `C<args>` is a `Future`, the argument of the supertype `Future<X>`
    /// (`Some(None)` when `X` cannot be written with the `args` alone); `None`
    /// when it is not a `Future`.
    pub(super) fn future_argument(
        &self,
        class: dartforge_elements::model::ClassId,
        args: &[TypeId],
    ) -> Option<Option<TypeId>> {
        let future = self.ctx.core.future_class?;
        if class == future {
            return Some(args.first().copied());
        }
        let data = self.ctx.outline.hierarchy.get(class)?;
        let model = *data.supertypes.get(&future)?;
        let T::Interface { args: margs, .. } = self.ctx.table.get(model) else {
            return Some(None);
        };
        let Some(&x) = margs.first() else {
            return Some(None);
        };
        Some(match self.ctx.table.get(x) {
            T::TypeParameter { param, .. } => data
                .type_params
                .iter()
                .position(|p| p == param)
                .and_then(|i| args.get(i).copied()),
            _ if !self.contains_variable(x) => Some(x),
            _ => None,
        })
    }

    /// The type mentions some type parameter.
    fn contains_variable(&self, t: TypeId) -> bool {
        match self.ctx.table.get(t) {
            T::TypeParameter { .. } | T::Intersection { .. } => true,
            T::Interface { args, .. } => args.iter().any(|a| self.contains_variable(*a)),
            T::FutureOr { arg, .. } => self.contains_variable(*arg),
            T::Function { .. } | T::Record { .. } => true,
            _ => false,
        }
    }

    pub(super) fn unify(
        &self,
        decl: TypeId,
        real: TypeId,
        params: &[TypeParamId],
        found_items: &mut [Option<TypeId>],
    ) {
        if real == self.ctx.core.dynamic_ {
            return;
        }
        // Extension types: by the arguments when both are of the same one
        // (or the real one implements that of the pattern); otherwise by the erased ones.
        match (self.ctx.table.get(decl), self.ctx.table.get(real)) {
            (
                T::ExtensionType {
                    decl: d1, args: a1, ..
                },
                T::ExtensionType {
                    decl: d2, args: a2, ..
                },
            ) => {
                if d1 == d2 {
                    for (x, y) in a1.iter().zip(a2.iter()) {
                        self.unify(*x, *y, params, found_items);
                    }
                } else if let Some(&s) = self.ctx.te.supertypes.get(&(real, *d1)) {
                    self.unify(decl, s, params, found_items);
                }
                return;
            }
            (T::ExtensionType { .. }, _) | (_, T::ExtensionType { .. }) => {
                let (a, b) = (self.ctx.erase(decl), self.ctx.erase(real));
                if (a, b) != (decl, real) {
                    self.unify(a, b, params, found_items);
                }
                return;
            }
            _ => {}
        }
        match (self.ctx.table.get(decl), self.ctx.table.get(real)) {
            (T::TypeParameter { param, nullable }, _) => {
                // `X?` matched with `T?` gives `X = T` (inference removes the `?`
                // that the pattern already has): the `nonNulls` of a `List<T?>` is
                // `Iterable<T>`. Without the non-nullable form in the table (read
                // only here), `T?` stays.
                let real = if *nullable {
                    self.without_question_mark(real).unwrap_or(real)
                } else {
                    real
                };
                if let Some(i) = params.iter().position(|p| p == param)
                    && found_items[i].is_none()
                {
                    found_items[i] = Some(real);
                }
            }
            (
                T::Interface {
                    class: c1,
                    args: a1,
                    ..
                },
                T::Interface {
                    class: c2,
                    args: a2,
                    ..
                },
            ) if c1 == c2 => {
                for (x, y) in a1.iter().zip(a2.iter()) {
                    self.unify(*x, *y, params, found_items);
                }
            }
            // Different classes: the pattern matches the supertype of the real one
            // (`Iterable<X>` against `List<int>` is `Iterable<int>`), as
            // inference does through the interface of the real type.
            (
                T::Interface {
                    class: c1,
                    args: a1,
                    ..
                },
                T::Interface {
                    class: c2,
                    args: a2,
                    ..
                },
            ) => {
                let Some(data) = self.ctx.outline.hierarchy.get(*c2) else {
                    return;
                };
                let Some(&model) = data.supertypes.get(c1) else {
                    return;
                };
                let T::Interface { args: margs, .. } = self.ctx.table.get(model) else {
                    return;
                };
                for (x, m) in a1.iter().zip(margs.iter()) {
                    self.unify_by_model(*x, *m, &data.type_params, a2, params, found_items);
                }
            }
            (T::FutureOr { arg, .. }, T::FutureOr { arg: b, .. }) => {
                self.unify(*arg, *b, params, found_items)
            }
            // `FutureOr<X>` against a `Future` matches `X` with the argument of the
            // `Future` (inference tries `Future<X>` first): also
            // for a subtype (`_Future<T>` implements `Future<T>`).
            (T::FutureOr { arg, .. }, T::Interface { class, args, .. }) => {
                match self.future_argument(*class, args) {
                    Some(Some(x)) => self.unify(*arg, x, params, found_items),
                    // It is a `Future`, but the argument cannot be deduced: it stays free.
                    Some(None) => {}
                    None => self.unify(*arg, real, params, found_items),
                }
            }
            (
                T::Function {
                    ret: r1,
                    positional: p1,
                    ..
                },
                T::Function {
                    ret: r2,
                    positional: p2,
                    ..
                },
            ) => {
                self.unify(*r1, *r2, params, found_items);
                for (x, y) in p1.iter().zip(p2.iter()) {
                    self.unify(*x, *y, params, found_items);
                }
            }
            // Records: field by field (`extension E<A, B> on (P<A>, P<B>)`
            // against `(P<String>, P<int>)`; petitparser's
            // `toSequenceParser`), positional by position and named by name.
            (
                T::Record {
                    positional: p1,
                    named: n1,
                    ..
                },
                T::Record {
                    positional: p2,
                    named: n2,
                    ..
                },
            ) if p1.len() == p2.len() && n1.len() == n2.len() => {
                for (x, y) in p1.iter().zip(p2.iter()) {
                    self.unify(*x, *y, params, found_items);
                }
                for (name_str, x) in n1.iter() {
                    if let Some((_, y)) = n2.iter().find(|(m, _)| m == name_str) {
                        self.unify(*x, *y, params, found_items);
                    }
                }
            }
            _ => {}
        }
    }

    /// [`Self::unify`] of the pattern `decl` with the argument `model` of a
    /// supertype, written in the parameters `formals` of the real class, whose
    /// arguments are `real_set`: where the model is a formal, the real one is the
    /// corresponding argument; a model without variables matches as it is.
    fn unify_by_model(
        &self,
        decl: TypeId,
        model: TypeId,
        formals: &[TypeParamId],
        real_set: &[TypeId],
        params: &[TypeParamId],
        found_items: &mut [Option<TypeId>],
    ) {
        match (self.ctx.table.get(decl), self.ctx.table.get(model)) {
            (
                _,
                T::TypeParameter {
                    param,
                    nullable: false,
                },
            ) => {
                if let Some(&r) = formals
                    .iter()
                    .position(|f| f == param)
                    .and_then(|k| real_set.get(k))
                {
                    self.unify(decl, r, params, found_items);
                }
            }
            (
                T::Interface {
                    class: c1,
                    args: a1,
                    ..
                },
                T::Interface {
                    class: c2,
                    args: m2,
                    ..
                },
            ) if c1 == c2 => {
                for (x, m) in a1.iter().zip(m2.iter()) {
                    self.unify_by_model(*x, *m, formals, real_set, params, found_items);
                }
            }
            _ if !self.contains_variable(model) => self.unify(decl, model, params, found_items),
            _ => {}
        }
    }

    /// The type of the object and the tuple of the generic class `c` of a
    /// constructor tear-off whose static type (`ty`) is already instantiated by
    /// inference (`C<int> Function()`, without type parameters of its own);
    /// `None` for a non-generic class or a generic tear-off.
    pub fn tearoff_instantiation(&mut self, c: ClassId, ty: TypeId) -> Option<(Recipe, Recipe)> {
        let n = self
            .ctx
            .outline
            .classes
            .get(c.0 as usize)?
            .type_params
            .len();
        if n == 0 {
            return None;
        }
        let T::Function {
            type_params, ret, ..
        } = self.ctx.table.get(ty)
        else {
            return None;
        };
        if !type_params.is_empty() {
            return None;
        }
        let T::Interface { class, args, .. } = self.ctx.table.get(*ret) else {
            return None;
        };
        if *class != c || args.len() != n {
            return None;
        }
        let args = args.clone();
        let mut strings = Vec::with_capacity(n);
        let mut variables = false;
        for a in args.iter() {
            let r = self.type_recipe(*a);
            variables |= r.variables;
            strings.push(r.text);
        }
        let object = Recipe {
            text: format!("C{}<{}>", self.ctx.id_rti(c), strings.join(",")),
            variables,
        };
        let tuple = Recipe {
            text: format!("L<{}>", strings.join(",")),
            variables,
        };
        Some((object, tuple))
    }

    /// The non-nullable form of `t` (`T?` → `T`, `C<A>?` → `C<A>`), if the
    /// table has it.
    fn without_question_mark(&self, t: TypeId) -> Option<TypeId> {
        let ty = match self.ctx.table.get(t).clone() {
            T::TypeParameter {
                param,
                nullable: true,
            } => T::TypeParameter {
                param,
                nullable: false,
            },
            T::Interface {
                class,
                args,
                nullable: true,
            } => T::Interface {
                class,
                args,
                nullable: false,
            },
            T::FutureOr {
                arg,
                nullable: true,
            } => T::FutureOr {
                arg,
                nullable: false,
            },
            T::Record {
                positional,
                named,
                nullable: true,
            } => T::Record {
                positional,
                named,
                nullable: false,
            },
            T::ExtensionType {
                decl,
                args,
                nullable: true,
            } => T::ExtensionType {
                decl,
                args,
                nullable: false,
            },
            T::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                nullable: true,
            } => T::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                nullable: false,
            },
            _ => return None,
        };
        self.ctx.table.intern_lookup(ty)
    }

    /// Stores the signature of a closure (`F<…>`): the static type of the
    /// function expression, if inference has it, otherwise what the declaration
    /// writes (parameters without a type are `dynamic`). It is dart2js's `$signature`:
    /// what `f is void Function(Object, StackTrace)` asks.
    /// The type of a function literal (`expr`) or a named local: the runtime one
    /// of a generator without a written return (the CFE rule,
    /// `tipos_de_execucao_de_funcoes`), otherwise the inferred one — that of the expression, or
    /// that of the local, whose return without a written type comes from the body (`g() { return
    /// 1; }` is `() => int`, not `() => dynamic`). That of a generic literal that
    /// its own context instantiates is the one before the instantiation: its type
    /// parameters are the ones that the body reads.
    pub fn literal_function_type(
        &self,
        ast: &ast::Ast,
        fid: ast::FunctionId,
        expr: Option<ast::ExprId>,
    ) -> Option<dartforge_types::table::TypeId> {
        let types = self.ctx.bodies.units.get(self.unit_id.0 as usize);
        let execution = types.and_then(|u| u.function_runtime_type(fid));
        execution.or_else(|| match expr {
            Some(e) => types
                .and_then(|u| u.instantiated_functions.get(&e))
                .map(|&generic| self.ctx.erase(generic))
                .or_else(|| self.ctx.get_type(self.unit_id, e)),
            None => ast
                .function(fid)
                .name
                .and_then(|n| self.ctx.local_type(self.unit_id, n.span.start)),
        })
    }

    pub fn define_closure_rti(
        &mut self,
        clo: Operand,
        ast: &ast::Ast,
        fid: ast::FunctionId,
        expr: Option<ast::ExprId>,
    ) {
        // The inferred type: that of the expression (function literal) or that of the local
        // (named local function, whose return without a written type is inferred from the
        // body — `g() { return 1; }` is `() => int`, not `() => dynamic`).
        if let Some(t) = self.literal_function_type(ast, fid, expr)
            && matches!(self.ctx.table.get(t), T::Function { .. })
        {
            let r = self.type_recipe(t);
            let ty = self.recipe_rti(&r);
            self.define_rti(clo, ty);
            return;
        }
        let f = ast.function(fid);
        let params = f.parameters.as_deref().unwrap_or(&[]);
        let mut r = Recipe {
            text: format!("F<{}", f.type_params.len()),
            variables: false,
        };
        let mut linked_set: Vec<SymbolId> = f.type_params.iter().map(|p| p.name.sym).collect();
        let type_of = |s: &Self,
                       t: Option<ast::TypeId>,
                       r: &mut Recipe,
                       linked_set: &mut Vec<SymbolId>| match t {
            Some(x) => {
                let mut sub = Recipe {
                    text: String::new(),
                    variables: false,
                };
                if s.write_annotation(ast.ty(x), linked_set, &mut sub)
                    .is_some()
                {
                    r.text.push_str(&sub.text);
                    r.variables |= sub.variables;
                } else {
                    r.text.push('D');
                }
            }
            None => r.text.push('D'),
        };
        if f.type_params.iter().any(|p| p.bound.is_some()) {
            r.text.push(':');
            for (i, p) in f.type_params.iter().enumerate() {
                if i > 0 {
                    r.text.push(',');
                }
                type_of(self, p.bound, &mut r, &mut linked_set);
            }
        }
        r.text.push(';');
        type_of(self, f.return_type, &mut r, &mut linked_set);
        let oblig = params
            .iter()
            .filter(|p| p.kind == ast::ParameterKind::Required)
            .count();
        r.text.push_str(&format!(";{oblig};"));
        let mut first_one = true;
        for p in params
            .iter()
            .filter(|p| p.kind != ast::ParameterKind::Named)
        {
            if !first_one {
                r.text.push(',');
            }
            first_one = false;
            type_of(self, p.ty, &mut r, &mut linked_set);
        }
        r.text.push(';');
        let mut first_one = true;
        for p in params
            .iter()
            .filter(|p| p.kind == ast::ParameterKind::Named)
        {
            let Some(n) = p.name else { continue };
            if !first_one {
                r.text.push(',');
            }
            first_one = false;
            r.text.push_str(self.ctx.symbol_name(n.sym));
            r.text.push(':');
            type_of(self, p.ty, &mut r, &mut linked_set);
            if p.required {
                r.text.push('!');
            }
        }
        r.text.push('>');
        let ty = self.recipe_rti(&r);
        self.define_rti(clo, ty);
    }

    /// Stores the signature of the tear-off of the function `fid` (that of the outline; in a
    /// method, evaluated in the type of the receiver `recv`).
    pub fn define_tearoff_rti(&mut self, clo: Operand, fid: usize, recv: Option<Operand>) {
        self.define_tearoff_rti_with_tuple(clo, fid, recv, None);
    }

    /// [`Self::define_tearoff_rti`] of a generic extension member or extension
    /// type member: the type parameters of the owner come from `tuple`
    /// (that of `arm_tuple_with_receiver`, computed here), not from an object.
    pub fn define_tearoff_rti_with_tuple(
        &mut self,
        clo: Operand,
        fid: usize,
        recv: Option<Operand>,
        tuple: Option<Operand>,
    ) {
        self.define_tearoff_rti_in(clo, fid, recv, tuple, false);
    }

    /// The type of the tear-off of the instance method `fid` from `recv`:
    /// that of what the receiver's class runs (an override, or a forwarding
    /// stub that makes a parameter covariant), unless `exact` (`super.m`
    /// tears off `fid` itself).
    pub fn define_method_tearoff_rti(
        &mut self,
        clo: Operand,
        fid: usize,
        recv: Operand,
        exact: bool,
    ) {
        self.define_tearoff_rti_in(clo, fid, Some(recv), None, !exact);
    }

    /// Stores the signature of the tear-off `clo` of the method, made from `made`, that
    /// passes the calls to the object `recv` to its `noSuchMethod`.
    pub(super) fn define_forwarded_tearoff_rti(
        &mut self,
        clo: Operand,
        made: Forwarder,
        recv: Operand,
    ) {
        let fid = made.function.0 as usize;
        let signature = (made.ty).unwrap_or(self.ctx.outline.functions[fid].signature);
        let covariant = super::typed_entry::added_covariant(self.ctx, made.class, fid);
        let outer = self.forwarder.replace(made);
        self.with_member_type_context(fid, Some(recv), None, |b| {
            let saved = (b.finalizable_this, b.class_by_tuple);
            (b.finalizable_this, b.class_by_tuple) = (b.ctx.classify_this(fid), false);
            let r = b.tearoff_recipe(signature, fid, &covariant, Some(made.class));
            let ty = b.recipe_rti(&r);
            b.define_rti(clo, ty);
            (b.finalizable_this, b.class_by_tuple) = saved;
        });
        self.forwarder = outer;
    }

    fn define_tearoff_rti_in(
        &mut self,
        clo: Operand,
        fid: usize,
        recv: Option<Operand>,
        tuple: Option<Operand>,
        by_receiver: bool,
    ) {
        let Some(sig) = self.ctx.outline.functions.get(fid).map(|d| d.signature) else {
            return;
        };
        let saved = (
            self.this_param.clone(),
            self.finalizable_this,
            self.enclosing_class,
            self.class_by_tuple,
            self.type_tuple.clone(),
        );
        if let Some(r) = recv {
            self.this_param = Some(r);
            self.finalizable_this = self.ctx.classify_this(fid);
            // An extension type has no object with the type arguments.
            self.enclosing_class = self.ctx.program.functions[fid]
                .class
                .filter(|&c| !self.ctx.is_extension_type(c));
            self.class_by_tuple = false;
        }
        let variants = if by_receiver && self.this_param.is_some() && tuple.is_none() {
            self.tearoff_rti_variants(fid)
        } else {
            Vec::new()
        };
        self.type_tuple = tuple;
        let r = self.tearoff_recipe(sig, fid, &[], None);
        if variants.is_empty() {
            let ty = self.recipe_rti(&r);
            self.define_rti(clo, ty);
        } else {
            self.define_tearoff_rti_by_class(clo, r, variants);
        }
        (
            self.this_param,
            self.finalizable_this,
            self.enclosing_class,
            self.class_by_tuple,
            self.type_tuple,
        ) = saved;
    }

    /// The recipes of the tear-off of the method `fid` that differ from its
    /// static signature's, per receiver class (`typed_entry::tearoff_variants`):
    /// an override with other parameter types, or a forwarding stub that
    /// makes a parameter covariant. Each carries the class its variables are
    /// read in and the heap class ids that reify it.
    fn tearoff_rti_variants(&self, fid: usize) -> Vec<(Recipe, Option<ClassId>, Vec<u32>)> {
        let signature = self.ctx.outline.functions[fid].signature;
        let base = self.tearoff_recipe(signature, fid, &[], None);
        let own_class = self.ctx.program.functions[fid].class;
        let mut groups: Vec<(Recipe, Option<ClassId>, Vec<u32>)> = Vec::new();
        let mut group_of: HashMap<(String, Option<ClassId>), usize> = HashMap::new();
        for variant in super::typed_entry::tearoff_variants(self.ctx, fid) {
            let (id, g) = (variant.class, variant.function);
            let combined = variant.forwarder.and_then(|f| Some((f.ty?, Some(f.class))));
            let (sig, class) = match (combined, self.ctx.outline.functions.get(g)) {
                (Some(x), _) => x,
                (None, Some(o)) => (o.signature, self.ctx.program.functions[g].class),
                (None, None) => continue,
            };
            let forwarder = variant.forwarder.map(|f| f.class);
            let r = self.tearoff_recipe(sig, g, &variant.covariant, forwarder);
            if r.text == base.text && (!r.variables || class == own_class) {
                continue;
            }
            let class = if r.variables { class } else { None };
            let group = *(group_of.entry((r.text.clone(), class))).or_insert(groups.len());
            match groups.get_mut(group) {
                Some((_, _, ids)) => ids.push(id),
                None => groups.push((r, class, vec![id])),
            }
        }
        groups
    }

    /// Stores in `clo` the recipe of the group of `variants` the receiver's
    /// class (`this_param`) belongs to, and the static recipe `base` for the
    /// other classes.
    fn define_tearoff_rti_by_class(
        &mut self,
        clo: Operand,
        base: Recipe,
        variants: Vec<(Recipe, Option<ClassId>, Vec<u32>)>,
    ) {
        let Some(recv) = self.this_param.clone() else {
            let ty = self.recipe_rti(&base);
            self.define_rti(clo, ty);
            return;
        };
        let recv = self.coerce(recv, Type::Ref);
        let class = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(recv, Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let join = self.new_block();
        let other = self.new_block();
        let mut cases = Vec::new();
        let targets: Vec<BlockId> = (variants.iter())
            .map(|(_, _, ids)| {
                let hit = self.new_block();
                cases.extend(ids.iter().map(|&id| (i64::from(id), hit)));
                hit
            })
            .collect();
        self.terminate(Terminator::Switch {
            val: class,
            default: other,
            cases,
        });
        let saved_class = self.enclosing_class;
        for ((r, owner, _), hit) in variants.into_iter().zip(targets) {
            self.set_block(hit);
            if owner.is_some() {
                self.enclosing_class = owner;
            }
            let ty = self.recipe_rti(&r);
            self.define_rti(clo.clone(), ty);
            self.enclosing_class = saved_class;
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(other);
        let ty = self.recipe_rti(&base);
        self.define_rti(clo, ty);
        self.terminate(Terminator::Branch(join));
        self.set_block(join);
    }

    /// The type that the class `c`, written in an expression, denotes with the
    /// type arguments `args`. `Null` is the `Null`
    /// type, the one `null.runtimeType` is, and `FutureOr<T>`, declared as a
    /// class, is a union: the runtime normalizes it (`FutureOr<dynamic>` is
    /// `dynamic`). An extension type is the type it is on, with the arguments in
    /// place of its parameters.
    pub(super) fn class_recipe(&self, c: ClassId, args: Vec<Recipe>) -> Recipe {
        let class = &self.ctx.program.classes[c.0 as usize];
        if self.ctx.is_extension_type(c)
            && let Some(representation) = class
                .representation
                .and_then(|v| self.ctx.outline.variables.get(v.0 as usize)?.declared_type)
            && let Some(data) = self.ctx.outline.classes.get(c.0 as usize)
        {
            let subst = data.type_params.iter().copied().zip(args).collect();
            return self.substituted_type_recipe(representation, &subst);
        }
        let args = Recipe {
            text: (args.iter().map(|a| a.text.as_str()).collect::<Vec<_>>()).join(","),
            variables: args.iter().any(|a| a.variables),
        };
        let text = if Some(c) == self.ctx.core.null_class {
            "U".to_string()
        } else if Some(class.library) == self.ctx.core.async_library
            && self.ctx.symbol_name(class.name) == "FutureOr"
        {
            format!("O<{}>", args.text)
        } else if args.text.is_empty() {
            format!("C{}", self.ctx.id_rti(c))
        } else {
            format!("C{}<{}>", self.ctx.id_rti(c), args.text)
        };
        let variables = args.variables;
        Recipe { text, variables }
    }

    /// The instantiation to bounds of `params`, as recipes (the type literal
    /// of a generic class written without arguments, `C` for `C<num>`): a
    /// parameter without a bound is `dynamic`; one with a bound, the bound
    /// with the parameters already instantiated substituted, in dependency
    /// order; those left in a bound cycle (`T extends Comparable<T>`) have the
    /// cycle's parameters replaced by `dynamic`. The parameters of `params` in
    /// a contravariant position are `Never`, as the analysis recorded
    /// (`TypeParameterData::default_type`).
    pub(super) fn bounds_instantiation(&self, params: &[TypeParamId]) -> Vec<Recipe> {
        let dynamic = self.type_recipe(self.ctx.core.dynamic_);
        let mut map: HashMap<TypeParamId, Recipe> = HashMap::new();
        for &p in params {
            let d = self.ctx.table.param(p);
            if let Some(t) = d.default_type {
                map.insert(p, self.type_recipe(t));
            } else if !d.explicit || matches!(self.ctx.table.get(d.bound), T::Dynamic) {
                map.insert(p, dynamic.clone());
            }
        }
        loop {
            let pending: Vec<TypeParamId> = params
                .iter()
                .copied()
                .filter(|p| !map.contains_key(p))
                .collect();
            let ready: Vec<(TypeParamId, Recipe)> = pending
                .iter()
                .map(|&p| (p, self.ctx.table.param(p).bound))
                .filter(|&(_, bound)| {
                    !super::typed_entry::mentions_params(self.ctx, bound, &pending)
                })
                .map(|(p, bound)| (p, self.substituted_type_recipe(bound, &map)))
                .collect();
            if !ready.is_empty() {
                map.extend(ready);
                continue;
            }
            // Only parameters in a cycle, or that depend on one: a cycle whose
            // bounds mention no other pending parameter goes first.
            let Some(cycle) = pending
                .iter()
                .map(|&p| self.bounds_reached(p, &pending))
                .min_by_key(std::vec::Vec::len)
            else {
                break;
            };
            let mut open = map.clone();
            open.extend(cycle.iter().map(|&p| (p, dynamic.clone())));
            for p in cycle {
                let bound = self.ctx.table.param(p).bound;
                map.insert(p, self.substituted_type_recipe(bound, &open));
            }
        }
        params.iter().map(|p| map[p].clone()).collect()
    }

    /// `p` and the parameters of `among` that its bound mentions, by itself or
    /// through the bound of another of them.
    fn bounds_reached(&self, p: TypeParamId, among: &[TypeParamId]) -> Vec<TypeParamId> {
        let mut reached = vec![p];
        let mut i = 0;
        while let Some(&q) = reached.get(i) {
            let bound = self.ctx.table.param(q).bound;
            for &x in among {
                if !reached.contains(&x)
                    && super::typed_entry::mentions_params(self.ctx, bound, &[x])
                {
                    reached.push(x);
                }
            }
            i += 1;
        }
        reached
    }

    /// The bounds of the type parameters of a generic function type, after
    /// its count (`F<2:B0,D;…`), unless every one is the implicit `Object?`:
    /// the runtime compares them in subtyping, and a written `dynamic` or
    /// `void` bound makes another type than `Object?` (`void Function<X
    /// extends dynamic>()` is not `void Function<X extends Object?>()`, as
    /// in the VM). The runtime drops a list that substitution leaves all
    /// `Object?`.
    fn write_bounds(
        &self,
        type_params: &[TypeParamId],
        linked_set: &mut Vec<TypeParamId>,
        subst: &Replacements<'_>,
        r: &mut Recipe,
    ) {
        let object_nullable = self.ctx.core.object_nullable;
        let bounds: Vec<TypeId> = type_params
            .iter()
            .map(|&p| {
                let d = self.ctx.table.param(p);
                if d.explicit { d.bound } else { object_nullable }
            })
            .collect();
        if bounds.iter().all(|&b| b == object_nullable) {
            return;
        }
        r.text.push(':');
        for (i, &b) in bounds.iter().enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            self.write_type(b, linked_set, subst, r);
        }
    }

    /// The runtime type of the tear-off of `fid`, whose signature is `sig`:
    /// as in the VM, a covariant parameter (written `covariant`, or generic
    /// covariant in the class) is reified as `Object?` — the method checks it.
    /// `extra`: the parameters a forwarding stub of the receiver's class makes
    /// covariant besides those of `fid`. `forwarder`: the class that the method was
    /// made for, when it passes the call to `noSuchMethod`.
    fn tearoff_recipe(
        &self,
        sig: TypeId,
        fid: usize,
        extra: &[usize],
        forwarder: Option<ClassId>,
    ) -> Recipe {
        let covariant = self.reified_covariant(fid, extra);
        let omitted: Vec<usize> = (0..self.ctx.outline.functions[fid].parameters.len())
            .filter(|&i| forwarder.is_some_and(|c| self.omitted_is_null(c, fid, i)))
            .collect();
        self.tearoff_recipe_with(sig, fid, &covariant, &omitted)
    }

    /// The recipe of the function type `t`, that of a tear-off of `fid` (whose
    /// type parameters or those of its class it may have instantiated).
    pub(super) fn tearoff_type_recipe(&self, t: TypeId, fid: usize) -> Recipe {
        self.tearoff_recipe_with(t, fid, &[], &[])
    }

    /// The parameters of `fid` whose reified type is `Object?`.
    fn reified_covariant(&self, fid: usize, extra: &[usize]) -> Vec<usize> {
        match self.ctx.outline.functions.get(fid) {
            Some(o) => (0..o.parameters.len())
                .filter(|&i| {
                    extra.contains(&i) || super::typed_entry::covariant_parameter(self.ctx, fid, i)
                })
                .collect(),
            None => Vec::new(),
        }
    }

    /// The recipe of the function type `sig` of a tear-off of `fid`, with
    /// `Object?` in the parameters `covariant`, and `null` taken by those in
    /// `omitted` ([`Self::omitted_is_null`]). The named parameters keep the
    /// order of the declaration, as in the VM, where that of any other function
    /// type is alphabetical: `=` before them tells the runtime.
    fn tearoff_recipe_with(
        &self,
        sig: TypeId,
        fid: usize,
        covariant: &[usize],
        omitted: &[usize],
    ) -> Recipe {
        let T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } = self.ctx.table.get(sig).clone()
        else {
            return self.type_recipe(sig);
        };
        let params = match self.ctx.outline.functions.get(fid) {
            Some(o) => &o.parameters[..],
            None => &[],
        };
        // The index in the declaration of each parameter of the signature.
        let positional_index: Vec<usize> = params
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind != ast::ParameterKind::Named)
            .map(|(i, _)| i)
            .collect();
        let named_index = |name: SymbolId| {
            params
                .iter()
                .position(|p| p.kind == ast::ParameterKind::Named && p.external_name == Some(name))
        };
        let mut named = named.to_vec();
        named.sort_by_key(|n| named_index(n.0));
        let alphabetical = named.is_sorted_by_key(|n| self.ctx.symbol_name(n.0))
            || named.iter().any(|n| named_index(n.0).is_none());
        if covariant.is_empty() && omitted.is_empty() && alphabetical {
            return self.type_recipe(sig);
        }
        let top = self.type_recipe(self.ctx.core.object_nullable).text;
        let mut linked_set: Vec<TypeParamId> = type_params.to_vec();
        let subst = Replacements::default();
        let mut r = Recipe {
            text: format!("F<{}", type_params.len()),
            variables: false,
        };
        self.write_bounds(&type_params, &mut linked_set, &subst, &mut r);
        r.text.push(';');
        self.write_type(ret, &mut linked_set, &subst, &mut r);
        r.text.push_str(&format!(";{};", positional.len()));
        // The parameter `k` of the declaration, whose type is `p`.
        let mut write_parameter = |k: Option<usize>, p: TypeId, r: &mut Recipe| {
            if k.is_some_and(|k| covariant.contains(&k)) {
                r.text.push_str(&top);
                return;
            }
            let start = r.text.len();
            self.write_type(p, &mut linked_set, &subst, r);
            if k.is_some_and(|k| omitted.contains(&k)) {
                let written = Recipe {
                    text: r.text.split_off(start),
                    variables: false,
                };
                r.text.push_str(&written.or_null().text);
            }
        };
        for (i, p) in positional.iter().chain(optional.iter()).enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            write_parameter(positional_index.get(i).copied(), *p, &mut r);
        }
        r.text.push_str(if alphabetical { ";" } else { ";=" });
        for (i, (name, p, required)) in named.iter().enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            r.text.push_str(self.ctx.symbol_name(*name));
            r.text.push(':');
            write_parameter(named_index(*name), *p, &mut r);
            if *required {
                r.text.push('!');
            }
        }
        r.text.push('>');
        r
    }

    /// Does the type test of the annotation need the RTI? (type arguments that
    /// are not trivial, a type variable, `FutureOr`, a function or
    /// record type, a typedef.)
    pub fn annotation_needs_rti(&self, a: &ast::TypeAnnotation) -> bool {
        let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
        match &a.kind {
            TypeKind::Void => false,
            TypeKind::Function { .. } | TypeKind::Record { .. } => true,
            TypeKind::Named { name, args } => {
                let Some(last_one) = name.last() else {
                    return false;
                };
                if name.len() == 1
                    && (self.function_type_index(last_one.sym).is_some()
                        || self.local_type_index(last_one.sym).is_some()
                        || self.class_params().contains(&last_one.sym))
                    || self.core_type_name(name) == "FutureOr"
                {
                    return true;
                }
                let lib = self.ctx.program.unit(self.unit_id).library;
                let b = match &name[..] {
                    [p, t] => self.ctx.program.lookup_prefixed(lib, p.sym, t.sym),
                    _ => self.ctx.program.lookup(lib, last_one.sym),
                };
                if matches!(b.and_then(|b| b.getter), Some(Element::Typedef(_))) {
                    return true;
                }
                // Extension type: the test is that of the representation (without its own
                // class in the heap).
                if let Some(Element::Class(c)) = b.and_then(|b| b.getter)
                    && self.ctx.is_extension_type(c)
                {
                    return true;
                }
                !args.iter().all(|x| self.is_top_argument(unit_ast.ty(*x)))
            }
        }
    }
}

/// Registration of the universe at the program entry: name and number of parameters
/// of each class cited by the recipes (and by the classes of the program), the
/// supertype rules (the closure: the supertypes of the cited ones too), the
/// runtime shapes. Empty when the program uses no recipe at all.
pub fn register_universe(ctx: &Context, module: &mut Module) {
    // The universe is global to the executable; the SDK objects only supply the
    // recipes they use. The program entry registers the complete universe.
    if module.sdk_library {
        return;
    }
    let mut recipes: Vec<String> = Vec::new();
    let mut uses_rti = false;
    for f in &module.functions {
        let is_recipe = f.symbol.starts_with("df.rti.");
        for b in &f.blocks {
            for (_, inst, _) in &b.instructions {
                match inst {
                    Instruction::Const(Constant::String(s)) if is_recipe => recipes.push(s.clone()),
                    Instruction::CallRuntime { name, .. } if name.starts_with("dartforge_rti_") => {
                        uses_rti = true
                    }
                    _ => {}
                }
            }
        }
    }
    if recipes.is_empty() && !uses_rti && !module.sdk_mode {
        return;
    }
    // The `Type` object (`dartforge_rti_object_type`): the class and the selectors
    // used by the source SDK. Each type has a single canonical object.
    {
        let Some(u) = ctx
            .entry_lib
            .and_then(|l| ctx.program.library(l).units.first().copied())
        else {
            return;
        };
        let symbol = "df.$type.toString".to_string();
        let mut t = FnBuilder::new(ctx, u, symbol.clone(), "toString".to_string(), Type::Ref);
        let obj = Operand::Val(t.add_param("this".to_string(), Type::Ref));
        // Field 0 of `_Type` is the RTI ID, a scalar (`dartforge_rti_object_type`).
        // Under ARC, the read checks the real map of the field; the text gets an owner
        // in the ARC preparation (`optimize/arc/natives.rs`), not here.
        let read = if ctx.arc_memory {
            "dartforge_arc_read_field_scalar_v1"
        } else {
            "dartforge_object_get"
        };
        let id = t.emit(
            Instruction::CallRuntime {
                name: read.to_string(),
                args: vec![
                    (obj, Type::Ref),
                    (Operand::Constant(Constant::Int(0)), Type::I64),
                ],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let s = t.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_string".to_string(),
                args: vec![(id, Type::I64)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
        t.terminate(Terminator::Return(Some(s)));
        t.finish(module);
        // Synthesized body: the Dart convention (Ref Owned return) does not come from
        // `lower_function`; the uniform caller `toString$c` requires it.
        if ctx.arc_memory {
            module.dart_ref_returns.insert(symbol.clone());
        }
        let mut equality = FnBuilder::new(
            ctx,
            u,
            "df.$type.$3d$3d$c".to_string(),
            "==".to_string(),
            Type::Ref,
        );
        let recv = Operand::Val(equality.add_param("this".to_string(), Type::Ref));
        let args = Operand::Val(equality.add_param_vector(DartEntryVector::Arguments));
        equality.add_param_vector(DartEntryVector::Descriptor);
        equality.declare_arc_uniform_return();
        let other = equality.emit(
            Instruction::LoadIndexed {
                base: args,
                index: Operand::Constant(Constant::Int(0)),
            },
            Type::Ref,
        );
        let equal = equality.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_type_equal".to_string(),
                args: vec![(recv, Type::Ref), (other, Type::Ref)],
                ret_ty: Type::I8,
            },
            Type::I8,
        );
        let equal = equality.coerce(equal, Type::Ref);
        equality.terminate(Terminator::Return(Some(equal)));
        equality.finish(module);
        let mut hash = FnBuilder::new(
            ctx,
            u,
            "df.$type.hashCode$c".to_string(),
            "hashCode".to_string(),
            Type::Ref,
        );
        let recv = Operand::Val(hash.add_param("this".to_string(), Type::Ref));
        hash.add_param_vector(DartEntryVector::Arguments);
        hash.add_param_vector(DartEntryVector::Descriptor);
        hash.declare_arc_uniform_return();
        let value = hash.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_type_hash".to_string(),
                args: vec![(recv, Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let value = hash.coerce(value, Type::Ref);
        hash.terminate(Terminator::Return(Some(value)));
        hash.finish(module);
        let mut text = FnBuilder::new(
            ctx,
            u,
            "df.$type.toString$c".to_string(),
            "toString".to_string(),
            Type::Ref,
        );
        let recv = Operand::Val(text.add_param("this".to_string(), Type::Ref));
        text.add_param_vector(DartEntryVector::Arguments);
        text.add_param_vector(DartEntryVector::Descriptor);
        text.declare_arc_uniform_return();
        let value = text.emit_call_with_check(
            Instruction::CallStatic {
                symbol: symbol.clone(),
                args: vec![recv],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
        text.terminate(Terminator::Return(Some(value)));
        text.finish(module);
        let mut methods = vec![
            ("c:==".to_string(), "df.$type.$3d$3d$c".to_string()),
            ("g:hashCode".to_string(), "df.$type.hashCode$c".to_string()),
            ("c:toString".to_string(), "df.$type.toString$c".to_string()),
        ];
        // `_Type` is created by the runtime, outside the element hierarchy of the
        // program. It still inherits the members of `Object`, including the
        // private getter used by `identityHashCode(Object)` in hashSeed.
        if let Some(object) = ctx.core.object_class {
            for (selector, symbol) in super::sdk_source::method_table(ctx, object) {
                if !methods.iter().any(|(existing, _)| *existing == selector) {
                    methods.push((selector, symbol));
                }
            }
        }
        module
            .method_tables
            .push((TYPE_CLASS as u32, "df.mt.$type".to_string(), methods));
        module
            .table_functions
            .insert(TYPE_CLASS as u32, "df.mt.$type".to_string());
        module.classes.push(ClassDef {
            id: TYPE_CLASS as u32,
            name: "_Type".to_string(),
            field_count: 1,
            vtable: Vec::new(),
            to_string_symbol: Some(symbol),
        });
        // The `Type` object created in the runtime has no ClassElement of the
        // program. The RTI knows its type, but the nominal tests of the source
        // use the separate table of `dartforge_is_subclass`.
        if let Some(ty) = core_class(ctx, "Type").and_then(|c| ctx.class_id_of(c)) {
            module.subtyping_edges.push((TYPE_CLASS as u32, ty));
            if ty != TYPE_CLASS as u32 {
                module.pruning_class_ids.insert(TYPE_CLASS as u32);
            }
        }
    }
    let cited: BTreeSet<i64> = recipes.iter().flat_map(|r| class_citations(r)).collect();
    // The runtime shapes.
    let core = ctx.core;
    let shapes: Vec<(i64, Option<ClassId>)> = vec![
        (0, core.int_class),
        (1, core.double_class),
        (2, core.bool_class),
        (3, core.string_class),
        (4, core.list_class),
        (5, core.map_class),
        (6, core.set_class),
        (7, core.function_class),
        (8, core.record_class),
        (9, core.future_class),
        (10, core.object_class),
        (14, core_class(ctx, "Type")),
    ];
    let mut classes: Vec<ClassId> = Vec::new();
    let mut seen_set: std::collections::HashSet<ClassId> = std::collections::HashSet::new();
    let mut queue: Vec<ClassId> = Vec::new();
    for id in &cited {
        if let Some(c) = ctx.rti_id_class(*id) {
            queue.push(c);
        }
    }
    for (_, c) in &shapes {
        queue.extend(c.iter().copied());
    }
    for (i, _) in ctx.program.classes.iter().enumerate() {
        if ctx.class_id_of(ClassId(i as u32)).is_some() {
            queue.push(ClassId(i as u32));
        }
    }
    while let Some(c) = queue.pop() {
        if !seen_set.insert(c) {
            continue;
        }
        classes.push(c);
        if let Some(d) = ctx.outline.hierarchy.get(c) {
            for sup in d.supertypes.keys() {
                queue.push(*sup);
            }
        }
    }
    classes.sort_by_key(|c| ctx.id_rti(*c));
    let Some(u) = ctx
        .entry_lib
        .and_then(|l| ctx.program.library(l).units.first().copied())
    else {
        return;
    };
    // The registrations go into a constant TABLE that the runtime reads at once
    // (`dartforge_rti_init_table`), not into code: there are thousands of
    // SDK classes, and one call per registration gave a function of tens
    // of thousands of instructions that LLVM compiled on every `dartforge run`,
    // every JIT reload and every AOT link. One line per registration:
    // `C<id> <parameters> <name>`, `R<id> <recipe>`, `F<shape> <id>`.
    let mut table = RtiTable::default();
    let mut b = FnBuilder::new(ctx, u, RTI_START.to_string(), "rti".to_string(), Type::Void);
    // The runtime shapes first: reading a rule normalizes its types, and
    // `FutureOr<Null>` is `Future<Null>?` only once the runtime knows which
    // class is `Future` (`class H extends I<FutureOr<Null>?>`, `H() is
    // I<Future<Null>?>`).
    for (shape, c) in &shapes {
        if let Some(c) = c {
            table
                .head
                .push_str(&format!("F{shape} {}\n", ctx.id_rti(*c)));
            table.roots.push(ctx.id_rti(*c));
        }
    }
    for &c in &classes {
        let id = ctx.id_rti(c);
        let mut entry = RtiClass {
            id,
            ..Default::default()
        };
        let name_str = visible_name(ctx, c);
        let n = ctx
            .outline
            .classes
            .get(c.0 as usize)
            .map_or(0, |d| d.type_params.len());
        entry.lines.push_str(&format!("C{id} {n} {name_str}\n"));
        // Declaration-site variance (`class C<in T, inout U>`, the `variance`
        // experiment): the runtime compares those arguments the other way
        // (`in`) or both ways (`inout`); the codes of DDC's
        // `addTypeParameterVariances`.
        let variances: Vec<u8> = ctx
            .outline
            .classes
            .get(c.0 as usize)
            .map(|d| {
                d.type_params
                    .iter()
                    .map(|p| match ctx.table.param(*p).variance {
                        dartforge_types::table::Variance::Contravariant => 2,
                        dartforge_types::table::Variance::Invariant => 3,
                        _ => 0,
                    })
                    .collect()
            })
            .unwrap_or_default();
        if variances.iter().any(|v| *v != 0) {
            let digits: String = variances.iter().map(|v| char::from(b'0' + v)).collect();
            entry.lines.push_str(&format!("V{id} {digits}\n"));
        }
        // The library that declares the class and the declared name, for the
        // `reflectClass` of `dart:mirrors` (`runtime/src/mirrors.rs`).
        let class = &ctx.program.classes[c.0 as usize];
        let uri = ctx.program.library(class.library).uri.replace(' ', "%20");
        entry
            .lines
            .push_str(&format!("B{id} {uri} {}\n", ctx.symbol_name(class.name)));
        if let Some(line) = super::unsendable::line(ctx, c) {
            entry.lines.push_str(&line);
        }
        if let Some(d) = ctx.outline.hierarchy.get(c) {
            let mut sups: Vec<(i64, TypeId)> = d
                .supertypes
                .iter()
                .map(|(k, t)| (ctx.id_rti(*k), *t))
                .collect();
            sups.sort_by_key(|x| x.0);
            for (sup, t) in sups {
                // The rule is written in the parameters of the class itself (`P<i>`).
                let saved = (b.enclosing_class, b.class_by_tuple);
                b.enclosing_class = Some(c);
                b.class_by_tuple = false;
                let r = b.type_recipe(t);
                b.enclosing_class = saved.0;
                b.class_by_tuple = saved.1;
                entry.lines.push_str(&format!("R{id} {}\n", r.text));
                entry.cites.push(sup);
                entry.cites.extend(class_citations(&r.text));
            }
        }
        entry.cites.sort_unstable();
        entry.cites.dedup();
        table.classes.push(entry);
    }
    // The error classes that the runtime represents (ids 1000–1012).
    for (heap_id, name_str) in [
        (1000, "Exception"),
        (1001, "FormatException"),
        (1002, "StateError"),
        (1003, "ArgumentError"),
        (1004, "RangeError"),
        (1005, "UnsupportedError"),
        (1006, "StackTrace"),
        (1007, "Error"),
        (1008, "UnimplementedError"),
        (1009, "AssertionError"),
        (1010, "ConcurrentModificationError"),
        (1011, "TypeError"),
        (1012, "NoSuchMethodError"),
        (TYPE_CLASS, "Type"),
    ] {
        let Some(core_lib) = ctx.program.core else {
            continue;
        };
        let Some(sym) = ctx.interner.lookup(name_str) else {
            continue;
        };
        let Some(Element::Class(c)) = ctx.program.lookup(core_lib, sym).and_then(|b| b.getter)
        else {
            continue;
        };
        table
            .tail
            .push_str(&format!("F{heap_id} {}\n", ctx.id_rti(c)));
        table.roots.push(ctx.id_rti(c));
    }
    // `Object` and the classes with a fixed cid: the runtime makes their
    // values (lists, strings, boxes, closures, records, typed data) without an
    // allocation of the program that the pruning could see.
    table.roots.push(0);
    table.roots.extend(
        dartforge_runtime::layout::cid::SDK_CLASSES
            .iter()
            .map(|(cid, _, _)| i64::from(*cid)),
    );
    table.roots.sort_unstable();
    table.roots.dedup();
    let (bytes, compressed) = table_bytes(&table, None, &['B', 'U']);
    let data = b.emit(Instruction::ConstArray(table_words(&bytes)), Type::Ptr);
    b.emit(
        Instruction::CallRuntime {
            name: table_entry(compressed).to_string(),
            args: vec![
                (data, Type::Ptr),
                (
                    Operand::Constant(Constant::Int(bytes.len() as i64)),
                    Type::I64,
                ),
            ],
            ret_ty: Type::Void,
        },
        Type::Void,
    );
    b.terminate(Terminator::Return(None));
    b.finish(module);
    module.start_rti = Some(RTI_START.to_string());
    module.rti_table = Some(table);
}

/// The runtime entry that reads a table in `compressed` form or not: the
/// decompressor only enters a module whose table is large
/// (`dartforge_runtime::rti_table::THRESHOLD`).
pub fn table_entry(compressed: bool) -> &'static str {
    if compressed {
        "dartforge_rti_init_table_compressed"
    } else {
        "dartforge_rti_init_table"
    }
}

/// The bytes of `table` with only the classes of `keep` (all of them without
/// it), compressed from the threshold on, and whether they are compressed. Of
/// the lines that only some natives read, `B` (the library of each class, for
/// `dart:mirrors`) and `U` (the classes no message carries, for the ports),
/// only the kinds in `optional` stay.
pub fn table_bytes(
    table: &RtiTable,
    keep: Option<&std::collections::HashSet<i64>>,
    optional: &[char],
) -> (Vec<u8>, bool) {
    let mut text = table.head.clone();
    for c in &table.classes {
        if keep.is_none_or(|k| k.contains(&c.id)) {
            for l in c.lines.split_inclusive('\n') {
                if !l.starts_with(['B', 'U']) || l.starts_with(optional) {
                    text.push_str(l);
                }
            }
        }
    }
    text.push_str(&table.tail);
    // The large table goes compressed (`dartforge_runtime::rti_table`): 1.37
    // MB of text in new_sali/backend, ~260 KB compressed. A WebAssembly module
    // carries the decompressor (~17 KB) only for a table whose compression
    // saves more than that (a quarter of the text remains).
    let threshold = if crate::target::is_wasm() {
        WASM_COMPRESSION_THRESHOLD
    } else {
        dartforge_runtime::rti_table::THRESHOLD
    };
    let bytes = text.into_bytes();
    if bytes.len() >= threshold {
        (dartforge_runtime::rti_table::compress(&bytes), true)
    } else {
        (bytes, false)
    }
}

/// From this size on a WebAssembly module's RTI table goes compressed: at
/// about 4:1, the compression saves more than the ~17 KB of the decompressor
/// it brings in (`miniz_oxide`) from ~24 KB of text on.
const WASM_COMPRESSION_THRESHOLD: usize = 24 * 1024;

/// `bytes` packed into words (little-endian, like all the targets): the
/// module constant the table entry reads.
pub fn table_words(bytes: &[u8]) -> Vec<i64> {
    bytes
        .chunks(8)
        .map(|c| {
            let mut w = [0u8; 8];
            w[..c.len()].copy_from_slice(c);
            i64::from_le_bytes(w)
        })
        .collect()
}

/// The RTI ids a recipe cites (`C<id>`). Any text may be read: one that is
/// not a recipe only yields more ids, never fewer.
///
/// ```
/// use dartforge_emit_native::lower::rti::class_citations;
/// assert_eq!(class_citations("F<0;C12<C7?>;1;C-3;>"), vec![12, 7, -3]);
/// assert!(class_citations("Cat 1").is_empty());
/// ```
pub fn class_citations(r: &str) -> Vec<i64> {
    let b = r.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'C' && i + 1 < b.len() && (b[i + 1].is_ascii_digit() || b[i + 1] == b'-') {
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'-') {
                j += 1;
            }
            if let Ok(n) = r[i + 1..j].parse::<i64>() {
                out.push(n);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// The name of a class in `Type.toString()`: the VM's `Class::UserVisibleName`
/// replaces the internal implementations of `dart:core` and of
/// `dart:typed_data` by the public interface (`_Smi` → `int`,
/// `_GrowableList` → `List`, `_Uint8List` → `Uint8List`…); the others —
/// including the views (`_Uint8ArrayView`) and `_Map` — keep the declared
/// name. Outside the predefined ids, the VM only replaces the `_Future` of
/// `dart:async` by `Future` (the same `Class::GenerateUserVisibleName`
/// compares the name with `Symbols::_Future()` and the library with
/// `Library::AsyncLibrary()`); `_SyncCompleter`, `_ControllerStream`… keep
/// the declared name.
pub fn visible_name(ctx: &Context, c: ClassId) -> String {
    let class = &ctx.program.classes[c.0 as usize];
    let name_str = ctx.symbol_name(class.name);
    let lib = ctx.program.library(class.library).uri.as_str();
    let visible = match (lib, name_str) {
        ("dart:core", "_Smi" | "_Mint") => Some("int"),
        ("dart:core", "_Double") => Some("double"),
        (
            "dart:core",
            "_OneByteString"
            | "_TwoByteString"
            | "_ExternalOneByteString"
            | "_ExternalTwoByteString",
        ) => Some("String"),
        ("dart:core", "_List" | "_ImmutableList" | "_GrowableList") => Some("List"),
        ("dart:async", "_Future") => Some("Future"),
        ("dart:typed_data", n) => match n {
            "_Int8List" | "_ExternalInt8Array" => Some("Int8List"),
            "_Uint8List" | "_ExternalUint8Array" => Some("Uint8List"),
            "_Uint8ClampedList" | "_ExternalUint8ClampedArray" => Some("Uint8ClampedList"),
            "_Int16List" | "_ExternalInt16Array" => Some("Int16List"),
            "_Uint16List" | "_ExternalUint16Array" => Some("Uint16List"),
            "_Int32List" | "_ExternalInt32Array" => Some("Int32List"),
            "_Uint32List" | "_ExternalUint32Array" => Some("Uint32List"),
            "_Int64List" | "_ExternalInt64Array" => Some("Int64List"),
            "_Uint64List" | "_ExternalUint64Array" => Some("Uint64List"),
            "_Float32List" | "_ExternalFloat32Array" => Some("Float32List"),
            "_Float64List" | "_ExternalFloat64Array" => Some("Float64List"),
            "_Float32x4List" | "_ExternalFloat32x4Array" => Some("Float32x4List"),
            "_Int32x4List" | "_ExternalInt32x4Array" => Some("Int32x4List"),
            "_Float64x2List" | "_ExternalFloat64x2Array" => Some("Float64x2List"),
            "_Float32x4" => Some("Float32x4"),
            "_Int32x4" => Some("Int32x4"),
            "_Float64x2" => Some("Float64x2"),
            _ => None,
        },
        _ => None,
    };
    visible.unwrap_or(name_str).to_string()
}

/// Where a type check happens: it changes the end of the VM's message.
#[derive(Debug, Clone)]
pub enum CastContext {
    /// `v as T`: " in type cast".
    How,
    /// Implicit assignment of a `dynamic`: no suffix.
    Implicit,
    /// The parameter of a dynamic or covariant call: " of 'name'".
    Parameter(String),
}
