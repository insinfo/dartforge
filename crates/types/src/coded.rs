//! Analyzer codes for the diagnostics this crate emits as text only.
//!
//! Part of the inference writes `"{template}: <rest>"` with the templates of
//! [`crate::codes`], without a [`Code`]. [`encode_types`] recognizes those
//! texts and converts them: the code is what the emitter itself meant (the
//! `name` of the [`crate::DiagnosticCode`]), and the arguments are the quoted
//! fragments it wrote. It decides no semantics. The `analyze` command and the
//! compilers (which refuse a program by code) read the diagnostics through it;
//! when an emitter attaches the code itself, it is left as is.

use dartforge_diagnostics::{Code, Diagnostic, codes};

/// The single-quoted fragments of `s`, in order.
pub fn quoted(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('\'') {
        let after = &rest[i + 1..];
        match after.find('\'') {
            Some(j) => {
                out.push(after[..j].to_string());
                rest = &after[j + 1..];
            }
            None => break,
        }
    }
    out
}

/// Names in `types::codes` that are not analyzer 3.6 code names, and the
/// official code that describes the same rule.
const ALIASES: &[(&str, &str)] = &[
    // Reading a non-nullable local before definite assignment.
    (
        "definitely_unassigned_variable",
        "not_assigned_potentially_non_nullable_local_variable",
    ),
];

/// Reported names shared by several `uniqueName`s: which variant the bridge
/// uses when the emitter does not say the context.
const VARIANTS: &[(&str, &str)] = &[
    (
        "return_of_invalid_type",
        "CompileTimeErrorCode.RETURN_OF_INVALID_TYPE_FROM_FUNCTION",
    ),
    (
        "class_instantiation_access_to_instance_member",
        "CompileTimeErrorCode.CLASS_INSTANTIATION_ACCESS_TO_INSTANCE_MEMBER",
    ),
    (
        "class_instantiation_access_to_static_member",
        "CompileTimeErrorCode.CLASS_INSTANTIATION_ACCESS_TO_STATIC_MEMBER",
    ),
    (
        "class_instantiation_access_to_unknown_member",
        "CompileTimeErrorCode.CLASS_INSTANTIATION_ACCESS_TO_UNKNOWN_MEMBER",
    ),
];

fn by_name(name: &str) -> Option<Code> {
    let name = ALIASES
        .iter()
        .find(|(a, _)| *a == name)
        .map(|(_, b)| *b)
        .unwrap_or(name);
    if let Some((_, u)) = VARIANTS.iter().find(|(n, _)| *n == name) {
        return Code::by_unique(u);
    }
    Code::by_name(name)
}

/// Codes whose last argument is additional information that, outside of
/// records, is empty (`ARGUMENT_TYPE_NOT_ASSIGNABLE` `{2}`).
const LAST_OPTIONAL: &[&str] = &["argument_type_not_assignable"];

