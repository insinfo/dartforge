//! The mixins (`MixinElement`) of the `with` clause in
//! `ErrorVerifier._checkForAllMixinErrorCodes`
//! (`analyzer/lib/src/generated/error_verifier.dart:1974-2017`), with types:
//!
//! * `_checkForMixinSuperclassConstraints` (`:4393-4425`): each `on`
//!   constraint of the mixin, substituted with its arguments, must be a
//!   supertype of the class's supertype or of a previous mixin —
//!   `mixin_application_not_implemented_interface` at the mixin name;
//! * `_checkForMixinSuperInvokedMembers` (`:4428-4489`): each name invoked
//!   through `super` in the mixin (`MixinSuperInvokedNamesCollector`,
//!   `analyzer/lib/src/dart/ast/mixin_super_invoked_names.dart`) needs a
//!   concrete implementation before the mixin
//!   (`mixin_application_no_concrete_super_invoked_member`/`_setter`) that is
//!   a correct override of the mixin's member
//!   (`mixin_application_concrete_super_invoked_member_type`), at the type of
//!   the whole mixin.
//!
//! The result goes to the gate of `analise::clausulas`
//! (`definir_decisoes_de_mixins`): a mixin decided here no longer leaves it
//! uncertain. A generic mixin written without arguments and with `on`
//! constraints depends on the link's mixin inference (not ported) and is left
//! undecided.
//!
//! Written without compiling or running (2026-10-05).
//!
//! The front end of the compilers has no check of the application: it checks the arguments
//! of `super.m(...)` in the mixin against the implementation of the `on` type. For them an
//! application with the last error is one only where a use of the mixin has that error too
//! ([`FrontEnd::refuses`]).

use crate::inheritance::{
    InheritanceManager, InterfaceMember, Kind, MemberName, OutlineProvider, Param,
};
use crate::ops;
use crate::resolve::OutlineTypes;
use crate::resolved::BodyTypes;
use crate::subtyping::{SubtypeEnv, is_subtype};
use crate::table::{CoreTypes, Type, TypeId, TypeParamId, TypeTable};
use dartforge_diagnostics::Diagnostic;
use dartforge_diagnostics::codes::compile_time_error as c;
use dartforge_elements::model::{
    ClassId, ClassKind, FunctionElementId, LibraryId, Program, UnitId,
};
use dartforge_frontend::ast::{self, AssignOp, BinaryOp, DeclKind, ExprKind, MemberKind, UnaryOp};
use dartforge_frontend::parents::Parent;
use dartforge_intern::Interner;
use std::collections::{HashMap, HashSet};

/// The lexeme of a binary operator.
fn lexeme(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::TruncDiv => "~/",
        BinaryOp::Rem => "%",
        BinaryOp::Shl => "<<",
        BinaryOp::Shr => ">>",
        BinaryOp::UShr => ">>>",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitOr => "|",
        BinaryOp::BitXor => "^",
        BinaryOp::Eq => "==",
        BinaryOp::NotEq => "!=",
        BinaryOp::Lt => "<",
        BinaryOp::Gt => ">",
        BinaryOp::LtEq => "<=",
        BinaryOp::GtEq => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
        BinaryOp::IfNull => "??",
        BinaryOp::NotBinary => "~",
    }
}

/// `(read, write)` of an assignment/increment target: the context of
/// `inGetterContext`/`inSetterContext`.
fn context(
    a: &ast::Ast,
    parents: &dartforge_frontend::parents::Parents,
    e: ast::ExprId,
) -> (bool, bool) {
    match parents.parent(e) {
        Parent::Expr(p) => match &a.expr(p).kind {
            ExprKind::Assign { op, target, .. } if *target == e => match op {
                AssignOp::Assign => (false, true),
                AssignOp::Compound(_) => (true, true),
            },
            ExprKind::Unary {
                op:
                    UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } if *operand == e => (true, true),
            _ => (true, false),
        },
        _ => (true, false),
    }
}

