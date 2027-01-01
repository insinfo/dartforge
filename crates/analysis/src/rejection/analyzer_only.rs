//! The compile-time errors only the analyzer gives: the verdicts of the CFE
//! (Dart 3.6.2, `dartdevc` target) that differ from the analyzer's, in the
//! checks that have no types to consult. Those of the type phases are decided
//! where they are found, through `TypeTable::for_compile`.
//!
//! Each case was asked of the CFE itself, with the programs next to it in both
//! directions; `tests/rejection.rs` keeps them.

use dartforge_diagnostics::codes::compile_time_error as c;
use dartforge_diagnostics::{Diagnostic, Span};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionRef, LibraryId, Program, UnitId,
};
use dartforge_frontend::LanguageVersion;
use dartforge_frontend::ast::{self, DeclKind, MemberKind, TypeKind};
use dartforge_intern::Interner;

/// The analyzer's compile-time errors that the CFE never gives: the programs
/// compile and run with the official tools, so they do here.
pub const NOT_IN_THE_CFE: &[&str] = &[
    // `covariant` in a local function, a function expression or a function
    // type; where the CFE forbids it, the parser gives another error.
    "invalid_use_of_covariant",
    // The signature a mixin's `super.m` needs against the one it finds.
    "mixin_application_concrete_super_invoked_member_type",
];

/// Is `d`, found in `unit`, an error the CFE does not give there?
pub(super) fn analyzer_only(
    program: &Program,
    interner: &Interner,
    unit: UnitId,
    d: &Diagnostic,
) -> bool {
    let Some(code) = d.code else { return false };
    let u = program.unit(unit);
    let a = &u.ast;
    let is = |other: dartforge_diagnostics::Code| code.info().unique == other.info().unique;
    if NOT_IN_THE_CFE.contains(&code.info().name) {
        return true;
    }
    // `class B extends A with A`, with `A` a mixin class.
    if is(c::MIXINS_SUPER_CLASS) {
        return true;
    }
    if is(c::NO_DEFAULT_SUPER_CONSTRUCTOR_IMPLICIT) {
        return !unnamed_super_takes_positional(program, interner, unit, d.span);
    }
    if is(c::PREFIX_COLLIDES_WITH_TOP_LEVEL_MEMBER) {
        // From 3.14 on a setter collides too.
        return !program.platform_since(LanguageVersion::DART_3_14)
            && only_a_setter_collides(program, interner, u.library, text(&u.source, d.span));
    }
    // `($2,)`-like names of the positional fields of a record type.
    if is(c::INVALID_FIELD_NAME_POSITIONAL) {
        return !named_record_field(a, d.span);
    }
    // `static final Object? v;` of an extension: it is null until 3.14, which
    // refuses it. The fields that cannot be null have an error of their own.
    if is(c::FINAL_NOT_INITIALIZED) {
        return !program.platform_since(LanguageVersion::DART_3_14)
            && a.decls
                .iter()
                .any(|x| matches!(x.kind, DeclKind::Extension(_)) && contains(x.span, d.span));
    }
    if is(c::TYPE_ANNOTATION_DEFERRED_CLASS) {
        return inside(&outline_only(a), d.span);
    }
    inside(&function_type_annotations(a), d.span) && inside(&outline_only(a), d.span)
}

fn text(source: &str, span: Span) -> &str {
    source.get(span.start..span.end).unwrap_or("")
}

fn contains(outer: Span, inner: Span) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

fn inside(regions: &[Span], span: Span) -> bool {
    regions.iter().any(|r| contains(*r, span))
}

/// Does the unnamed constructor a class without constructors inherits from
/// (the class is named at `span`) need a positional argument, or not exist? The
/// CFE ignores its `required` parameters there (they come as null).
fn unnamed_super_takes_positional(
    program: &Program,
    interner: &Interner,
    unit: UnitId,
    span: Span,
) -> bool {
    let of_name = program
        .unit(unit)
        .ast
        .decls
        .iter()
        .position(|d| matches!(&d.kind, DeclKind::Class(x) if x.name.span.start == span.start));
    let Some(class) = of_name.and_then(|i| program.class_of_decl(unit, ast::DeclId(i as u32)))
    else {
        return true;
    };
    let Some(unnamed) = interner.lookup("") else {
        return true;
    };
    let mut next: Option<ClassId> = program.class(class).supertype_class;
    // `A with M` takes the constructors of `A`.
    for _ in 0..program.classes.len() {
        let Some(s) = next else { break };
        let s = program.class(s);
        if let Some(&f) = s.constructors.get(&unnamed) {
            let FunctionRef::Constructor { unit, member } = program.function(f).node else {
                return true;
            };
            let MemberKind::Constructor(k) = &program.unit(unit).ast.member(member).kind else {
                return true;
            };
            return k
                .parameters
                .iter()
                .any(|p| p.kind == ast::ParameterKind::Required);
        }
        if s.kind != ClassKind::MixinApplication {
            break;
        }
        next = s.supertype_class;
    }
    true
}

