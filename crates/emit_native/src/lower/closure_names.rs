//! What a closure entry says of its function when a call does not match it.
//!
//! The `NoSuchMethodError` of such a call names the function and gives its
//! signature as declared (`Found: main.<anonymous closure>(int) => int`). Each
//! uniform entry passes a constant text to the runtime
//! (`dartforge_nsm_closure`), only on that path:
//!
//! ```text
//! text  := entry ('\n' id (',' id)* '\t' entry)*
//! entry := name ['\t' base ',' outer (',' start)* '/' recipe]
//! ```
//!
//! The first entry is that of the function; the others, in the tear-off of a method
//! that the receiver may override, are those of the implementation of each class
//! id. The signature is a type recipe (`rti.rs`) with the variables left in it,
//! and what their names need (`TypeNames` in the runtime): how many type
//! arguments of the superclass the class does not repeat, how many type parameters
//! the enclosing functions have, and where those of each one start. It is left out
//! when the type of the closure itself has the same text.

use super::fn_builder::FnBuilder;
use super::rti::Recipe;
use super::sdk_source::Implementation;
use crate::context::Context;
use dartforge_elements::model::{ClassId, FunctionKind};
use dartforge_intern::SymbolId;
use dartforge_types::table::{Type, TypeId};

/// Above this many classes with another implementation, the tear-off names the
/// member it was read from.
const MOST_CLASSES: usize = 64;

/// The name the front end of the VM gives the unnamed extension `e`: its
/// position among the extensions of the library, from 1.
pub(super) fn unnamed_extension(
    ctx: &Context,
    e: dartforge_elements::model::ExtensionId,
) -> String {
    let library = ctx.program.extension(e).library;
    let position = ctx.program.extensions[..=e.0 as usize]
        .iter()
        .filter(|x| x.library == library)
        .count();
    format!("_extension#{position}")
}

/// The function a tear-off of `fid` makes, as the VM names it. The compiler of
/// the VM lowers the members of extensions and extension types to top-level
/// functions, and a tear-off of an instance one to a closure inside a getter.
/// `concrete`: the named mixin application that forwards the constructor, whose
/// owner is then the last mixin (`M.A.named` of `class A = C with M`).
fn tearoff_function(ctx: &Context, fid: usize, concrete: Option<ClassId>) -> String {
    let f = &ctx.program.functions[fid];
    let name = ctx.symbol_name(f.name);
    let constructor = is_constructor(ctx, fid);
    if let Some(c) = concrete {
        let class = super::rti::visible_name(ctx, c);
        let mixin = ctx.program.classes[c.0 as usize].mixin_classes.last();
        let owner = mixin.map_or_else(|| class.clone(), |&m| super::rti::visible_name(ctx, m));
        let dot = if name.is_empty() { "" } else { "." };
        return format!("{owner}.{class}{dot}{name}");
    }
    let owner = match (f.class, f.extension) {
        (_, Some(e)) => match ctx.program.extension(e).name {
            Some(n) => ctx.symbol_name(n).to_string(),
            None => unnamed_extension(ctx, e),
        },
        (Some(c), None) => super::rti::visible_name(ctx, c),
        (None, None) => return name.to_string(),
    };
    let lowered = f.extension.is_some() || f.class.is_some_and(|c| ctx.is_extension_type(c));
    match (lowered, constructor) {
        (true, true) => lowered_constructor(&owner, name),
        (true, false) if f.static_ => format!("{owner}|{name}"),
        (true, false) => format!("{owner}.{name}.<anonymous closure>"),
        (false, true) if name.is_empty() => format!("{owner}.{owner}"),
        (false, true) => format!("{owner}.{owner}.{name}"),
        (false, false) => format!("{owner}.{name}"),
    }
}

