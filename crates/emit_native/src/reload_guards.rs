//! The edits that hot reload does not apply to a running program yet.
//!
//! A generation writes into its IR what the live code and the live objects were compiled
//! for (`; df.guard …`): the type of each variable, the number of type parameters of each
//! class, whether it is an enum, and the type that its superclasses give to each field it
//! inherits. An edit that changes one of them would leave a value where the new code reads
//! another type. The CLI compares both programs ([`changes`]) before the publication: the
//! edit does not go in, and the program goes on.

use crate::context::{Context, escape_str, unescape};
use dartforge_elements::model::{ClassId, ClassKind, UnitId, VariableId, VariableRef};
use std::collections::HashMap;
use std::fmt::Write;

const PREFIX: &str = "; df.guard ";

/// The type of a variable.
const VARIABLE: &str = "variable";
/// The number of type parameters of a class.
const PARAMETERS: &str = "parameters";
/// Whether a class is an enum.
const ENUM: &str = "enum";
/// The type of an inherited field, with the type arguments of the superclasses.
const INHERITED: &str = "inherited";

/// One thing that an edit may not change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guard {
    kind: String,
    /// The declaration, with its library.
    key: String,
    /// What both programs must have in common.
    value: String,
    /// The declaration and `value`, as the message writes them.
    name: String,
    shown: String,
    /// `file:line` of the declaration.
    place: String,
}

impl Guard {
    fn read(line: &str) -> Option<Self> {
        let mut parts = line.strip_prefix(PREFIX)?.split(' ').map(unescape);
        let mut part = || parts.next().flatten();
        Some(Self {
            kind: part()?,
            key: part()?,
            value: part()?,
            name: part()?,
            shown: part()?,
            place: part()?,
        })
    }

    /// The change from `self` to `now`, in one line.
    fn change(&self, now: &Self) -> String {
        let (place, name, old, new) = (&now.place, &now.name, &self.shown, &now.shown);
        match self.kind.as_str() {
            VARIABLE => {
                format!("{place}: the variable `{name}` changed its type from {old} to {new}")
            }
            PARAMETERS => format!(
                "{place}: `{name}` changed its number of type parameters from {old} to {new}"
            ),
            ENUM => format!("{place}: `{name}` was {old} and is {new} now"),
            _ if old == new => {
                format!("{place}: the type arguments of a superclass give `{name}` another type")
            }
            _ => format!(
                "{place}: the type arguments of the superclass give `{name}` another type ({old} to {new})"
            ),
        }
    }
}

/// The guards written into the IR of a generation.
pub(crate) fn of_ir(ir: &str) -> Vec<Guard> {
    ir.lines().filter_map(Guard::read).collect()
}

/// Writes `guards` into the IR `out`.
pub(crate) fn write(out: &mut String, guards: &[Guard]) {
    for g in guards {
        let parts = [&g.kind, &g.key, &g.value, &g.name, &g.shown, &g.place].map(|p| escape_str(p));
        writeln!(out, "{PREFIX}{}", parts.join(" ")).unwrap();
    }
}

/// What the program of IR `after` changed in the one of IR `before` that a running program
/// cannot take, one line for each, with the file and the declaration.
///
/// ```
/// let guard = |ty: &str| format!("; df.guard variable n {ty} n {ty} a$2edart$3a1\n");
/// let changes = dartforge_emit_native::reload_guards::changes(&guard("int"), &guard("num"));
/// assert_eq!(changes, ["a.dart:1: the variable `n` changed its type from int to num"]);
/// assert!(dartforge_emit_native::reload_guards::changes(&guard("int"), "").is_empty());
/// ```
pub fn changes(before: &str, after: &str) -> Vec<String> {
    let before = of_ir(before);
    let old: HashMap<_, _> = before.iter().map(|g| ((&g.kind, &g.key), g)).collect();
    of_ir(after)
        .iter()
        .filter_map(|now| {
            let was = old.get(&(&now.kind, &now.key))?;
            (was.value != now.value).then(|| was.change(now))
        })
        .collect()
}

