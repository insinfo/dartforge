//! The arity of `operator` methods, as in the analyzer's
//! `ErrorVerifier._checkForWrongNumberOfParametersForOperator`, optional
//! parameters (`_checkForOptionalParameterInOperator`) and the return type of
//! `[]=` (`_checkForNonVoidReturnTypeForOperator`), whose `void` the caller
//! decides (through the aliases of the program, or of the unit alone).

use crate::Unit;
use dartforge_diagnostics::Diagnostic;
use dartforge_diagnostics::codes::compile_time_error as c;
use dartforge_frontend::ast::{
    Ast, DeclKind, DirectiveKind, FunctionKind, MemberId, MemberKind, ParameterKind, TypeId,
    TypeKind, TypeParameter, TypedefKind,
};
use dartforge_intern::{Interner, SymbolId};

/// Checks the operator members of classes, mixins, enums, extensions and extension types.
/// `is_void` says whether a type written in the unit, where the type
/// parameters of its declaration (the first argument) are in scope, is `void`
/// (`type is VoidType`, through any aliases): `Some(true)` or `Some(false)`,
/// or `None` when the caller cannot know (the editor's syntactic pass, for a
/// name that may come from another unit), and then nothing is reported.
pub fn arity(
    unit: Unit<'_>,
    names: &Interner,
    is_void: &dyn Fn(&[TypeParameter], TypeId) -> Option<bool>,
) -> Vec<Diagnostic> {
    let ast = unit.ast;
    let mut out = Vec::new();
    for &id in &unit.unit.declarations {
        let (scope, members): (&[TypeParameter], &[MemberId]) = match &ast.decl(id).kind {
            DeclKind::Class(d) => (&d.type_params, &d.members),
            DeclKind::Mixin(d) => (&d.type_params, &d.members),
            DeclKind::Enum(d) => (&d.type_params, &d.members),
            DeclKind::Extension(d) => (&d.type_params, &d.members),
            DeclKind::ExtensionType(d) => (&d.type_params, &d.members),
            _ => continue,
        };
        for &id in members.iter() {
            let MemberKind::Method(fid) = &ast.member(id).kind else {
                continue;
            };
            let function = ast.function(*fid);
            if function.kind != FunctionKind::Operator {
                continue;
            }
            let (Some(name), Some(params)) = (function.name, &function.parameters) else {
                continue;
            };
            let text = names.resolve(name.sym);
            let expected = match text {
                "[]=" => Some(2),
                "<" | ">" | "<=" | ">=" | "==" | "+" | "/" | "~/" | "*" | "%" | "|" | "^" | "&"
                | "<<" | ">>" | ">>>" | "[]" => Some(1),
                "~" => Some(0),
                _ => None,
            };
            let mut wrong_arity = false;
            if let Some(expected) = expected {
                if params.len() != expected {
                    wrong_arity = true;
                    out.push(Diagnostic::with_code(
                        c::WRONG_NUMBER_OF_PARAMETERS_FOR_OPERATOR,
                        name.span,
                        [
                            text.to_string(),
                            expected.to_string(),
                            params.len().to_string(),
                        ],
                    ));
                }
            } else if text == "-" && params.len() > 1 {
                wrong_arity = true;
                out.push(Diagnostic::with_code(
                    c::WRONG_NUMBER_OF_PARAMETERS_FOR_OPERATOR_MINUS,
                    name.span,
                    [params.len().to_string()],
                ));
            }
            // `_checkForOptionalParameterInOperator`, only without an arity
            // error (one error per operator); a `required` named one is not
            // optional.
            if !wrong_arity {
                let optional = params.iter().filter(|p| {
                    p.kind == ParameterKind::Optional
                        || (p.kind == ParameterKind::Named && !p.required)
                });
                for p in optional {
                    out.push(Diagnostic::with_code(
                        c::OPTIONAL_PARAMETER_IN_OPERATOR,
                        p.span,
                        [] as [&str; 0],
                    ));
                }
            }
            // `_checkForNonVoidReturnTypeForOperator`: `[]=` with a written
            // type that is not `void` (nor an alias of `void`).
            if text == "[]="
                && let Some(t) = function.return_type
                && is_void(scope, t) == Some(false)
            {
                out.push(Diagnostic::with_code(
                    c::NON_VOID_RETURN_FOR_OPERATOR,
                    ast.ty(t).span,
                    [] as [&str; 0],
                ));
            }
        }
    }
    out
}

