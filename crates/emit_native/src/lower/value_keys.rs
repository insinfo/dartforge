//! The key of a constant by its value, for the comparisons of patterns.
//!
//! Two cases that compare the matched value with the same constant call its
//! `==` once, whatever the names of the constant are (`ConstantKey` of the CFE,
//! by the evaluated constant): with `const one = V(1); const alsoOne = one;`,
//! the cases `one`, `alsoOne` and `const V(1)` have one key.
//!
//! The key of `constants.rs` keeps the name of a constant that is not a
//! primitive nor a `String`: there it names the lazy global of an expression,
//! and the run time unifies the objects of equal contents.

use super::fn_builder::FnBuilder;
use super::locals::{LocalConst, LocalConsts};
use crate::context::Context;
use dartforge_elements::model::{Element, LibraryId, UnitId, VariableId, VariableRef};
use dartforge_frontend::ast::{self, CollectionElement, DeclKind, ExprId, ExprKind, MemberKind};
use dartforge_types::resolved::Resolved;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// A constant that has a name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Named {
    Global(VariableId),
    /// A local one of the function that is lowered, by its initializer.
    Local(ExprId),
}

/// What a builder that reads by value shares with the others of the same key.
#[derive(Default)]
pub struct Reading {
    /// The keys of the constants already read; `None` for one without a key, and for one
    /// whose key is being made.
    keys: RefCell<HashMap<Named, Option<String>>>,
    /// An expression whose value is not known here gets a key too
    /// ([`FnBuilder::operation_key`]).
    operations: bool,
    /// Some key has a type in it.
    types: Cell<bool>,
}

pub type ValueKeys = Rc<Reading>;

/// A longer key is replaced by its hash: a constant with many copies of another
/// one in it does not multiply the text.
const LONGEST: usize = 1024;

pub(super) fn shortened(key: String) -> String {
    if key.len() <= LONGEST || key.starts_with("s:") {
        return key;
    }
    let hash = super::closures::hash_name(&key) as u64;
    format!("h:{hash:016x}:{}", key.len())
}

/// `library` is not one of the SDK.
pub(super) fn of_program(ctx: &Context, library: LibraryId) -> bool {
    !ctx.program.library(library).is_sdk && !ctx.from_source.contains(&library)
}

