//! What the official front end evaluates outside a constant context: it puts a constant in
//! the place of the name of a constant, of a type or of a tear-off without type variables, of
//! a symbol, of what has `const`, and of a text or a record made only of those
//! (`ConstantsTransformer`, `front_end/lib/src/kernel/constant_evaluator.dart`). So
//! `(int, E.a)` is one object without `const` too. A literal number, `bool`, `null` or text in
//! one piece stays as it is, and `(1, 2)` makes another record each time.

use crate::ops::{is_top_norm, mentions_free};
use crate::resolved::{BodyTypes, MemberRef, Resolved, UnitBodyTypes};
use crate::table::{CoreTypes, Type, TypeId, TypeTable};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, Program, UnitId, VariableId,
    VariableRef,
};
use dartforge_frontend::ast::{self, CreationKeyword, ExprId, ExprKind, StringPart};
use dartforge_intern::{Interner, SymbolId};

/// What a back end knows about the place where an expression is.
pub trait Place {
    /// What the name `e` resolves to.
    fn resolved(&self, e: ExprId) -> Option<&Resolved>;
    /// `name` is here that of a `const` local variable.
    fn names_constant_local(&self, name: SymbolId) -> bool;
    /// The written types have no type variable.
    fn closed_types(&self, types: &[ast::TypeId]) -> bool;
    /// The value of the constant variable that `e` names goes in the place of `e`. If not, the
    /// name stays, and only an instantiation of it is a constant.
    fn inlines(&self, e: ExprId) -> bool;
}

/// The expressions of one unit.
pub struct Evaluated<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a TypeTable,
    pub core: &'a CoreTypes,
    pub bodies: &'a BodyTypes,
    pub unit: UnitId,
    pub place: &'a dyn Place,
}

