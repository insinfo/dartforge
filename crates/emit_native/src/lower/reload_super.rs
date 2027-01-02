//! `super` in code that an edit may leave behind (JIT reload).
//!
//! A closure or a suspended body goes on running after the edit of the superclass: it
//! gained the member, lost it, or has it at another place. In a session that gets edits
//! `super.m` in the body of a class is therefore a call of a selector of its own on
//! `this`, `c:m^<class>`. The method table of each class has an entry for it, the one that
//! `m` has in the table of what comes after `<class>`, and each generation writes these
//! entries again ([`lower`]). A method or an accessor that the superclass does not have
//! any more stays with the last one. A field does not: its entry reads a place of the
//! object that has something else now, and the call throws a `NoSuchMethodError`.

use super::fn_builder::FnBuilder;
use super::inheritance::SuperMember;
use super::members::{self, Evaluated};
use super::sdk_source::{self, AccessKind};
use super::typed_entry::MadeOver;
use crate::context::{Context, escape_str, unescape};
use crate::hir::{Constant, DartEntryVector, Instruction, Module, Operand, Type};
use dartforge_elements::model::{ClassId, FunctionKind, VariableId};
use dartforge_frontend::ast::{self, ExprId};
use dartforge_intern::SymbolId;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write;

const LINE: &str = "; df.super ";

/// What `super` of a class finds in the objects of a class of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuperEntry {
    /// The number of the class of the objects.
    class: u32,
    /// The selector of the call: that of the member, a `^` and [`body_path`].
    selector: String,
    /// The entry of the member; empty when a later generation must not use it.
    symbol: String,
}

/// The entries written in the IR of a generation.
pub(crate) fn of_ir(ir: &str) -> Vec<SuperEntry> {
    ir.lines()
        .filter_map(|l| {
            let mut parts = l.strip_prefix(LINE)?.split(' ');
            Some(SuperEntry {
                class: parts.next()?.parse().ok()?,
                selector: unescape(parts.next()?)?,
                symbol: parts.next()?.strip_prefix('-')?.to_string(),
            })
        })
        .collect()
}

/// Writes `entries` into the IR `out`, for the next generation ([`of_ir`]).
pub(crate) fn write(out: &mut String, entries: &[SuperEntry]) {
    for e in entries {
        let selector = escape_str(&e.selector);
        writeln!(out, "{LINE}{} {selector} -{}", e.class, e.symbol).unwrap();
    }
}

/// The body that uses `super`: the library and the name of its class, without a `^`, and
/// the number of the application when the class is a mixin that some class applies more than
/// once, from the second one on (`members::application_at`).
fn body_path(ctx: &Context, class: ClassId, application: usize) -> String {
    let c = ctx.program.class(class);
    let path = format!(
        "{}.{}",
        escape_str(&ctx.library_name(c.library)),
        escape_str(ctx.symbol_name(c.name))
    );
    match application {
        0 | 1 => path,
        n => format!("{path}#{n}"),
    }
}

impl FnBuilder<'_, '_> {
    /// `super.name` by its selector, in a session that gets edits; the result is `Ref`.
    /// `site` is the call, whose type arguments the method gets. `None` outside such a
    /// session, and in the SDK.
    pub(super) fn super_by_selector(
        &mut self,
        this: &Operand,
        name: SymbolId,
        access: AccessKind,
        evaluated: &[Evaluated],
        site: Option<(ExprId, &ast::Arguments)>,
    ) -> Option<Operand> {
        let ctx = self.ctx;
        let class = self.enclosing_class?;
        if !ctx.open_text || ctx.program.library(ctx.program.class(class).library).is_sdk {
            return None;
        }
        let member = self.super_function(class, name, access)?;
        let kind = ctx.program.functions[member].kind;
        let called = access == AccessKind::Call;
        if called && matches!(kind, FunctionKind::Getter | FunctionKind::ImplicitAccessor) {
            let value = self.super_by_selector(this, name, AccessKind::Read, &[], None)?;
            return Some(self.call_function_value(value, evaluated));
        }
        let none = Operand::Constant(Constant::Int(0));
        let tuple = if called && self.generic_function(member) {
            if let Some((call, arguments)) = site {
                self.arm_tuple(member, call, arguments);
            }
            self.armed_tuple.clone().unwrap_or(none)
        } else {
            none
        };
        let text = ctx.symbol_name(name).to_string();
        let plain = sdk_source::selector_string(ctx, access, &text, self.library());
        let repeated = members::repeated_mixins(ctx).contains_key(&class);
        let application = if repeated { self.mixin_application } else { 1 };
        let selector = format!("{plain}^{}", body_path(ctx, class, application));
        let value =
            self.call_by_selector_with_tuple(this.clone(), selector, evaluated, tuple.clone());
        if access != AccessKind::Write && !self.is_terminated() {
            let tearoff = access == AccessKind::Read
                && !matches!(kind, FunctionKind::Getter | FunctionKind::ImplicitAccessor);
            if !tearoff {
                for declaration in self.super_declarations(class, name, member) {
                    self.check_super_result(declaration, this, tuple.clone(), &value);
                }
            }
        }
        Some(value)
    }