/// `superInvokedNames`: the names invoked through `super` in the bodies of
/// the mixin's methods and accessors, in visiting order (pre-order: by start
/// and, for the same start, the larger node first). Each use has the expression with the
/// arguments: for a write, the assignment.
fn uses_through_super(program: &Program, m: ClassId) -> Vec<(String, ast::ExprId)> {
    let Some(d) = program.class(m).decl else {
        return Vec::new();
    };
    let unit = program.unit(d.unit);
    let a = &unit.ast;
    let DeclKind::Mixin(x) = &a.decl(d.decl).kind else {
        return Vec::new();
    };
    let bodies: Vec<dartforge_diagnostics::Span> = x
        .members
        .iter()
        .filter_map(|&mid| match &a.member(mid).kind {
            MemberKind::Method(f) => Some(a.function(*f).span),
            _ => None,
        })
        .collect();
    if bodies.is_empty() {
        return Vec::new();
    }
    let parents = crate::typed_lints::unit_parents(program, d.unit);
    let is_super = |e: ast::ExprId| matches!(a.expr(e).kind, ExprKind::Super);
    let writer = |e: ast::ExprId| match parents.parent(e) {
        Parent::Expr(p) => p,
        _ => e,
    };
    let mut findings: Vec<(usize, usize, Vec<(String, ast::ExprId)>)> = Vec::new();
    for (i, ex) in a.exprs.iter().enumerate() {
        let id = ast::ExprId(i as u32);
        let sp = ex.span;
        if !bodies
            .iter()
            .any(|c| c.start <= sp.start && sp.end <= c.end)
        {
            continue;
        }
        let names: Vec<(String, ast::ExprId)> = match &ex.kind {
            // `super.m(...)`: a `MethodInvocation`.
            ExprKind::Call { target, .. } => match &a.expr(*target).kind {
                ExprKind::Property {
                    target: t, name, ..
                } if is_super(*t) => {
                    vec![(unit.source[name.span.start..name.span.end].to_string(), id)]
                }
                _ => Vec::new(),
            },
            ExprKind::Property { target, name, .. } if is_super(*target) => {
                // The target of a call is the `methodName`, already counted.
                if let Parent::Expr(p) = parents.parent(id)
                    && matches!(&a.expr(p).kind, ExprKind::Call { target: t, .. } if *t == id)
                {
                    Vec::new()
                } else {
                    let the_name = unit.source[name.span.start..name.span.end].to_string();
                    let (le, writes) = context(a, &parents, id);
                    let mut v = Vec::new();
                    if le {
                        v.push((the_name.clone(), id));
                    }
                    if writes {
                        v.push((format!("{the_name}="), writer(id)));
                    }
                    v
                }
            }
            ExprKind::Index { target, .. } if is_super(*target) => {
                let (le, writes) = context(a, &parents, id);
                let mut v = Vec::new();
                if le {
                    v.push(("[]".to_string(), id));
                }
                if writes {
                    v.push(("[]=".to_string(), writer(id)));
                }
                v
            }
            ExprKind::Binary { op, left, .. } if is_super(*left) => {
                vec![(lexeme(*op).to_string(), id)]
            }
            ExprKind::Unary {
                op: UnaryOp::Neg,
                operand,
            } if is_super(*operand) => vec![("unary-".to_string(), id)],
            ExprKind::Unary {
                op: UnaryOp::BitNot,
                operand,
            } if is_super(*operand) => vec![("~".to_string(), id)],
            _ => Vec::new(),
        };
        if !names.is_empty() {
            findings.push((sp.start, usize::MAX - (sp.end - sp.start), names));
        }
    }
    findings.sort_by_key(|(start, size, _)| (*start, *size));
    findings.into_iter().flat_map(|(_, _, uses)| uses).collect()
}

/// The arguments of a use through `super`: the positional ones and the named ones.
type Given = (
    Vec<ast::ExprId>,
    Vec<(dartforge_intern::SymbolId, ast::ExprId)>,
);