/// The templates of `types::codes` that inference uses today.
fn types_templates() -> Vec<crate::DiagnosticCode> {
    use crate::codes as c;
    vec![
        c::ARGUMENT_TYPE_NOT_ASSIGNABLE,
        c::RETURN_OF_INVALID_TYPE,
        c::INVALID_ASSIGNMENT,
        c::ASSIGNMENT_TO_FINAL_LOCAL,
        c::ASSIGNMENT_TO_FINAL,
        c::ASSIGNMENT_TO_FINAL_NO_SETTER,
        c::ASSIGNMENT_TO_METHOD,
        c::UNDEFINED_EXTENSION_SETTER,
        c::UNDEFINED_EXTENSION_GETTER,
        c::UNDEFINED_EXTENSION_METHOD,
        c::STATIC_ACCESS_TO_INSTANCE_MEMBER,
        c::CLASS_INSTANTIATION_ACCESS_TO_INSTANCE_MEMBER,
        c::CLASS_INSTANTIATION_ACCESS_TO_STATIC_MEMBER,
        c::CLASS_INSTANTIATION_ACCESS_TO_UNKNOWN_MEMBER,
        c::NEW_WITH_UNDEFINED_CONSTRUCTOR,
        c::NEW_WITH_UNDEFINED_CONSTRUCTOR_DEFAULT,
        c::INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR,
        c::INVOCATION_OF_EXTENSION_WITHOUT_CALL,
        c::UNDEFINED_EXTENSION_OPERATOR,
        c::EXTENSION_OVERRIDE_ACCESS_TO_STATIC_MEMBER,
        c::ASSIGNMENT_TO_CONST,
        c::ASSIGNMENT_TO_TYPE,
        c::ASSIGNMENT_TO_FUNCTION,
        c::NOT_INITIALIZED_NON_NULLABLE_VARIABLE,
        c::DEFINITELY_UNASSIGNED_VARIABLE,
        c::UNDEFINED_IDENTIFIER,
        c::REFERENCED_BEFORE_DECLARATION,
        c::UNDEFINED_GETTER,
        c::UNDEFINED_SETTER,
        c::UNDEFINED_METHOD,
        c::UNDEFINED_OPERATOR,
        c::AMBIGUOUS_EXTENSION_MEMBER_ACCESS,
        c::AWAIT_IN_WRONG_CONTEXT,
        c::YIELD_EACH_IN_NON_GENERATOR,
        c::NON_BOOL_CONDITION,
        c::NON_BOOL_NEGATION_EXPRESSION,
        c::EXTRA_POSITIONAL_ARGUMENTS,
        c::NOT_ENOUGH_POSITIONAL_ARGUMENTS,
        c::MISSING_REQUIRED_ARGUMENT,
        c::UNDEFINED_NAMED_PARAMETER,
        c::TYPE_ARGUMENT_NOT_MATCHING_BOUNDS,
        c::CONST_WITH_NON_CONSTANT_ARGUMENT,
        c::CONST_EVAL_THROWS_EXCEPTION,
        c::EQUAL_ELEMENTS_IN_CONST_SET,
        c::EQUAL_KEYS_IN_CONST_MAP,
        c::CONST_INITIALIZED_WITH_NON_CONSTANT_VALUE,
        c::INVALID_NULL_AWARE_OPERATOR,
        c::UNNECESSARY_CAST,
        c::UNNECESSARY_TYPE_CHECK_TRUE,
        c::DEAD_CODE,
    ]
}

/// A `types` diagnostic (body or outline) → a diagnostic with a code.
/// `span_text` is the source fragment the diagnostic covers (it serves as the
/// argument when the emitter did not write the name).
pub fn encode_types(d: &Diagnostic, span_text: &str) -> Diagnostic {
    if d.code.is_some() {
        return d.clone();
    }
    for m in types_templates() {
        if let Some(rest) = d.message.strip_prefix(m.template) {
            let Some(code) = by_name(m.name) else { break };
            let mut args = quoted(rest);
            if LAST_OPTIONAL.contains(&code.info().name) && args.len() == 2 {
                args.push(String::new());
            }
            return Diagnostic::with_code(code, d.span, args);
        }
    }
    // Old fixed messages of the outline (today `types` reports type names
    // already with the analyzer code); the name is the text in the span.
    let name = span_text
        .split('<')
        .next()
        .unwrap_or("")
        .trim_end_matches('?')
        .trim();
    let code = match d.message.as_str() {
        "Tipo não encontrado no escopo da biblioteca" => {
            Some((codes::compile_time_error::UNDEFINED_CLASS, vec![name]))
        }
        "O símbolo encontrado não é um tipo" | "O elemento prefixado não é um tipo" => {
            Some((codes::compile_time_error::NOT_A_TYPE, vec![name]))
        }
        "Tipo prefixado não encontrado" => {
            Some((codes::compile_time_error::UNDEFINED_CLASS, vec![name]))
        }
        "Parâmetro de tipo não aceita argumentos de tipo" => {
            Some((codes::parser::TYPE_ARGUMENTS_ON_TYPE_VARIABLE, vec![name]))
        }
        "Referência ambígua de tipo" => {
            Some((codes::compile_time_error::AMBIGUOUS_IMPORT, vec![name, ""]))
        }
        _ => None,
    };
    match code {
        Some((c, args)) => Diagnostic::with_code(c, d.span, args),
        None => d.clone(),
    }
}