/// What the head of a type written in the unit is, by the unit alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Head {
    /// `void`.
    Void,
    /// Some other type: a class or another declaration of the unit, a name
    /// that no other unit can give, a function or record type, `dynamic`.
    Other,
    /// The type parameter `index` of the declaration in scope.
    Param(usize),
    /// What another unit decides: a name the unit does not declare while it
    /// imports or shares its scope, an alias of such a name, a circular
    /// alias, or an alias used without its arguments.
    Unknown,
}

/// `type is VoidType` by the unit alone, for a unit read without its program
/// (the editor's syntactic pass), in the form [`arity`] asks for. A name the
/// unit declares hides the imported ones, so a local alias is expanded, with
/// its arguments, and any other local declaration is not `void`. A name it
/// does not declare is not `void` when nothing else can bring it into scope
/// (no `import`, `part`, `part of` or augmentation): `dart:core` has no alias
/// of `void`. Otherwise the answer is `None`, and the typed pass decides.
/// `wildcard` is the symbol `_` when the unit's language has wildcard
/// variables (3.7): a type parameter `_` then binds nothing.
pub fn local_void<'a>(
    unit: Unit<'a>,
    wildcard: Option<SymbolId>,
) -> impl Fn(&[TypeParameter], TypeId) -> Option<bool> + 'a {
    let closed = !unit.unit.directives.iter().any(|d| {
        matches!(
            d.kind,
            DirectiveKind::Import { .. }
                | DirectiveKind::Part { .. }
                | DirectiveKind::PartOf { .. }
                | DirectiveKind::ImportAugment { .. }
                | DirectiveKind::AugmentLibrary { .. }
        )
    });
    let local = Local::new(unit, closed, wildcard);
    move |scope: &[TypeParameter], t: TypeId| match local.head(t, scope) {
        Head::Void => Some(true),
        Head::Other | Head::Param(_) => Some(false),
        Head::Unknown => None,
    }
}

/// The declarations of a unit by name, and the heads of its aliases.
struct Local<'a> {
    ast: &'a Ast,
    /// Nothing but the unit and `dart:core` gives names to its scope.
    closed: bool,
    /// `_` with wildcard variables: a type parameter with it binds nothing.
    wildcard: Option<SymbolId>,
    /// The names the unit declares that are not aliases.
    others: Vec<SymbolId>,
    /// The aliases, with the head of each body over its own parameters
    /// (`None` for the old form, which is a function type).
    aliases: Vec<(SymbolId, &'a [TypeParameter], Option<TypeId>, Head)>,
}

impl<'a> Local<'a> {
    fn new(unit: Unit<'a>, closed: bool, wildcard: Option<SymbolId>) -> Self {
        let ast = unit.ast;
        let mut others = Vec::new();
        let mut aliases = Vec::new();
        for &id in &unit.unit.declarations {
            match &ast.decl(id).kind {
                DeclKind::Typedef(d) => {
                    let body = match d.kind {
                        TypedefKind::Alias(t) => Some(t),
                        TypedefKind::Legacy { .. } => None,
                    };
                    aliases.push((d.name.sym, &d.type_params[..], body, Head::Unknown));
                }
                DeclKind::Class(d) => others.push(d.name.sym),
                DeclKind::Mixin(d) => others.push(d.name.sym),
                DeclKind::Enum(d) => others.push(d.name.sym),
                DeclKind::ExtensionType(d) => others.push(d.name.sym),
                DeclKind::Extension(d) => others.extend(d.name.map(|n| n.sym)),
                DeclKind::Function(f) => others.extend(ast.function(*f).name.map(|n| n.sym)),
                DeclKind::Variables(v) => others.extend(v.variables.iter().map(|v| v.name.sym)),
            }
        }
        let mut local = Local {
            ast,
            closed,
            wildcard,
            others,
            aliases,
        };
        // The heads of the aliases, to a fixpoint: every head starts unknown,
        // and a round sets the ones whose body reaches a known head through
        // aliases already set; a head once set does not change, so the rounds
        // are at most the aliases. What stays unknown depends on a name of
        // another unit, or goes round (a circular alias, an error).
        let mut changed = true;
        while changed {
            changed = false;
            for i in 0..local.aliases.len() {
                let (_, params, body, head) = local.aliases[i];
                if head != Head::Unknown {
                    continue;
                }
                let found = match body {
                    Some(t) => local.head(t, params),
                    None => Head::Other,
                };
                if found != Head::Unknown {
                    local.aliases[i].3 = found;
                    changed = true;
                }
            }
        }
        local
    }