/// The arguments that the use `e` of a member gives it. `None` for a read, which gives none.
fn given(a: &ast::Ast, e: ast::ExprId) -> Option<Given> {
    let written = |target: ast::ExprId, value: ast::ExprId| match &a.expr(target).kind {
        ExprKind::Index { index, .. } => vec![*index, value],
        _ => vec![value],
    };
    let positional = match &a.expr(e).kind {
        ExprKind::Call { arguments, .. } => {
            let (named, positional): (Vec<&ast::Argument>, Vec<&ast::Argument>) =
                arguments.args.iter().partition(|x| x.name.is_some());
            return Some((
                positional.into_iter().map(|x| x.value).collect(),
                named
                    .into_iter()
                    .filter_map(|x| Some((x.name?.sym, x.value)))
                    .collect(),
            ));
        }
        ExprKind::Index { index, .. } => vec![*index],
        ExprKind::Binary { right, .. } => vec![*right],
        ExprKind::Assign {
            op: AssignOp::Assign | AssignOp::Compound(BinaryOp::IfNull),
            target,
            value,
        } => written(*target, *value),
        // The type of the whole is that of the value written.
        ExprKind::Assign { target, .. } => written(*target, e),
        ExprKind::Unary {
            op: UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
            operand,
        } => written(*operand, e),
        ExprKind::Unary { .. } => Vec::new(),
        _ => return None,
    };
    Some((positional, Vec::new()))
}

/// What the front end of the compilers has for `super` in a mixin.
struct FrontEnd<'p, 't> {
    program: &'p Program,
    interner: &'p Interner,
    core: &'p CoreTypes,
    outline: &'p OutlineTypes,
    bodies: &'p BodyTypes,
    table: &'t mut TypeTable,
}

impl FrontEnd<'_, '_> {
    /// Whether a use of `name`, which is the member `n`, among the `uses` through `super` of
    /// the mixin `m` gives the implementation of its `on` type something that it does not
    /// take.
    fn refuses(
        &mut self,
        inheritance: &mut InheritanceManager,
        m: ClassId,
        uses: &[(String, ast::ExprId)],
        name: &str,
        n: &MemberName,
    ) -> bool {
        // `super == null` is valid whatever the parameter.
        if name == "==" {
            return false;
        }
        let Some(t) = self.implementation(inheritance, m, n) else {
            return false;
        };
        let Some(d) = self.program.class(m).decl else {
            return false;
        };
        let a = &self.program.unit(d.unit).ast;
        let wrong = |(_, e): &(String, ast::ExprId)| {
            given(a, *e).is_some_and(|given| !self.takes(t, d.unit, &given))
        };
        uses.iter().filter(|(used, _)| used == name).any(wrong)
    }

    /// The type of the implementation of `n` that `super` reaches in the mixin `m`, a method
    /// or a setter: that of its `on` type, when it has only one (`lookupInstanceMember`).
    /// With more, or with none implemented, `super` has the interface.
    fn implementation(
        &mut self,
        inheritance: &mut InheritanceManager,
        m: ClassId,
        n: &MemberName,
    ) -> Option<TypeId> {
        let outline = self.outline;
        let mut seen = vec![m];
        let &[mut on] = outline.classes[m.0 as usize].on.as_ref() else {
            return None;
        };
        loop {
            let Type::Interface { class, args, .. } = self.table.get(on).clone() else {
                return None;
            };
            if seen.contains(&class) {
                return None;
            }
            seen.push(class);
            let data = &outline.classes[class.0 as usize];
            let map: HashMap<TypeParamId, TypeId> = data
                .type_params
                .iter()
                .copied()
                .zip(args.iter().copied())
                .collect();
            let interface = {
                let mut p = OutlineProvider {
                    program: self.program,
                    interner: self.interner,
                    core: self.core,
                    outline,
                    table: &mut *self.table,
                };
                inheritance.interface(&mut p, class)
            };
            if let Some(member) = interface.implemented.get(n) {
                if member.kind == Kind::Getter {
                    return None;
                }
                let t = match interface.map.get(n) {
                    Some(seen) => self.widened(member.ty, seen.ty, &member.the_covariant),
                    None => member.ty,
                };
                return Some(ops::substitute(t, &map, self.table));
            }
            // What a mixin does not declare is that of its own `on` type.
            if self.program.class(class).kind != ClassKind::Mixin {
                return None;
            }
            let &[above] = data.on.as_ref() else {
                return None;
            };
            on = ops::substitute(above, &map, self.table);
        }
    }