/// The name of the tear-off of a static member of an extension or of an extension
/// type, or of a constructor of the latter: the compiler of the VM lowers them to
/// top-level functions.
pub(super) fn lowered_function(ctx: &Context, fid: usize) -> Option<String> {
    let f = &ctx.program.functions[fid];
    let lowered = f.extension.is_some() || f.class.is_some_and(|c| ctx.is_extension_type(c));
    (lowered && (f.static_ || is_constructor(ctx, fid))).then(|| tearoff_function(ctx, fid, None))
}

/// The tear-off of the constructor `name` of the extension type `owner`.
pub(super) fn lowered_constructor(owner: &str, name: &str) -> String {
    let name = if name.is_empty() { "new" } else { name };
    format!("{owner}|constructor#_#{name}#tearOff")
}

pub(super) fn is_constructor(ctx: &Context, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    f.factory
        || matches!(
            f.kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        )
}

/// How many type arguments an instance of `c` has before the type parameters of
/// `c`: those of the superclass, except the last ones that are the first
/// parameters of `c` (`class H<V> extends G<int, V>` has one).
fn superclass_type_arguments(ctx: &Context, c: ClassId) -> usize {
    let mut classes = vec![c];
    while let Some(s) = ctx.program.classes[classes[classes.len() - 1].0 as usize].supertype_class
        && !classes.contains(&s)
    {
        classes.push(s);
    }
    // From the top of the hierarchy: the arguments before those of the class, and
    // all of them.
    let (mut before, mut all) = (0, 0);
    for (i, &c) in classes.iter().enumerate().rev() {
        let Some(data) = ctx.outline.hierarchy.get(c) else {
            return 0;
        };
        let params = &data.type_params;
        let passed = classes
            .get(i + 1)
            .and_then(|s| data.supertypes.get(s))
            .map(|&t| match ctx.table.get(t) {
                Type::Interface { args, .. } => args.to_vec(),
                _ => Vec::new(),
            })
            .unwrap_or_default();
        let is_param = |t: TypeId, k: usize| {
            matches!(ctx.table.get(t), Type::TypeParameter { param, nullable: false }
                if *param == params[k])
        };
        let shared = (1..=params.len().min(passed.len()))
            .rev()
            .find(|&n| {
                let last = &passed[passed.len() - n..];
                last.iter().enumerate().all(|(k, &t)| is_param(t, k))
            })
            .unwrap_or(0);
        before = all - shared;
        all = before + params.len();
    }
    before
}

/// Whether the recipe has a generic function type.
fn has_generics(recipe: &str) -> bool {
    recipe
        .match_indices("F<")
        .any(|(i, _)| !recipe[i + 2..].starts_with('0'))
}

impl FnBuilder<'_, '_> {
    /// The entry of the text for the function `name` of type `recipe`, a member
    /// of `class`. `instantiated`: the type of the closure is not the declared one.
    fn closure_entry_text(
        &self,
        name: String,
        recipe: &Recipe,
        class: Option<ClassId>,
        outer: usize,
        instantiated: bool,
    ) -> String {
        let numbered = outer > 0 && has_generics(&recipe.text);
        if !recipe.variables && !numbered && !instantiated {
            return name;
        }
        let base = class.map_or(0, |c| superclass_type_arguments(self.ctx, c));
        let mut text = format!("{name}\t{base},{outer}");
        if outer > 0 {
            for start in &self.local_param_starts {
                text.push_str(&format!(",{start}"));
            }
        }
        text.push('/');
        text.push_str(&recipe.text);
        text
    }

    /// The text of the closure whose body is `symbol`, of static type `typ`, made
    /// by this function.
    pub(super) fn closure_text(&self, symbol: &str, typ: Option<TypeId>) -> String {
        let name = crate::hir::visible_name(symbol).unwrap_or_default();
        match typ {
            Some(t) if matches!(self.ctx.table.get(t), Type::Function { .. }) => {
                let recipe = self.type_recipe(t);
                self.closure_entry_text(
                    name,
                    &recipe,
                    self.enclosing_class,
                    self.tuple_size(),
                    false,
                )
            }
            _ => name,
        }
    }