    /// The head of the type `t`, written where the type parameters `scope`
    /// are in scope: an alias applied to arguments continues with the
    /// argument at its head, a strictly smaller part of `t`.
    fn head(&self, mut t: TypeId, scope: &[TypeParameter]) -> Head {
        loop {
            let (name, args) = match &self.ast.ty(t).kind {
                TypeKind::Void => return Head::Void,
                TypeKind::Named { name, args } => (name, args),
                _ => return Head::Other,
            };
            let [n] = &name[..] else {
                // `p.T`: the prefix of an import, or an undefined name.
                return if self.closed {
                    Head::Other
                } else {
                    Head::Unknown
                };
            };
            if let Some(index) = (scope.iter())
                .position(|p| p.name.sym == n.sym && Some(p.name.sym) != self.wildcard)
            {
                return Head::Param(index);
            }
            let Some(&(_, params, _, head)) = self.aliases.iter().find(|a| a.0 == n.sym) else {
                return if self.closed || self.others.contains(&n.sym) {
                    Head::Other
                } else {
                    Head::Unknown
                };
            };
            match head {
                // Used without arguments, the parameter is instantiated to its
                // bound: `dynamic` when it has none; a bound is left to the
                // typed pass.
                Head::Param(index) if args.is_empty() => {
                    return match params[index].bound {
                        None => Head::Other,
                        Some(_) => Head::Unknown,
                    };
                }
                Head::Param(index) if args.len() == params.len() => t = args[index],
                Head::Param(_) => return Head::Unknown,
                other => return other,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dartforge_frontend::parser::parse;

    #[test]
    fn real_operators_from_the_corpus() {
        for (source, code, operator, message) in [
            (
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../corpus/diagnostics/analyzer/wrong_number_of_parameters_for_operator/WrongNumberOfParametersForOperator__tri_89062d24.dart"
                )),
                c::WRONG_NUMBER_OF_PARAMETERS_FOR_OPERATOR,
                ">>>",
                "Operator '>>>' should declare exactly 1 parameters, but 0 found.",
            ),
            (
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../corpus/diagnostics/analyzer/wrong_number_of_parameters_for_operator/WrongNumberOfParametersForOperator__tilde_rP_rP.dart"
                )),
                c::WRONG_NUMBER_OF_PARAMETERS_FOR_OPERATOR,
                "~",
                "Operator '~' should declare exactly 0 parameters, but 2 found.",
            ),
            (
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../corpus/diagnostics/analyzer/wrong_number_of_parameters_for_operator/WrongNumberOfParametersForOperator__star_rP_rP.dart"
                )),
                c::WRONG_NUMBER_OF_PARAMETERS_FOR_OPERATOR,
                "*",
                "Operator '*' should declare exactly 1 parameters, but 2 found.",
            ),
        ] {
            let mut names = Interner::new();
            let parsed = parse(source, &mut names);
            let unit = Unit {
                ast: &parsed.ast,
                unit: &parsed.unit,
                source,
            };
            let found = arity(unit, &names, &local_void(unit, None));
            let start = source.find(&format!("operator {operator}")).unwrap() + "operator ".len();
            assert!(
                found.iter().any(|d| d.code == Some(code)
                    && d.span.start == start
                    && d.span.end == start + operator.len()
                    && d.message == message),
                "{source}: {found:?}"
            );
        }
    }

    #[test]
    fn minus_accepts_zero_or_one_parameter() {
        let source =
            "class A { operator -() => this; operator -(a) => this; operator -(a, b) => this; }";
        let mut names = Interner::new();
        let parsed = parse(source, &mut names);
        let unit = Unit {
            ast: &parsed.ast,
            unit: &parsed.unit,
            source,
        };
        let found = arity(unit, &names, &local_void(unit, None));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(
            found[0].code,
            Some(c::WRONG_NUMBER_OF_PARAMETERS_FOR_OPERATOR_MINUS)
        );
        assert_eq!(
            found[0].message,
            "Operator '-' should declare 0 or 1 parameter, but 2 found."
        );
    }

    /// The language's `operator/invalid_operators_test.dart` (3.6.2 oracle):
    /// the whole optional parameter, and none when the arity is already wrong.
    #[test]
    fn optional_and_index_return() {
        let source = "typedef V = void;\nclass A {\n  operator ==([dynamic a]) => true;\n  operator <({a = 1}) => true;\n  operator >({required a}) => true;\n  operator +([a, b]) => 0;\n  int operator []=(a, b) => 0;\n  V operator []=(a, b) {}\n}";
        let mut names = Interner::new();
        let parsed = parse(source, &mut names);
        let unit = Unit {
            ast: &parsed.ast,
            unit: &parsed.unit,
            source,
        };
        let found = arity(unit, &names, &local_void(unit, None));
        let v: Vec<(&str, &str)> = found
            .iter()
            .map(|d| {
                (
                    d.code.unwrap().info().name,
                    &source[d.span.start..d.span.end],
                )
            })
            .collect();
        assert_eq!(
            v,
            vec![
                ("optional_parameter_in_operator", "dynamic a"),
                ("optional_parameter_in_operator", "a = 1"),
                ("wrong_number_of_parameters_for_operator", "+"),
                ("non_void_return_for_operator", "int"),
            ]
        );
    }

    /// The fragments of the `non_void_return_for_operator` of `source` in
    /// the editor's syntactic pass.
    fn index_returns(source: &str) -> Vec<&str> {
        let mut names = Interner::new();
        let parsed = parse(source, &mut names);
        let unit = Unit {
            ast: &parsed.ast,
            unit: &parsed.unit,
            source,
        };
        arity(unit, &names, &local_void(unit, None))
            .iter()
            .filter(|d| d.code == Some(c::NON_VOID_RETURN_FOR_OPERATOR))
            .map(|d| &source[d.span.start..d.span.end])
            .collect()
    }

    /// Local aliases applied to arguments, used raw, and hidden by a type
    /// parameter with the alias's name (FE136): the errors of `dart analyze`
    /// 3.6.2 and 3.14.5 on the same file, which are `G<int>`, the two `V`
    /// and the raw `G` (`dynamic`).
    #[test]
    fn index_return_through_local_aliases_with_arguments() {
        let source = "typedef W<T> = void;\ntypedef G<T> = T;\ntypedef N<T> = T?;\nclass A { W<int> operator []=(a, b) {} }\nclass B { G<void> operator []=(a, b) {} }\nclass C { N<void> operator []=(a, b) {} }\nclass D { G<int> operator []=(a, b) => 0; }\nclass E<V> { V operator []=(a, b) {} }\nextension X<V> on int { V operator []=(a, b) {} }\nclass F { G operator []=(a, b) {} }\ntypedef V = void;\n";
        assert_eq!(index_returns(source), vec!["G<int>", "V", "V", "G"]);
    }

    /// With imports, a name the unit does not declare may be an alias of
    /// `void` from another library (FE136): the syntactic pass leaves `V`,
    /// `p.V`, `p.G<void>` and even `int` to the typed pass, and reports a
    /// class of the unit, which hides the imported names.
    #[test]
    fn index_return_with_imports_only_by_the_unit() {
        let source = "import 'lib.dart' as p;\nimport 'lib.dart';\nclass K {}\nclass A {\n  V operator []=(a, b) {}\n}\nclass B {\n  p.V operator []=(a, b) {}\n}\nclass C {\n  int operator []=(a, b) => 0;\n}\nclass D {\n  K operator []=(a, b) => K();\n}\nclass E {\n  p.G<void> operator []=(a, b) {}\n}\n";
        assert_eq!(index_returns(source), vec!["K"]);
    }

    /// The editor's syntactic pass follows a chain of aliases of `void`
    /// declared in the unit, in any order (FE111).
    #[test]
    fn index_return_through_a_chain_of_local_aliases() {
        let source = "typedef V2 = V1;\ntypedef V1 = V0;\ntypedef V0 = void;\nclass A {\n  V2 operator []=(a, b) {}\n}";
        let mut names = Interner::new();
        let parsed = parse(source, &mut names);
        let unit = Unit {
            ast: &parsed.ast,
            unit: &parsed.unit,
            source,
        };
        let found = arity(unit, &names, &local_void(unit, None));
        assert!(found.is_empty(), "{found:?}");
    }
}