    /// The type `t` of an implementation with the `covariant` parameters of the interface,
    /// whose member is of type `seen`: the front end makes that member over the
    /// implementation, unless the interface has more parameters.
    fn widened(&mut self, t: TypeId, seen: TypeId, covariant: &[Param]) -> TypeId {
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable,
        } = self.table.get(t).clone()
        else {
            return t;
        };
        let Type::Function {
            positional: first,
            optional: then,
            named: others,
            ..
        } = self.table.get(seen).clone()
        else {
            return t;
        };
        let has = positional.len() + optional.len();
        if covariant.is_empty() || first.len() + then.len() > has || others.len() > named.len() {
            return t;
        }
        let (mut positional, mut optional, mut named) = (positional, optional, named);
        for p in covariant {
            match *p {
                Param::Index(i) => {
                    let Some(&wide) = first.iter().chain(then.iter()).nth(i) else {
                        continue;
                    };
                    let own = positional.iter_mut().chain(optional.iter_mut()).nth(i);
                    if let Some(x) = own {
                        *x = wide;
                    }
                }
                Param::MemberName(name) => {
                    let wide = others.iter().find(|x| x.0 == name);
                    let own = named.iter_mut().find(|x| x.0 == name);
                    if let Some((x, wide)) = own.zip(wide) {
                        x.1 = wide.1;
                    }
                }
            }
        }
        self.table.intern(Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable,
        })
    }

    /// Whether a member of type `t` takes the arguments `given`, expressions of `unit`.
    fn takes(&mut self, t: TypeId, unit: UnitId, given: &Given) -> bool {
        let Type::Function {
            type_params,
            positional,
            optional,
            named,
            ..
        } = self.table.get(t).clone()
        else {
            return true;
        };
        let (values, names) = given;
        let missing = (named.iter())
            .any(|(n, _, required)| *required && !names.iter().any(|(given, _)| given == n));
        if values.len() < positional.len()
            || values.len() > positional.len() + optional.len()
            || missing
        {
            return false;
        }
        let taken = positional.iter().chain(optional.iter()).copied();
        let mut pairs: Vec<(ast::ExprId, TypeId)> = values.iter().copied().zip(taken).collect();
        for (n, value) in names {
            let Some((_, ty, _)) = named.iter().find(|(other, _, _)| other == n) else {
                return false;
            };
            pairs.push((*value, *ty));
        }
        pairs.into_iter().all(|(value, ty)| {
            // The type arguments of the call are those of the interface's method.
            ops::mentions_parameters(ty, &type_params, self.table) || self.fits(unit, value, ty)
        })
    }

    /// Whether the expression `value` of `unit` can be given to a parameter of type `ty`.
    fn fits(&mut self, unit: UnitId, value: ast::ExprId, ty: TypeId) -> bool {
        let types = self.bodies.units.get(unit.0 as usize);
        let Some(t) = types.and_then(|u| u.get_type(value)) else {
            return true;
        };
        // The compilers check a `dynamic` value when it is passed.
        if matches!(self.table.get(t), Type::Dynamic) {
            return true;
        }
        if crate::super_parameters::is_double_context(ty, self.table, self.core)
            && crate::super_parameters::is_integer_literal(self.program.unit(unit), value)
        {
            return true;
        }
        let mut env = SubtypeEnv::new(self.table, &self.outline.hierarchy, self.core);
        is_subtype(t, ty, &mut env)
    }
}

/// The element model key for an analyzer name (the setter `x=` is `x_=`;
/// operators stay as they are).
fn model_key(interner: &Interner, the_name: &str) -> Option<dartforge_intern::SymbolId> {
    if let Some(base) = the_name.strip_suffix('=')
        && !base.is_empty()
        && base
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$')
    {
        return interner.lookup(&format!("{base}_="));
    }
    interner.lookup(the_name)
}