    /// The member that `super.name` in the body of `class` reaches in this generation,
    /// when it is in the method tables.
    fn super_function(&self, class: ClassId, name: SymbolId, access: AccessKind) -> Option<usize> {
        let ctx = self.ctx;
        let setter = access == AccessKind::Write;
        let member = self.super_member(name, setter);
        if !matches!(member, SuperMember::OfMixin) {
            return self.function_of(member, name, setter);
        }
        // Each class has another member there, and it may be one of the SDK that the mixin
        // knows only from its `on` types.
        (self.mixin_super_targets(name, setter).into_iter())
            .find_map(|(_, target)| self.function_of(target.member, name, setter))
            .or_else(|| {
                let text = ctx.symbol_name(name);
                let key = if setter {
                    ctx.interner.lookup(&format!("{text}_="))?
                } else {
                    name
                };
                self.declarations_above(class, key).first().copied()
            })
    }

    /// The function of `member`, which `super.name` reaches.
    fn function_of(&self, member: SuperMember, name: SymbolId, setter: bool) -> Option<usize> {
        let ctx = self.ctx;
        match member {
            SuperMember::Function(f) | SuperMember::Application(f, _) => Some(f),
            SuperMember::Field(v) | SuperMember::FieldOfApplication(v, _) if setter => {
                self.implicit_setter(v)
            }
            SuperMember::Field(v) | SuperMember::FieldOfApplication(v, _) => {
                let var = ctx.program.variable(v);
                let members = &ctx.program.class(var.class?).instance_members;
                members.get(&var.name).map(|f| f.0 as usize)
            }
            SuperMember::Forwarded(c, made) => {
                let of_sdk = ctx.program.library(ctx.program.class(c).library).is_sdk;
                (!of_sdk).then_some(made.function.0 as usize)
            }
            SuperMember::Enum(_) if ctx.symbol_name(name) == "toString" => {
                sdk_source::object_to_string(ctx)
            }
            SuperMember::Enum(_) => {
                let members = &ctx
                    .program
                    .class(ctx.sdk_class("core", "Enum")?)
                    .instance_members;
                members.get(&name).map(|f| f.0 as usize)
            }
            SuperMember::Sdk => {
                let text = ctx.symbol_name(name);
                let key = if setter {
                    ctx.interner.lookup(&format!("{text}_="))
                } else {
                    Some(name)
                };
                self.sdk_super_implementation(key?)
            }
            SuperMember::OfMixin => None,
        }
    }

    /// The declarations with the type that the body of `class` counts on for `member`:
    /// it, or in a mixin those of the `on` types, as each class has another member there.
    fn super_declarations(&self, class: ClassId, name: SymbolId, member: usize) -> Vec<usize> {
        let ctx = self.ctx;
        if !members::fields_positioned_by_application(ctx, class) {
            return vec![member];
        }
        self.declarations_above(class, name)
    }