    /// The text of the tear-off of `fid`. `by_receiver`: the function is the
    /// implementation of the class of the receiver. `instantiated`: the tear-off
    /// has its type arguments (`f<int>`, `C<int>.new`).
    pub(super) fn tearoff_text(
        &mut self,
        fid: usize,
        concrete: Option<ClassId>,
        by_receiver: bool,
        instantiated: bool,
    ) -> String {
        // The variables of the class are those of the receiver, never the tuple of
        // the current function.
        let by_tuple = std::mem::replace(&mut self.class_by_tuple, false);
        let starts = std::mem::take(&mut self.local_param_starts);
        let entry = |b: &Self, g: usize| {
            let name = tearoff_function(b.ctx, g, concrete);
            // The signature of a constructor that a mixin application forwards
            // is that of the superclass: the type of the closure is the right one.
            match b.tearoff_declared_recipe(g).filter(|_| concrete.is_none()) {
                Some(r) => {
                    let class = b.ctx.program.functions[g].class;
                    // The compiler of the VM makes a function of the owner's type
                    // parameters out of a member of an extension or extension type.
                    let outer = b.receiver_pattern(g).map_or(0, |(n, _)| n);
                    b.closure_entry_text(name, &r, class, outer, instantiated)
                }
                None => name,
            }
        };
        let mut text = entry(self, fid);
        if by_receiver {
            for (g, ids) in self.other_implementations(fid) {
                let ids: Vec<String> = ids.iter().map(i64::to_string).collect();
                text.push_str(&format!("\n{}\t{}", ids.join(","), entry(self, g)));
            }
        }
        self.class_by_tuple = by_tuple;
        self.local_param_starts = starts;
        text
    }

    /// The text of the tear-off of the primary constructor `name` of the extension
    /// type `c`, of representation `rep`. `instantiated`: as in
    /// [`Self::tearoff_text`].
    pub(super) fn primary_constructor_text(
        &self,
        c: ClassId,
        name: SymbolId,
        rep: Option<TypeId>,
        instantiated: bool,
    ) -> String {
        let owner = super::rti::visible_name(self.ctx, c);
        let name = lowered_constructor(&owner, self.ctx.symbol_name(name));
        match rep {
            Some(rep) => {
                let recipe = self.primary_constructor_recipe(c, rep);
                self.closure_entry_text(name, &recipe, None, 0, instantiated)
            }
            None => name,
        }
    }

    /// The implementations of the method `fid` other than itself, with the ids of
    /// the classes that run each one.
    fn other_implementations(&self, fid: usize) -> Vec<(usize, Vec<i64>)> {
        let f = &self.ctx.program.functions[fid];
        let Some(class) = f.class else {
            return Vec::new();
        };
        let key = self.ctx.symbol_name(f.name);
        let mut groups: Vec<(usize, Vec<i64>)> = Vec::new();
        let by_class = super::sdk_source::implementations_by_class(self.ctx, class, key);
        for (id, i) in by_class.unwrap_or_default() {
            let (Implementation::Function(g) | Implementation::Application(g, _)) = i else {
                continue;
            };
            if g == fid {
                continue;
            }
            match groups.iter_mut().find(|(x, _)| *x == g) {
                Some((_, ids)) => ids.push(id),
                None => groups.push((g, vec![id])),
            }
        }
        if groups.iter().map(|(_, ids)| ids.len()).sum::<usize>() > MOST_CLASSES {
            return Vec::new();
        }
        groups
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_function_types_are_found_in_a_recipe() {
        assert!(!has_generics("F<0;V;1;C3;>"));
        assert!(has_generics("F<0;V;1;F<1;B0;1;B0;>;>"));
        assert!(has_generics("F<2;B0;1;B0,B1;>"));
        assert!(!has_generics("C4<D>"));
    }

    #[test]
    fn the_tear_off_of_an_extension_type_constructor_has_the_lowered_name() {
        assert_eq!(lowered_constructor("X", ""), "X|constructor#_#new#tearOff");
        assert_eq!(lowered_constructor("X", "a"), "X|constructor#_#a#tearOff");
    }
}