/// The guards of the program and, for the declarations that it no longer has, those of the
/// `previous` generation: their values are still alive, and the declaration may come back.
pub(crate) fn of_program(ctx: &Context, previous: Vec<Guard>) -> Vec<Guard> {
    let mut guards = Vec::new();
    let mut places = Places {
        ctx,
        lines: HashMap::new(),
    };
    for i in 0..ctx.program.classes.len() {
        class_guards(ctx, &mut places, ClassId(i as u32), &mut guards);
    }
    for i in 0..ctx.program.variables.len() {
        guards.extend(variable_guard(ctx, &mut places, VariableId(i as u32)));
    }
    let present: std::collections::HashSet<_> = guards
        .iter()
        .map(|g| (g.kind.clone(), g.key.clone()))
        .collect();
    guards.extend(
        (previous.into_iter()).filter(|g| !present.contains(&(g.kind.clone(), g.key.clone()))),
    );
    guards
}

/// Where the lines of each unit start, found once.
struct Places<'c, 'a> {
    ctx: &'c Context<'a>,
    lines: HashMap<UnitId, Vec<usize>>,
}

impl Places<'_, '_> {
    /// `file:line` of the byte `offset` of `unit`.
    fn at(&mut self, unit: UnitId, offset: usize) -> String {
        let program = self.ctx.program;
        let starts = self.lines.entry(unit).or_insert_with(|| {
            let source = program.unit(unit).source.as_bytes();
            let ends = source.iter().enumerate().filter(|(_, b)| **b == b'\n');
            std::iter::once(0).chain(ends.map(|(i, _)| i + 1)).collect()
        });
        let line = starts.partition_point(|&start| start <= offset);
        format!("{}:{line}", program.unit_path(unit))
    }
}

fn class_guards(ctx: &Context, places: &mut Places, id: ClassId, guards: &mut Vec<Guard>) {
    let class = ctx.program.class(id);
    // The application `S with M` of a class has no declaration of its own; an extension
    // type has no objects.
    let Some(declaration) = class.decl else {
        return;
    };
    if ctx.program.library(class.library).is_sdk || class.kind == ClassKind::ExtensionType {
        return;
    }
    let name = ctx.symbol_name(class.name);
    let key = format!("{}:{name}", ctx.library_name(class.library));
    let span = (ctx.program.unit(declaration.unit).ast)
        .decl(declaration.decl)
        .span;
    let place = places.at(declaration.unit, span.start);
    let mut add = |kind: &str, key: String, value: String, name: String, shown: String| {
        guards.push(Guard {
            kind: kind.to_string(),
            key,
            value,
            name,
            shown,
            place: place.clone(),
        });
    };
    let parameters = class.type_params.len().to_string();
    add(
        PARAMETERS,
        key.clone(),
        parameters.clone(),
        name.to_string(),
        parameters,
    );
    let kind = if class.kind == ClassKind::Enum {
        "an enum"
    } else {
        "a class"
    };
    add(
        ENUM,
        key.clone(),
        kind.to_string(),
        name.to_string(),
        kind.to_string(),
    );
    let inherited = ctx.inherited_field_types(id);
    if inherited.is_empty() {
        return;
    }
    let types = &ctx.outline.classes[id.0 as usize];
    let shown: Vec<String> = (types.supertype.iter().chain(types.mixins.iter()))
        .map(|&t| ctx.table.format(t, ctx.interner, ctx.program))
        .collect();
    for (field, owner, identity) in inherited {
        add(
            INHERITED,
            format!("{key}:{owner}:{field}"),
            identity,
            format!("{name}.{field}"),
            shown.join(", "),
        );
    }
}

fn variable_guard(ctx: &Context, places: &mut Places, id: VariableId) -> Option<Guard> {
    let var = ctx.program.variable(id);
    if var.const_
        || var.external
        || ctx.program.library(var.library).is_sdk
        || !crate::lower::is_global(ctx, id)
    {
        return None;
    }
    let (unit, span) = match var.node {
        VariableRef::TopLevel { unit, decl, .. } => {
            (unit, ctx.program.unit(unit).ast.decl(decl).span)
        }
        VariableRef::Field { unit, member, .. } => {
            (unit, ctx.program.unit(unit).ast.member(member).span)
        }
        _ => return None,
    };
    let ty = crate::lower::members::variable_type(ctx, id);
    let shown = ctx.table.format(ty, ctx.interner, ctx.program);
    Some(Guard {
        kind: VARIABLE.to_string(),
        key: crate::lower::global_value_symbol(ctx, id),
        value: (ctx.layout_type_identity(ty)).unwrap_or_else(|| format!("?{shown}")),
        name: ctx.symbol_name(var.name).to_string(),
        shown,
        place: places.at(unit, span.start),
    })
}