/// `_computeThisTypeForSubtype`: the covariant parameters count as `Object?`.
fn type_for_subtype(
    table: &mut TypeTable,
    core: &CoreTypes,
    t: TypeId,
    the_covariant: &[Param],
) -> TypeId {
    if the_covariant.is_empty() {
        return t;
    }
    let Type::Function {
        type_params,
        ret,
        positional,
        optional,
        named,
        nullable,
    } = table.get(t).clone()
    else {
        return t;
    };
    let mut pos = positional.to_vec();
    let mut the_opt = optional.to_vec();
    let mut the_named = named.to_vec();
    for p in the_covariant {
        match *p {
            Param::Index(i) => {
                if i < pos.len() {
                    pos[i] = core.object_nullable;
                } else if i - pos.len() < the_opt.len() {
                    let k = i - pos.len();
                    the_opt[k] = core.object_nullable;
                }
            }
            Param::MemberName(n) => {
                if let Some(x) = the_named.iter_mut().find(|(m, _, _)| *m == n) {
                    x.1 = core.object_nullable;
                }
            }
        }
    }
    table.intern(Type::Function {
        type_params,
        ret,
        positional: pos.into_boxed_slice(),
        optional: the_opt.into_boxed_slice(),
        named: the_named.into_boxed_slice(),
        nullable,
    })
}

/// Whether `member`, which `super` reaches, is a correct override of one of type `seen`.
fn correct_override(
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    member: &InterfaceMember,
    seen: TypeId,
) -> bool {
    let own = type_for_subtype(table, core, member.ty, &member.the_covariant);
    let mut env = SubtypeEnv::new(table, &outline.hierarchy, core);
    is_subtype(own, seen, &mut env)
}

/// The methods and setters of the program that `super` reaches in an application of a mixin
/// without being a correct override of what the `on` types of the mixin have. Where the
/// front end takes such an application, a call may have an argument that the member does not
/// take, by its type or by their number, and the member has to check them.
pub fn reached_with_more(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
) -> HashSet<FunctionElementId> {
    let mut found = HashSet::new();
    let mut inheritance = InheritanceManager::default();
    let mut uses_by_mixin: HashMap<ClassId, Vec<(String, ast::ExprId)>> = HashMap::new();
    for (i, class) in program.classes.iter().enumerate() {
        if class.decl.is_none() || program.library(class.library).is_sdk {
            continue;
        }
        let applied: Vec<(ClassId, Box<[TypeId]>)> = (outline.classes[i].mixins.iter())
            .filter_map(|&t| match table.get(t) {
                Type::Interface { class, args, .. } => Some((*class, args.clone())),
                _ => None,
            })
            .collect();
        for (k, (m, args)) in applied.into_iter().enumerate() {
            let data = &outline.classes[m.0 as usize];
            if program.class(m).kind != ClassKind::Mixin || data.on.is_empty() {
                continue;
            }
            let uses: &[(String, ast::ExprId)] = uses_by_mixin
                .entry(m)
                .or_insert_with(|| uses_through_super(program, m));
            if uses.is_empty() {
                continue;
            }
            let mut interface = |c: ClassId| {
                let mut p = OutlineProvider {
                    program,
                    interner,
                    core,
                    outline,
                    table: &mut *table,
                };
                inheritance.interface(&mut p, c)
            };
            let (of_class, of_mixin) = (interface(ClassId(i as u32)), interface(m));
            let params = data.type_params.iter().copied();
            let map: HashMap<TypeParamId, TypeId> = params.zip(args.iter().copied()).collect();
            for (name, _) in uses {
                let Some(key) = model_key(interner, name) else {
                    continue;
                };
                let n = MemberName::new(interner, program.class(m).library, key);
                let member = of_class.super_implemented.get(k).and_then(|x| x.get(&n));
                let seen = of_mixin.super_implemented.last().and_then(|x| x.get(&n));
                let Some((member, seen)) = member.zip(seen) else {
                    continue;
                };
                if member.kind == Kind::Getter || member.function == seen.function {
                    continue;
                }
                let seen = ops::substitute(seen.ty, &map, table);
                if !correct_override(table, core, outline, member, seen) {
                    found.insert(member.function);
                }
            }
        }
    }
    found
}