/// A number for what the constants of the program are made of, without the SDK: the types
/// ([`types_hash`]), the constants, the constant constructors, the final fields of
/// instances, the signatures of the functions that a constant can name, and which values
/// the enums have. Two generations with the same number have the same value in each
/// constant.
pub(super) fn constants_hash(ctx: &Context) -> i64 {
    *ctx.constants_hash.get_or_init(|| {
        let mut all = *ctx.types_hash.get_or_init(|| types_hash(ctx));
        let mut add = |text: &str| all = super::closures::hash_name(&format!("{all:x} {text}"));
        for unit in &ctx.program.units {
            if !of_program(ctx, unit.library) {
                continue;
            }
            // The library says what the names mean.
            add(&ctx.library_name(unit.library));
            let text = |span: dartforge_diagnostics::Span| &unit.source[span.start..span.end];
            let signature = |f: ast::FunctionId| {
                let f = unit.ast.function(f);
                let parameters = f.parameters.iter().flat_map(|p| p.iter()).map(|p| p.span);
                let result = f.return_type.map(|t| unit.ast.ty(t).span);
                (f.name.map(|n| n.span).into_iter())
                    .chain(f.type_params.iter().map(|p| p.span))
                    .chain(parameters)
                    .chain(result)
                    .map(text)
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            for d in &unit.unit.declarations {
                let d = unit.ast.decl(*d);
                // The owner of the members says what a name in them means.
                let (name, members): (_, &[ast::MemberId]) = match &d.kind {
                    DeclKind::Variables(list) => {
                        if list.const_ {
                            add(text(d.span));
                        }
                        continue;
                    }
                    DeclKind::Function(f) => {
                        add(&signature(*f));
                        continue;
                    }
                    DeclKind::Typedef(_) => continue,
                    DeclKind::Class(c) => (Some(&c.name), &c.members[..]),
                    DeclKind::Mixin(m) => (Some(&m.name), &m.members[..]),
                    DeclKind::Enum(e) => (Some(&e.name), &e.members[..]),
                    DeclKind::Extension(e) => (e.name.as_ref(), &e.members[..]),
                    DeclKind::ExtensionType(x) => (Some(&x.name), &x.members[..]),
                };
                add(name.map_or("", |n| ctx.symbol_name(n.sym)));
                for m in members {
                    let m = unit.ast.member(*m);
                    match &m.kind {
                        MemberKind::Field(list)
                            if list.const_ || (list.final_ && !list.static_) =>
                        {
                            add(text(m.span));
                        }
                        // Of a primary one the span is only its part in the body.
                        MemberKind::Constructor(c) => {
                            add(c.name.map_or("", |n| ctx.symbol_name(n.sym)));
                            for p in &c.parameters {
                                add(text(p.span));
                            }
                            if c.const_ {
                                add(text(m.span));
                            }
                        }
                        MemberKind::Method(f) if unit.ast.function(*f).static_ => {
                            add(&signature(*f));
                        }
                        MemberKind::Field(_) | MemberKind::Method(_) => {}
                    }
                }
            }
        }
        for (i, v) in ctx.program.variables.iter().enumerate() {
            if matches!(v.node, VariableRef::EnumConstant { .. }) && of_program(ctx, v.library) {
                add(&super::global_symbol(ctx, VariableId(i as u32)));
            }
        }
        all
    })
}

/// A number for what the names of types mean in the program, without the SDK: the imports and
/// the exports, the typedefs, and the types in the header of each declaration (`extends`,
/// `implements`, `with`, `on`, bounds, representation of an extension type).
fn types_hash(ctx: &Context) -> i64 {
    let mut all = 0;
    let mut add = |text: &str| all = super::closures::hash_name(&format!("{all:x} {text}"));
    for unit in &ctx.program.units {
        if !of_program(ctx, unit.library) {
            continue;
        }
        let text = |span: dartforge_diagnostics::Span| &unit.source[span.start..span.end];
        add(&ctx.library_name(unit.library));
        for d in &unit.unit.directives {
            add(text(d.span));
        }
        for d in &unit.unit.declarations {
            let d = unit.ast.decl(*d);
            let (name, params, types) = match &d.kind {
                DeclKind::Class(c) => {
                    let above = c
                        .extends
                        .iter()
                        .chain(c.with.iter())
                        .chain(c.implements.iter());
                    (&c.name, &c.type_params, above.copied().collect::<Vec<_>>())
                }
                DeclKind::Mixin(m) => {
                    let above = m.on.iter().chain(m.implements.iter());
                    (&m.name, &m.type_params, above.copied().collect())
                }
                DeclKind::Enum(e) => {
                    let above = e.with.iter().chain(e.implements.iter());
                    (&e.name, &e.type_params, above.copied().collect())
                }
                DeclKind::ExtensionType(x) => {
                    let above = std::iter::once(&x.representation_type).chain(x.implements.iter());
                    (&x.name, &x.type_params, above.copied().collect())
                }
                DeclKind::Typedef(_) => {
                    add(text(d.span));
                    continue;
                }
                DeclKind::Extension(_) | DeclKind::Function(_) | DeclKind::Variables(_) => continue,
            };
            add(ctx.symbol_name(name.sym));
            for p in params {
                add(text(p.span));
            }
            for t in types {
                add(text(unit.ast.ty(t).span));
            }
        }
    }
    all
}

impl FnBuilder<'_, '_> {
    /// The key by value of the constant expression `e`.
    pub(crate) fn value_key(&self, ast: &ast::Ast, e: ExprId) -> Option<String> {
        self.reader_by_value(self.unit_id, self.local_consts.clone())
            .constant_key(ast, e, true)
    }

    /// [`Self::value_key`], also of an expression whose value is not known here. After a
    /// reload the constant has another key if it reads another value: a body of the previous
    /// generation still reads its own constant by the key.
    pub(super) fn key_with_operations(&self, ast: &ast::Ast, e: ExprId) -> Option<String> {
        let reading = Rc::new(Reading {
            operations: true,
            ..Reading::default()
        });
        let mut reader = self.constant_reader(self.unit_id, self.local_consts.clone());
        reader.keys_by_value = Some(reading.clone());
        let key = reader.constant_key(ast, e, true)?;
        Some(if reading.types.get() {
            let types = self.ctx.types_hash.get_or_init(|| types_hash(self.ctx));
            format!("{key} {types:x}")
        } else {
            key
        })
    }

    /// The key being made has a type, written in the text of the program.
    pub(super) fn reads_a_type(&self) {
        if let Some(reading) = &self.keys_by_value {
            reading.types.set(true);
        }
    }

    pub(super) fn reads_operations(&self) -> bool {
        self.keys_by_value.as_ref().is_some_and(|k| k.operations)
    }

    /// Whether the key of `e` is the [`Self::operation_key`].
    pub(super) fn is_operation(&self, ast: &ast::Ast, e: ExprId) -> bool {
        self.reads_operations()
            && match &ast.expr(e).kind {
                ExprKind::String(s) => s.constant_value().is_none(),
                ExprKind::Unary { op, .. } => *op != ast::UnaryOp::Neg,
                ExprKind::Call { target, .. } => self.is_identical(ast, *target),
                ExprKind::List { .. }
                | ExprKind::SetOrMap { .. }
                | ExprKind::Conditional { .. }
                | ExprKind::Is { .. }
                | ExprKind::TypeArguments { .. } => true,
                ExprKind::Property { .. } => {
                    self.measured_text(ast, e).is_some()
                        || self.names_a_type(e)
                        || self.names_constructor(ast, e)
                }
                ExprKind::Identifier(n) => {
                    self.local_consts.get(n.sym).is_none() && self.names_a_type(e)
                }
                _ => false,
            }
    }

    /// The key of a constant expression by its form: two with the same key have the same
    /// value. What it reads enters by value; a type is the text that names it in its file,
    /// and [`types_hash`] says what the text means.
    pub(super) fn operation_key(&self, ast: &ast::Ast, e: ExprId) -> Option<String> {
        let key = |x: ExprId| self.constant_key(ast, x, true);
        let keys = |all: &[ExprId]| {
            Some(
                all.iter()
                    .map(|x| key(*x))
                    .collect::<Option<Vec<_>>>()?
                    .join(" "),
            )
        };
        match &ast.expr(e).kind {
            ExprKind::String(s) => {
                let mut parts = Vec::new();
                for part in s.parts.iter() {
                    parts.push(match part {
                        ast::StringPart::Text(t) => format!("{:?}", t.as_bytes()),
                        ast::StringPart::Interpolation(x) => key(*x)?,
                    });
                }
                Some(format!("text({})", parts.join(" ")))
            }
            ExprKind::Unary { op, operand } => Some(format!("({op:?} {})", key(*operand)?)),
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => Some(format!("if({})", keys(&[*condition, *then, *else_])?)),
            ExprKind::Call { arguments, .. } => {
                let args: Vec<ExprId> = arguments.args.iter().map(|a| a.value).collect();
                Some(format!("identical({})", keys(&args)?))
            }
            ExprKind::Property { .. } if self.measured_text(ast, e).is_some() => {
                Some(format!("length({})", key(self.measured_text(ast, e)?)?))
            }
            ExprKind::Is { value, .. } => {
                let start = ast.expr(*value).span.end;
                let test = self.text_in_file(start, ast.expr(e).span.end);
                Some(format!("is({} {test})", key(*value)?))
            }
            ExprKind::Identifier(_) | ExprKind::Property { .. } => {
                let span = ast.expr(e).span;
                let name = self.text_in_file(span.start, span.end);
                Some(format!("name({name} {})", self.type_in_text(e)))
            }
            ExprKind::TypeArguments { target, .. } => {
                let start = ast.expr(*target).span.end;
                let types = self.text_in_file(start, ast.expr(e).span.end);
                Some(format!(
                    "({} {types} {})",
                    key(*target)?,
                    self.type_in_text(e)
                ))
            }
            ExprKind::List { elements, .. } => {
                let parts = self.elements_by_form(ast, elements)?;
                Some(format!("list{}({parts})", self.type_in_key(e)?))
            }
            ExprKind::SetOrMap { elements, .. } => {
                let kind = if self.literal_is_set(e, elements) {
                    "set"
                } else {
                    "map"
                };
                let parts = self.elements_by_form(ast, elements)?;
                Some(format!("{kind}{}({parts})", self.type_in_key(e)?))
            }
            _ => None,
        }
    }

    fn elements_by_form(&self, ast: &ast::Ast, all: &[CollectionElement]) -> Option<String> {
        let parts: Option<Vec<String>> =
            all.iter().map(|el| self.element_by_form(ast, el)).collect();
        Some(parts?.join(","))
    }

    fn element_by_form(&self, ast: &ast::Ast, el: &CollectionElement) -> Option<String> {
        let key = |x: ExprId| self.constant_key(ast, x, true);
        Some(match el {
            CollectionElement::Expression(x) => key(*x)?,
            CollectionElement::NullAwareExpression(x) => format!("?{}", key(*x)?),
            CollectionElement::MapEntry {
                key: k,
                value,
                null_aware_key,
                null_aware_value,
            } => format!(
                "{null_aware_key} {}=>{null_aware_value} {}",
                key(*k)?,
                key(*value)?
            ),
            CollectionElement::Spread { value, null_aware } => {
                format!("...{null_aware} {}", key(*value)?)
            }
            CollectionElement::If {
                condition,
                case_pattern: None,
                guard: None,
                then,
                else_,
            } => {
                let other = match else_ {
                    Some(el) => self.element_by_form(ast, el)?,
                    None => String::new(),
                };
                format!(
                    "if({} {};{other})",
                    key(*condition)?,
                    self.element_by_form(ast, then)?
                )
            }
            _ => return None,
        })
    }

    /// The text from `start` to `end`, with the file, whose imports say what its names are.
    fn text_in_file(&self, start: usize, end: usize) -> String {
        self.reads_a_type();
        let library = self.ctx.program.unit(self.unit_id).library;
        let units = &self.ctx.program.library(library).units;
        let part = units.iter().position(|u| *u == self.unit_id);
        let name = self.ctx.library_name(library);
        format!("{name:?} {part:?} {:?}", &self.source()[start..end])
    }

    /// The type of the tear-off `e`: an edit of the signature leaves the name as it is.
    pub(super) fn type_in_text(&self, e: ExprId) -> String {
        self.reads_a_type();
        let (table, program) = (self.ctx.table, self.ctx.program);
        self.ctx
            .get_type(self.unit_id, e)
            .map_or_else(String::new, |t| {
                table.format_without_alias(t, self.ctx.interner, program)
            })
    }

    /// The string `s` of the constant expression `s.length`.
    fn measured_text(&self, ast: &ast::Ast, e: ExprId) -> Option<ExprId> {
        match &ast.expr(e).kind {
            ExprKind::Property { target, name, .. }
                if self.ctx.symbol_name(name.sym) == "length"
                    && self.ctx.get_type(self.unit_id, *target) == Some(self.ctx.core.string) =>
            {
                Some(*target)
            }
            _ => None,
        }
    }

    /// The name `e` is that of a type or of a constructor: `structural_key` has no key for it.
    fn names_a_type(&self, e: ExprId) -> bool {
        matches!(
            self.ctx.get_resolved(self.unit_id, e),
            Some(
                Resolved::Element(Element::Class(_) | Element::Typedef(_))
                    | Resolved::Constructor(_)
                    | Resolved::ForwardedConstructor { .. }
            )
        )
    }

    /// `target` is the function `identical` of `dart:core`.
    fn is_identical(&self, ast: &ast::Ast, target: ExprId) -> bool {
        let name = match &ast.expr(target).kind {
            ExprKind::Identifier(n) => n,
            ExprKind::Property { name, .. } => name,
            _ => return false,
        };
        let core = |f: &dartforge_elements::model::FunctionElementId| {
            let f = &self.ctx.program.functions[f.0 as usize];
            f.class.is_none() && self.ctx.library_name(f.library) == "dart:core"
        };
        self.ctx.symbol_name(name.sym) == "identical"
            && matches!(
                self.ctx.get_resolved(self.unit_id, target),
                Some(Resolved::Element(Element::Function(f))) if core(f)
            )
    }

    /// The key by value of the local constant `c`, whose initializer sees the
    /// constants declared before it. This builder reads by value.
    pub(super) fn local_value_key(&self, c: &LocalConst) -> Option<String> {
        let named = Named::Local(c.initializer());
        self.noted_key(named, || {
            let ast = &self.ctx.program.unit(self.unit_id).ast;
            self.reader_by_value(self.unit_id, c.outer.clone())
                .constant_key(ast, c.initializer(), true)
        })
    }

    /// The noted key of `named`, or the one that `read` gives.
    fn noted_key(&self, named: Named, read: impl FnOnce() -> Option<String>) -> Option<String> {
        let keys = &self.keys_by_value.as_ref()?.keys;
        if let Some(key) = keys.borrow().get(&named) {
            return key.clone();
        }
        keys.borrow_mut().insert(named, None);
        let key = read();
        keys.borrow_mut().insert(named, key.clone());
        key
    }

    /// The key by value of the initializer of the global constant `vid`, read
    /// in the unit that declares it. This builder reads by value.
    pub(super) fn initializer_key(&self, vid: VariableId) -> Option<String> {
        self.noted_key(Named::Global(vid), || {
            let unit = match self.ctx.program.variables[vid.0 as usize].node {
                VariableRef::Field { unit, .. } | VariableRef::TopLevel { unit, .. } => unit,
                _ => return None,
            };
            let init = self.variable_initializer_in(vid)?;
            // The initializer of a global constant sees no local.
            self.reader_by_value(unit, LocalConsts::default())
                .constant_key(&self.ctx.program.unit(unit).ast, init, true)
        })
    }

    /// A builder that only reads constants, by value, in the unit `unit` and with
    /// the local constants `consts`.
    fn reader_by_value(&self, unit: UnitId, consts: LocalConsts) -> Self {
        let mut b = self.constant_reader(unit, consts);
        b.keys_by_value = Some(self.keys_by_value.clone().unwrap_or_default());
        b
    }
}