    /// The declarations of `name` in the types above `class`.
    fn declarations_above(&self, class: ClassId, name: SymbolId) -> Vec<usize> {
        let ctx = self.ctx;
        let above = ctx.outline.hierarchy.get(class).into_iter();
        let mut all: Vec<usize> = (above.flat_map(|d| d.supertypes.keys().copied()))
            .filter(|&s| s != class)
            .filter_map(|s| ctx.declared_for(s, name, self.library()))
            .map(|g| g.0 as usize)
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// `value`, what the superclass gave for `member`, has the type that this code knows:
    /// that of the object `this` and of the type arguments `tuple` of the call.
    fn check_super_result(
        &mut self,
        member: usize,
        this: &Operand,
        tuple: Operand,
        value: &Operand,
    ) {
        let ctx = self.ctx;
        let f = &ctx.program.functions[member];
        let declared = match f.variable {
            Some(field) => Some(members::variable_type(ctx, field)),
            None => ctx.outline.functions.get(member).map(|d| d.return_type),
        };
        let Some(declared) = declared.filter(|&t| !super::typed_entry::is_top(ctx, t)) else {
            return;
        };
        let tuple = self.generic_function(member).then_some(tuple);
        let this = self.coerce(this.clone(), Type::Ref);
        let value = self.coerce(value.clone(), Type::Ref);
        self.with_member_type_context(member, Some(this), tuple, |b| {
            let ty = b.type_rti(declared);
            b.cast_rti_in(value, ty, super::rti::CastContext::Implicit);
        });
    }
}

/// The entries of `super` in the method tables of the program, for the calls of this
/// generation and of the earlier ones.
pub(super) fn lower(ctx: &Context, module: &mut Module) {
    if !ctx.open_text {
        return;
    }
    let selectors = used(ctx, module);
    if selectors.is_empty() {
        return;
    }
    let mut above = Above {
        ctx,
        tables: HashMap::new(),
        fields: (0..ctx.program.variables.len())
            .filter(|&v| ctx.program.variables[v].class.is_some())
            .map(|v| sdk_source::field_symbol(ctx, VariableId(v as u32)))
            .collect(),
        made: HashSet::new(),
    };
    let mut thrown = HashSet::new();
    let mut present = BTreeSet::new();
    for i in 0..ctx.program.classes.len() {
        let kid = ClassId(i as u32);
        let Some(id) = ctx.class_id_of(kid) else {
            continue;
        };
        let Some(place) = (module.method_tables.iter()).position(|(c, _, _)| *c == id) else {
            continue;
        };
        present.insert(id);
        let chain = members::full_linearization(ctx, kid);
        let bodies: Vec<String> = (0..chain.len())
            .map(|p| body_path(ctx, chain[p], members::application_at(&chain, p)))
            .collect();
        for (path, members) in &selectors {
            let of = bodies.iter().position(|b| b == path);
            for member in members {
                let selector = format!("{member}^{path}");
                let found = of.and_then(|of| above.entry(module, kid, &chain, of, member));
                let same = |e: &&SuperEntry| e.class == id && e.selector == selector;
                let earlier = ctx.previous_super.iter().find(same);
                let (symbol, lasts) = match (found, earlier) {
                    (Some(found), _) => (found.symbol, !found.of_field),
                    (None, Some(e)) if !e.symbol.is_empty() => (e.symbol.clone(), true),
                    (None, None) if of.is_none() => continue,
                    (None, _) => {
                        let symbol = format!("df.super.lost.{}", escape_str(member));
                        if thrown.insert(symbol.clone()) {
                            lost(ctx, module, kid, member, symbol.clone());
                        }
                        (symbol, false)
                    }
                };
                module.super_entries.push(SuperEntry {
                    class: id,
                    selector: selector.clone(),
                    symbol: if lasts { symbol.clone() } else { String::new() },
                });
                module.method_tables[place].2.push((selector, symbol));
            }
        }
    }
    // Objects of a class that left the program keep the table that they have.
    let left = ctx.previous_super.iter();
    let left = left.filter(|e| !present.contains(&e.class)).cloned();
    module.super_entries.extend(left);
}

/// Writes the entry `symbol`, for a class whose superclasses do not have `member`: the
/// object, one of class `kid` or of another, gets the call as an `Invocation`.
fn lost(ctx: &Context, module: &mut Module, kid: ClassId, member: &str, symbol: String) {
    let unit = sdk_source::unit_of(ctx, kid).expect("a class of the program");
    let (access, name) = member.split_once(':').unwrap_or(("c", member));
    let code = match access {
        "g" => 1,
        "s" => 3,
        _ => 0,
    };
    // As `Context::symbol_text`.
    let name = match name.split_once('@') {
        Some((name, library)) => {
            let library = super::closures::hash_name(library) as u64;
            format!("{name}@{library:016x}")
        }
        None => name.to_string(),
    };
    let mut b = FnBuilder::new(ctx, unit, symbol, name.clone(), Type::Ref);
    let this = Operand::Val(b.add_param("this".to_string(), Type::Ref));
    let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
    let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
    b.declare_arc_uniform_return();
    b.nsm_on_mismatch = Some((this, name, code));
    b.refuse_arguments(&args, &desc);
    b.finish(module);
}

/// The selectors of `super` that the code of the session calls: the members, by the path
/// of the class of the body.
fn used(ctx: &Context, module: &Module) -> Vec<(String, Vec<String>)> {
    let mut all: BTreeSet<(&str, &str)> = BTreeSet::new();
    let code = module.functions.iter().flat_map(|f| &f.blocks);
    for (_, instruction, _) in code.flat_map(|b| &b.instructions) {
        if let Instruction::CallSelector { selector, .. } = instruction
            && let Some((member, path)) = selector.rsplit_once('^')
        {
            all.insert((path, member));
        }
    }
    for e in &ctx.previous_super {
        if let Some((member, path)) = e.selector.rsplit_once('^') {
            all.insert((path, member));
        }
    }
    let mut by_class: Vec<(String, Vec<String>)> = Vec::new();
    for (path, member) in all {
        match by_class.last_mut().filter(|(p, _)| p == path) {
            Some((_, members)) => members.push(member.to_string()),
            None => by_class.push((path.to_string(), vec![member.to_string()])),
        }
    }
    by_class
}

/// What `super` finds in the objects of a class.
struct Found {
    /// The entry of the member.
    symbol: String,
    /// It is a field: the entry counts on its place in the object.
    of_field: bool,
}

/// The members above a class, by selector.
struct Above<'c, 'p> {
    ctx: &'c Context<'p>,
    /// The method tables of the superclasses.
    tables: HashMap<ClassId, HashMap<String, String>>,
    /// What the symbols of the entries of the fields begin with.
    fields: HashSet<String>,
    /// The entries that only `super` uses, which the module has already.
    made: HashSet<String>,
}

impl Above<'_, '_> {
    /// The entry of `member` in what comes after the body at position `of` of `chain`, the
    /// linearization of class `kid`: the mixins applied over it, and then the superclass.
    fn entry(
        &mut self,
        module: &mut Module,
        kid: ClassId,
        chain: &[ClassId],
        of: usize,
        member: &str,
    ) -> Option<Found> {
        let ctx = self.ctx;
        // The class that has the body or applies it, and where its superclass begins.
        let mut class = kid;
        let (superclass, end) = loop {
            let superclass = ctx.program.class(class).supertype_class;
            let rest = superclass.map_or(0, |s| members::full_linearization(ctx, s).len());
            let end = chain.len().checked_sub(rest)?;
            if of < end {
                break (superclass, end);
            }
            class = superclass?;
        };
        if let Some(found) = self.made_for_super(module, kid, chain, of, end, member) {
            return Some(found);
        }
        for applied in of + 1..end {
            let entries = sdk_source::applied_members(ctx, class, chain, applied);
            if let Some((_, symbol)) = entries.into_iter().find(|(s, _)| s == member) {
                return Some(self.found(symbol));
            }
        }
        let superclass = superclass.or(ctx.core.object_class)?;
        let symbol = self.table(module, superclass).get(member).cloned()?;
        Some(self.found(symbol))
    }