impl Evaluated<'_> {
    /// The front end puts a constant in the place of `e`.
    pub fn is_evaluated(&self, e: ExprId) -> bool {
        self.evaluates(e, false)
    }

    /// [`Self::is_evaluated`]; `instantiated`: `e` is a function that gets type arguments.
    fn evaluates(&self, e: ExprId, instantiated: bool) -> bool {
        let ast = &self.program.unit(self.unit).ast;
        let Some(types) = self.bodies.units.get(self.unit.0 as usize) else {
            return false;
        };
        if types.implicit_calls.contains(&e)
            || (self.bodies).through_deferred_prefix(self.program, self.unit, e)
        {
            return false;
        }
        let open = |t: &TypeId| mentions_free(self.table, *t, &Default::default(), 0);
        let arguments = types.tearoff_instantiation(e);
        if arguments.is_some_and(|types| types.iter().any(open)) {
            return false;
        }
        let instantiated = instantiated || arguments.is_some();
        match &ast.expr(e).kind {
            ExprKind::Parenthesized(x) => self.evaluates(*x, instantiated),
            ExprKind::Symbol(_) => true,
            ExprKind::List { const_, .. } | ExprKind::SetOrMap { const_, .. } => *const_,
            ExprKind::InstanceCreation { keyword, .. } => *keyword == Some(CreationKeyword::Const),
            // `const .id(…)`.
            ExprKind::Call { target, .. } => matches!(
                ast.expr(*target).kind,
                ExprKind::DotShorthand { const_: true, .. }
            ),
            ExprKind::Record {
                const_,
                positional,
                named,
            } => *const_ || self.has_evaluated_fields(ast, types, e, positional, named),
            ExprKind::String(s) if s.parts.len() != 1 || s.constant_value().is_none() => {
                s.parts.iter().all(|part| {
                    let StringPart::Interpolation(x) = part else {
                        return true;
                    };
                    self.is_literal(ast, *x) || (self.is_evaluated(*x) && self.has_text(types, *x))
                })
            }
            ExprKind::Identifier(name) if self.place.names_constant_local(name.sym) => {
                instantiated || self.place.inlines(e)
            }
            ExprKind::Identifier(_) | ExprKind::Property { .. } | ExprKind::DotShorthand { .. } => {
                match self.named_constant(ast, e) {
                    Some(Named::Variable) => instantiated || self.place.inlines(e),
                    Some(Named::Declaration) => true,
                    None => false,
                }
            }
            ExprKind::TypeArguments { target, type_args } => {
                self.place.closed_types(type_args) && self.evaluates(*target, true)
            }
            _ => false,
        }
    }

    /// A number, a text in one piece, a `bool` or `null` (`BasicLiteral`).
    fn is_literal(&self, ast: &ast::Ast, e: ExprId) -> bool {
        match &ast.expr(e).kind {
            ExprKind::Parenthesized(x) => self.is_literal(ast, *x),
            ExprKind::Int(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Null => true,
            ExprKind::String(s) => s.constant_value().is_some(),
            _ => false,
        }
    }

    /// The fields of a record written without `const` are all evaluated. Fields that are not
    /// in the order of the object, the positional ones and then the others by name, go through
    /// variables first, and a `dynamic` value through a cast to the type that the context gives.
    fn has_evaluated_fields(
        &self,
        ast: &ast::Ast,
        types: &UnitBodyTypes,
        record: ExprId,
        positional: &[ExprId],
        named: &[(ast::Name, ExprId)],
    ) -> bool {
        let fields_of = match types.get_type(record).map(|t| self.table.get(t)) {
            Some(Type::Record {
                positional, named, ..
            }) => Some((positional, named)),
            _ => None,
        };
        let is_cast = |x: ExprId, field: Option<TypeId>| {
            types.get_type(x) == Some(self.core.dynamic_)
                && field.is_some_and(|t| !is_top_norm(self.table, self.core, t))
        };
        let start = |x: ExprId| ast.expr(x).span.start;
        let in_order = (positional.iter())
            .chain(named.iter().map(|(_, x)| x))
            .is_sorted_by_key(|x| start(*x))
            && named.is_sorted_by_key(|(name, _)| self.interner.resolve(name.sym));
        in_order
            && positional.iter().enumerate().all(|(i, &x)| {
                let field = fields_of.and_then(|(of, _)| of.get(i).copied());
                self.is_evaluated(x) && !is_cast(x, field)
            })
            && named.iter().all(|&(name, x)| {
                let field = fields_of.and_then(|(_, of)| {
                    let (_, t) = of.iter().find(|(n, _)| *n == name.sym)?;
                    Some(*t)
                });
                self.is_evaluated(x) && !is_cast(x, field)
            })
    }

    /// The static type of the constant `x` is that of a number, a text, a `bool` or `null`, and
    /// not `num`: a text with it is a constant too.
    fn has_text(&self, types: &UnitBodyTypes, x: ExprId) -> bool {
        let core = self.core;
        match types.get_type(x).map(|t| self.table.get(t)) {
            Some(Type::Null) => true,
            Some(Type::Interface { class, .. }) => [
                core.int_class,
                core.double_class,
                core.string_class,
                core.bool_class,
            ]
            .contains(&Some(*class)),
            _ => false,
        }
    }

    /// What `e` names, if it is a constant: a `const` variable, a value or the `values` of an
    /// `enum`, or a static function, a type or a constructor.
    fn named_constant(&self, ast: &ast::Ast, e: ExprId) -> Option<Named> {
        // The type arguments in `C<T>.new`.
        if let ExprKind::Property { target, .. } = &ast.expr(e).kind
            && let ExprKind::TypeArguments { type_args, .. } = &ast.expr(*target).kind
            && !self.place.closed_types(type_args)
        {
            return None;
        }
        let (name, shorthand) = match &ast.expr(e).kind {
            ExprKind::Identifier(name) | ExprKind::Property { name, .. } => (name.sym, false),
            ExprKind::DotShorthand { name, .. } => (name.sym, true),
            _ => return None,
        };
        let is_values = |class: ClassId| {
            self.program.class(class).kind == ClassKind::Enum
                && self.interner.resolve(name) == "values"
        };
        let Some(resolved) = self.place.resolved(e) else {
            return (self.names_primary_constructor(ast, e)).then_some(Named::Declaration);
        };
        match resolved {
            Resolved::Element(Element::Variable(v)) => self.constant_variable(*v),
            Resolved::Element(Element::Function(f)) => self.torn_off(*f, true),
            // The inference gives to `.id` the declaration of its context.
            Resolved::Element(Element::Class(class)) if shorthand => {
                let of = self.program.class(*class);
                let mut constants = of.enum_constants.iter();
                if is_values(*class) || constants.any(|&v| self.program.variable(v).name == name) {
                    return Some(Named::Variable);
                }
                self.torn_off(*of.static_members.get(&name)?, false)
            }
            Resolved::Member { class, .. } if is_values(*class) => Some(Named::Variable),
            Resolved::Member { member, .. } => match member {
                MemberRef::Variable(v) => self.constant_variable(*v),
                MemberRef::Function(f) => self.torn_off(*f, false),
            },
            Resolved::ExtensionMember { member, .. } => self.torn_off(*member, false),
            Resolved::Element(Element::Class(_) | Element::Typedef(_))
            | Resolved::Constructor(_)
            | Resolved::ForwardedConstructor { .. } => Some(Named::Declaration),
            _ => None,
        }
    }

    /// `e` is `E.new` or `E.name`, the primary constructor of an extension type, which is no
    /// element: the inference gives it a type and no declaration.
    fn names_primary_constructor(&self, ast: &ast::Ast, e: ExprId) -> bool {
        let ExprKind::Property { target, name, .. } = &ast.expr(e).kind else {
            return false;
        };
        let target = match &ast.expr(*target).kind {
            ExprKind::TypeArguments { target, .. } => *target,
            _ => *target,
        };
        // A field of a record has no declaration either.
        let of_type = matches!(
            self.place.resolved(target),
            Some(Resolved::Element(Element::Class(_) | Element::Typedef(_)))
        );
        let types = &self.bodies.units[self.unit.0 as usize];
        let declared = match types.get_type(e).map(|t| self.table.get(t)) {
            Some(Type::Function { ret, .. }) if of_type => match self.table.get(*ret) {
                Type::ExtensionType { decl, .. } => self.program.class(*decl).decl,
                _ => None,
            },
            _ => None,
        };
        let Some(d) = declared else {
            return false;
        };
        let ast::DeclKind::ExtensionType(header) = &self.program.unit(d.unit).ast.decl(d.decl).kind
        else {
            return false;
        };
        let written = match self.interner.resolve(name.sym) {
            "new" => self.interner.lookup(""),
            _ => Some(name.sym),
        };
        header.constructor_key(self.interner) == written
    }

    fn constant_variable(&self, v: VariableId) -> Option<Named> {
        let v = self.program.variable(v);
        let constant = v.const_ || matches!(v.node, VariableRef::EnumConstant { .. });
        constant.then_some(Named::Variable)
    }

    /// The variable of the getter `f`, if it is constant, or the tear-off of the function `f` of a
    /// library (`top`) or of a class.
    fn torn_off(&self, f: FunctionElementId, top: bool) -> Option<Named> {
        let f = self.program.function(f);
        match f.variable {
            Some(v) => self.constant_variable(v),
            None => ((top || f.static_) && f.kind == FunctionKind::Function)
                .then_some(Named::Declaration),
        }
    }
}

/// What the name of a constant is that of.
enum Named {
    Variable,
    Declaration,
}