/// Is a setter the only top-level member of `library` called `name`?
fn only_a_setter_collides(
    program: &Program,
    interner: &Interner,
    library: LibraryId,
    name: &str,
) -> bool {
    let declared = &program.library(library).declared;
    let binding = interner.lookup(name).and_then(|n| declared.get(&n));
    !binding.is_some_and(|b| {
        matches!(
            b.getter,
            Some(
                Element::Class(_)
                    | Element::Function(_)
                    | Element::Variable(_)
                    | Element::Typedef(_)
                    | Element::Extension(_)
            )
        )
    })
}

/// Is `span` the name of a named field, of a record type or literal?
fn named_record_field(a: &ast::Ast, span: Span) -> bool {
    a.types.iter().any(|t| {
        matches!(&t.kind, TypeKind::Record { named, .. }
            if named.iter().any(|(n, _)| n.span == span))
    }) || a.exprs.iter().any(|e| {
        matches!(&e.kind, ast::ExprKind::Record { named, .. }
            if named.iter().any(|(n, _)| n.span == span))
    })
}

/// The types only the CFE's outline reads, where it does not look for deferred
/// types nor at the annotations of a function type: the clauses of a
/// declaration, the bounds of its type parameters, an alias, the return type of
/// a top-level function or of a method, and the target of a redirecting factory.
fn outline_only(a: &ast::Ast) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut types: Vec<ast::TypeId> = Vec::new();
    let mut functions: Vec<ast::FunctionId> = Vec::new();
    fn bounds(params: &[ast::TypeParameter], types: &mut Vec<ast::TypeId>) {
        types.extend(params.iter().filter_map(|p| p.bound));
    }
    for d in &a.decls {
        match &d.kind {
            DeclKind::Class(x) => {
                bounds(&x.type_params, &mut types);
                types.extend(x.extends);
                types.extend(x.with.iter().chain(x.implements.iter()));
            }
            DeclKind::Mixin(x) => {
                bounds(&x.type_params, &mut types);
                types.extend(x.on.iter().chain(x.implements.iter()));
            }
            DeclKind::Enum(x) => {
                bounds(&x.type_params, &mut types);
                types.extend(x.with.iter().chain(x.implements.iter()));
            }
            DeclKind::Extension(x) => {
                bounds(&x.type_params, &mut types);
                types.push(x.on);
            }
            DeclKind::ExtensionType(x) => {
                bounds(&x.type_params, &mut types);
                types.extend(x.implements.iter());
            }
            DeclKind::Typedef(x) => {
                bounds(&x.type_params, &mut types);
                match &x.kind {
                    ast::TypedefKind::Alias(t) => types.push(*t),
                    ast::TypedefKind::Legacy {
                        return_type,
                        parameters,
                    } => {
                        types.extend(*return_type);
                        out.extend(parameters.iter().map(|p| p.span));
                    }
                }
            }
            DeclKind::Function(f) => functions.push(*f),
            DeclKind::Variables(_) => {}
        }
    }
    for m in &a.members {
        match &m.kind {
            MemberKind::Method(f) => functions.push(*f),
            MemberKind::Constructor(k) => types.extend(k.redirect.as_ref().map(|r| r.ty)),
            MemberKind::Field(_) => {}
        }
    }
    for f in functions {
        let f = a.function(f);
        bounds(&f.type_params, &mut types);
        types.extend(f.return_type);
    }
    out.extend(types.into_iter().map(|t| a.ty(t).span));
    out
}

/// The annotations of the parameters of `Function` types.
fn function_type_annotations(a: &ast::Ast) -> Vec<Span> {
    fn of(ps: &[ast::Parameter], out: &mut Vec<Span>) {
        for p in ps {
            out.extend(p.metadata.iter().map(|m| m.span));
            if let Some(inner) = &p.function_parameters {
                of(inner, out);
            }
        }
    }
    let mut out = Vec::new();
    for t in &a.types {
        if let TypeKind::Function { parameters, .. } = &t.kind {
            of(parameters, &mut out);
        }
    }
    out
}