/// The decisions for the `with` mixins of the declarations of `libs`:
/// `(classe, posição no with)` → `None` (nothing reported) or the report. With `bodies`, the
/// inferred bodies of a program that is being compiled, as the compilers decide.
pub fn decisions(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    libs: &[LibraryId],
    bodies: Option<&BodyTypes>,
) -> HashMap<(ClassId, usize), Option<Diagnostic>> {
    let mut output = HashMap::new();
    let mut inheritance = InheritanceManager::default();
    let mut uses_by_mixin: HashMap<ClassId, Vec<(String, ast::ExprId)>> = HashMap::new();
    let enum_ = program
        .classes
        .iter()
        .position(|ce| {
            ce.decl.is_some()
                && program.library(ce.library).uri == "dart:core"
                && interner.resolve(ce.name) == "Enum"
        })
        .map(|i| ClassId(i as u32));
    for (ci, ce) in program.classes.iter().enumerate() {
        if !libs.contains(&ce.library) {
            continue;
        }
        let id = ClassId(ci as u32);
        let Some(d) = ce.decl else { continue };
        let a = &program.unit(d.unit).ast;
        let with: &[ast::TypeId] = match &a.decl(d.decl).kind {
            DeclKind::Class(x) => &x.with,
            DeclKind::Enum(x) => &x.with,
            _ => continue,
        };
        if with.is_empty() {
            continue;
        }
        let data = outline.classes[ci].clone();
        if data.mixins.len() != with.len() {
            continue;
        }
        // `_enclosingClass.supertype`, without `?`.
        let the_supertype = match ce.kind {
            ClassKind::Enum => match enum_ {
                Some(e) => table.intern(Type::Interface {
                    class: e,
                    args: Box::new([]),
                    nullable: false,
                }),
                None => continue,
            },
            _ => match data.supertype {
                Some(t) if matches!(table.get(t), Type::Interface { .. }) => {
                    let Type::Interface { class, args, .. } = table.get(t).clone() else {
                        continue;
                    };
                    table.intern(Type::Interface {
                        class,
                        args,
                        nullable: false,
                    })
                }
                _ => core.object,
            },
        };
        // `mixinTypeIndex`: only the mixins that are interface types.
        let mut type_index: isize = -1;
        for (i, (&written, &mt)) in with.iter().zip(data.mixins.iter()).enumerate() {
            let Type::Interface { class: m, args, .. } = table.get(mt).clone() else {
                continue;
            };
            type_index += 1;
            let me = program.class(m);
            if me.kind != ClassKind::Mixin {
                continue;
            }
            // A mixin written without arguments already comes inferred from the outline
            // (`resolve::infer_mixin`), or raw when the inference fails.
            let params: Vec<TypeParamId> = outline.classes[m.0 as usize].type_params.to_vec();
            let map: HashMap<TypeParamId, TypeId> =
                params.iter().copied().zip(args.iter().copied()).collect();
            // `_checkForMixinSuperclassConstraints`.
            let mut decision: Option<Diagnostic> = None;
            let constraints = outline.classes[m.0 as usize].on.clone();
            for &r in constraints.iter() {
                let constraint = if map.is_empty() {
                    r
                } else {
                    ops::substitute(r, &map, table)
                };
                let mut satisfied = {
                    let mut env = SubtypeEnv::new(table, &outline.hierarchy, core);
                    is_subtype(the_supertype, constraint, &mut env)
                };
                for &previous in data.mixins[..i].iter() {
                    if satisfied {
                        break;
                    }
                    let mut env = SubtypeEnv::new(table, &outline.hierarchy, core);
                    satisfied = is_subtype(previous, constraint, &mut env);
                }
                if !satisfied {
                    let the_name = match &a.ty(written).kind {
                        ast::TypeKind::Named { name, .. } => name.last().map(|n| n.span),
                        _ => None,
                    };
                    let Some(sp) = the_name else { break };
                    let (a0, a1, a2) = (
                        table.format(mt, interner, program),
                        table.format(the_supertype, interner, program),
                        table.format(constraint, interner, program),
                    );
                    decision = Some(Diagnostic::with_code(
                        c::MIXIN_APPLICATION_NOT_IMPLEMENTED_INTERFACE,
                        sp,
                        [a0.as_str(), a1.as_str(), a2.as_str()],
                    ));
                    break;
                }
            }
            // `_checkForMixinSuperInvokedMembers`.
            if decision.is_none() {
                let uses: &[(String, ast::ExprId)] = uses_by_mixin
                    .entry(m)
                    .or_insert_with(|| uses_through_super(program, m));
                let mut names: Vec<&String> = Vec::new();
                for (name, _) in uses {
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
                if !names.is_empty() {
                    let interface = {
                        let mut p = OutlineProvider {
                            program,
                            interner,
                            core,
                            outline,
                            table: &mut *table,
                        };
                        inheritance.interface(&mut p, id)
                    };
                    let mixin_interface = {
                        let mut p = OutlineProvider {
                            program,
                            interner,
                            core,
                            outline,
                            table: &mut *table,
                        };
                        inheritance.interface(&mut p, m)
                    };
                    let sp = a.ty(written).span;
                    for the_name in names {
                        // `super != x` is `!(super == x)`, and every class has `==`. The
                        // analyzer looks for a member `!=` (UP272).
                        if bodies.is_some() && the_name == "!=" {
                            continue;
                        }
                        // `isSetter = name.endsWith('=')` (also `==`, `<=`, `[]=`: the name loses
                        // the last `=`).
                        let (missing_code, missing_text) = match the_name.strip_suffix('=') {
                            Some(s) => (
                                c::MIXIN_APPLICATION_NO_CONCRETE_SUPER_INVOKED_SETTER,
                                s.to_string(),
                            ),
                            None => (
                                c::MIXIN_APPLICATION_NO_CONCRETE_SUPER_INVOKED_MEMBER,
                                the_name.clone(),
                            ),
                        };
                        let Some(key) = model_key(interner, the_name) else {
                            decision = Some(Diagnostic::with_code(
                                missing_code,
                                sp,
                                [missing_text.as_str()],
                            ));
                            break;
                        };
                        let n = MemberName::new(interner, me.library, key);
                        let super_member_of = usize::try_from(type_index)
                            .ok()
                            .and_then(|k| interface.super_implemented.get(k))
                            .and_then(|mp| mp.get(&n))
                            .cloned();
                        let Some(super_member_of) = super_member_of else {
                            decision = Some(Diagnostic::with_code(
                                missing_code,
                                sp,
                                [missing_text.as_str()],
                            ));
                            break;
                        };
                        // `getMember(mixinType, name, forSuper: true)`: the mixin's own `super`
                        // (the constraints), seen through the mixin's arguments.
                        let Some(from_mixin) = mixin_interface
                            .super_implemented
                            .last()
                            .and_then(|mp| mp.get(&n))
                            .cloned()
                        else {
                            continue;
                        };
                        let mixin_type = if map.is_empty() {
                            from_mixin.ty
                        } else {
                            ops::substitute(from_mixin.ty, &map, table)
                        };
                        let correct =
                            correct_override(table, core, outline, &super_member_of, mixin_type);
                        let refused = !correct
                            && bodies.is_none_or(|bodies| {
                                let mut front_end = FrontEnd {
                                    program,
                                    interner,
                                    core,
                                    outline,
                                    bodies,
                                    table: &mut *table,
                                };
                                front_end.refuses(&mut inheritance, m, uses, the_name, &n)
                            });
                        if refused {
                            let (t1, t2) = (
                                table.format(mixin_type, interner, program),
                                table.format(super_member_of.ty, interner, program),
                            );
                            decision = Some(Diagnostic::with_code(
                                c::MIXIN_APPLICATION_CONCRETE_SUPER_INVOKED_MEMBER_TYPE,
                                sp,
                                [the_name.as_str(), t1.as_str(), t2.as_str()],
                            ));
                            break;
                        }
                    }
                }
            }
            output.insert((id, i), decision);
        }
    }
    output
}