    fn found(&self, symbol: String) -> Found {
        let base = symbol.rsplit_once('$').map(|(base, _)| base);
        let of_field = base.is_some_and(|b| self.fields.contains(b));
        Found { symbol, of_field }
    }

    /// The entry of a member that no method table has as `super` uses it: the text of a value
    /// of an enum with a `toString` of its own, the field of a mixin in an application that is
    /// not the outermost one, and a function with the covariant parameters of what the front
    /// end makes between the mixins. The arguments of [`Self::entry`], with the position
    /// `end` of the superclass of the class that applies the body.
    fn made_for_super(
        &mut self,
        module: &mut Module,
        kid: ClassId,
        chain: &[ClassId],
        of: usize,
        end: usize,
        member: &str,
    ) -> Option<Found> {
        let ctx = self.ctx;
        let (access, name) = member.split_once(':')?;
        let text = name.split_once('@').map_or(name, |(name, _)| name);
        let name = ctx.interner.lookup(text)?;
        let key = match access {
            "s" => ctx.interner.lookup(&format!("{text}_="))?,
            _ => name,
        };
        let unit = sdk_source::unit_of(ctx, chain[of])?;
        let b = FnBuilder::new(ctx, unit, String::new(), String::new(), Type::Ref);
        let (function, application) = match b.search_after(kid, chain, of, name, Some(key)) {
            SuperMember::Enum(_) if text == "index" => {
                let symbol = self.table(module, kid).get(member).cloned()?;
                return Some(self.found(symbol));
            }
            SuperMember::Enum(class) => {
                let c = ctx.program.class(class);
                let base = format!(
                    "df.{}.{}.$enumSuper",
                    escape_str(&ctx.library_name(c.library)),
                    escape_str(ctx.symbol_name(c.name))
                );
                if self.made.insert(base.clone()) {
                    let unit = sdk_source::unit_of(ctx, class)?;
                    let text =
                        |b: &mut FnBuilder<'_, '_>, this: Operand| b.enum_value_text(class, this);
                    let tearoff =
                        |b: &mut FnBuilder<'_, '_>, this: Operand| b.enum_text_tearoff(class, this);
                    sdk_source::text_entries(ctx, module, unit, &base, &text, &tearoff);
                }
                return Some(self.found(format!("{base}${access}")));
            }
            SuperMember::FieldOfApplication(field, application) => {
                let application = Some(application);
                let base = sdk_source::application_field_symbol(ctx, field, application);
                if self.made.insert(base.clone()) {
                    sdk_source::lower_field_adapters_at(ctx, module, field, application);
                }
                return Some(Found {
                    symbol: format!("{base}${access}"),
                    of_field: true,
                });
            }
            SuperMember::Function(f) => (f, 1),
            SuperMember::Application(f, application) => (f, application),
            SuperMember::Field(_)
            | SuperMember::Forwarded(..)
            | SuperMember::Sdk
            | SuperMember::OfMixin => return None,
        };
        let f = &ctx.program.functions[function];
        if access != "g" || f.kind == FunctionKind::Getter {
            return None;
        }
        let applied = members::fields_positioned_by_application(ctx, chain[of]);
        let maker = if applied { kid } else { chain[of] };
        let made = MadeOver::find(ctx, maker, &chain[of + 1..], function);
        if made.is_empty() {
            return None;
        }
        // The table of the superclass has what is made there.
        let above = (end..chain.len())
            .any(|p| Some(chain[p]) == f.class && members::application_at(chain, p) == application);
        let between = (of + 1..end).any(|p| Some(chain[p]) == f.class);
        if above && !between {
            let superclass = *chain.get(end)?;
            if MadeOver::find(ctx, superclass, &chain[end..], function).name() == made.name() {
                return None;
            }
        }
        let base = members::application_symbol(ctx, function, application);
        let symbol = format!("{base}$cov{}$g", made.name());
        if self.made.insert(symbol.clone()) {
            sdk_source::lower_made_tearoff(
                ctx,
                module,
                function,
                application,
                &made,
                symbol.clone(),
            );
        }
        Some(self.found(symbol))
    }

    fn table(&mut self, module: &mut Module, class: ClassId) -> &HashMap<String, String> {
        if !self.tables.contains_key(&class) {
            let table = self.table_of(module, class);
            self.tables.insert(class, table);
        }
        &self.tables[&class]
    }

    fn table_of(&mut self, module: &mut Module, class: ClassId) -> HashMap<String, String> {
        let ctx = self.ctx;
        let id = ctx.class_id_of(class);
        let written = (module.method_tables.iter()).find(|(c, _, _)| Some(*c) == id);
        if let Some((_, _, pairs)) = written {
            return pairs.iter().cloned().collect();
        }
        // An abstract class, or one of the SDK. What a superclass passes to its
        // `noSuchMethod` is only in the table of that one.
        let members = sdk_source::table_of_superclass(ctx, module, class);
        let mut table = match ctx.program.class(class).supertype_class {
            Some(superclass) => self.table(module, superclass).clone(),
            None => HashMap::new(),
        };
        table.extend(members);
        table
    }
}
