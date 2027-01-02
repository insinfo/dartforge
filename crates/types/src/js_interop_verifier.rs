//! `JsInteropVerifier` of analyzer 3.14 (`generated/js_interop_verifier.dart`): an
//! `@JS` on an external constructor of an extension type of JavaScript interop has
//! no effect. SDK 3.13 and the older ones do not have the rule.

use crate::annotations::{is_shadowed, library_name};
use crate::extension_types::representation_cycles;
use crate::resolve::OutlineTypes;
use crate::table::{Type, TypeTable};
use dartforge_diagnostics::codes::compile_time_error::JS_INTEROP_EXTENSION_CONSTRUCTOR_JS_ANNOTATION_HAS_NO_EFFECT;
use dartforge_diagnostics::{Diagnostic, Span};
use dartforge_elements::model::{ClassId, Element, LibraryId, Program, UnitId};
use dartforge_elements::sdk::SdkVersion;
use dartforge_frontend::LanguageVersion;
use dartforge_frontend::ast::{Annotation, Ast, DeclKind, MemberKind};
use dartforge_intern::Interner;
use std::collections::{HashMap, HashSet};

/// Whether the analyzer of an SDK has the rule; not that of an unknown version.
pub fn applies(sdk: Option<SdkVersion>) -> bool {
    sdk.is_some_and(|v| v.language >= LanguageVersion::new(3, 14))
}

/// The errors of library `lib`, at the name of each annotation. `types` starts
/// empty and serves every library of the program.
pub fn verify(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    lib: LibraryId,
    types: &mut Option<InteropTypes>,
) -> Vec<(UnitId, Diagnostic)> {
    let mut output = Vec::new();
    for &u in &program.library(lib).units {
        let unit = program.unit(u);
        for &d in &unit.unit.declarations {
            let DeclKind::ExtensionType(declaration) = &unit.ast.decl(d).kind else {
                continue;
            };
            let constructors = (declaration.members.iter())
                .map(|&m| unit.ast.member(m))
                .filter(|m| matches!(&m.kind, MemberKind::Constructor(c) if c.external));
            let spans: Vec<Span> = constructors
                .flat_map(|m| m.metadata.iter())
                .filter(|m| is_js(program, interner, table, outline, u, m))
                .map(|m| name_span(&unit.ast, m))
                .collect();
            if spans.is_empty() {
                continue;
            }
            let Some(class) = program.class_of_decl(u, d) else {
                continue;
            };
            let types = types.get_or_insert_with(|| InteropTypes::new(program, table, outline));
            if types.contains(program, interner, table, outline, class) {
                let code = JS_INTEROP_EXTENSION_CONSTRUCTOR_JS_ANNOTATION_HAS_NO_EFFECT;
                let error = |span| (u, Diagnostic::with_code(code, span, [""; 0]));
                output.extend(spans.into_iter().map(error));
            }
        }
    }
    output
}

/// `ElementAnnotation.isJS`: the class `JS` of `dart:js_interop`, or that of
/// `dart:_js_annotations`, which `package:js` exports.
fn is_js(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    u: UnitId,
    m: &Annotation,
) -> bool {
    constructed(program, interner, table, outline, u, m).is_some_and(|c| {
        let class = program.class(c);
        interner.resolve(class.name) == "JS"
            && (program.library(class.library).uri == "dart:js_interop"
                || library_name(program, interner, class.library) == "_js_annotations")
    })
}

/// The class whose constructor the name of annotation `m` is, for
/// `ElementAnnotation.element`: in `@C()`, `@C.named()` and `@C.new()`, also by an
/// alias whose type is `C`, and without the arguments that an annotation must have.
/// `@A`, with `A` an alias, is a type.
fn constructed(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    u: UnitId,
    m: &Annotation,
) -> Option<ClassId> {
    let first = m.name.first()?;
    if is_shadowed(&program.unit(u).ast, interner, m.span.start, first.sym) {
        return None;
    }
    let of_type = |e: &Element| matches!(e, Element::Class(_) | Element::Typedef(_));
    let plain = (program.lookup_in_unit(u, first.sym)).filter(|b| !b.ambiguous);
    let plain = plain.and_then(|b| b.getter);
    let prefixed = |second| {
        let found = program.lookup_prefixed_in_unit(u, first.sym, second);
        found.filter(|b| !b.ambiguous).and_then(|b| b.getter)
    };
    let (element, member) = match &m.name[..] {
        [_] => (plain?, None),
        [_, second] => match plain.filter(of_type) {
            Some(e) => (e, Some(second.sym)),
            None => (prefixed(second.sym)?, None),
        },
        [_, second, third] => (prefixed(second.sym)?, Some(third.sym)),
        _ => return None,
    };
    let class = match element {
        Element::Class(c) => c,
        Element::Typedef(t) if member.is_some() || m.arguments.is_some() => {
            match table.get(outline.typedefs[t.0 as usize].target_type) {
                Type::Interface { class, .. } => *class,
                _ => return None,
            }
        }
        _ => return None,
    };
    let constructor = match member {
        Some(n) if interner.resolve(n) != "new" => n,
        _ => interner.lookup("")?,
    };
    (program.class(class).constructors.contains_key(&constructor)).then_some(class)
}

/// `Annotation.nameEntity`: the first name and, when a period comes right after it,
/// the second: `A.named` in `@A.named()`, `p.A` in `@p.A.named()` and `A` in
/// `@A<int>.named()`.
fn name_span(ast: &Ast, m: &Annotation) -> Span {
    let first = m.name[0].span;
    let arguments = m.type_args.first().map(|&t| ast.ty(t).span.start);
    let second = (m.name.get(1)).filter(|n| arguments.is_none_or(|a| n.span.start < a));
    Span {
        start: first.start,
        end: second.map_or(first.end, |n| n.span.end),
    }
}

/// `_isInteropExtensionType`, with the answers it gave.
pub struct InteropTypes {
    /// The types whose representation the analyzer takes for invalid, because it
    /// depends on itself.
    in_cycle: HashSet<ClassId>,
    known: HashMap<ClassId, bool>,
}

impl InteropTypes {
    fn new(program: &Program, table: &TypeTable, outline: &OutlineTypes) -> InteropTypes {
        InteropTypes {
            in_cycle: representation_cycles(program, table, outline),
            known: HashMap::new(),
        }
    }

    /// `class` is one of the `JS…` types of `dart:js_interop`, or its
    /// representation, as written in its declaration, is one of these types.
    fn contains(
        &mut self,
        program: &Program,
        interner: &Interner,
        table: &TypeTable,
        outline: &OutlineTypes,
        class: ClassId,
    ) -> bool {
        let mut followed = Vec::new();
        let mut current = class;
        let answer = loop {
            if let Some(&known) = self.known.get(&current) {
                break known;
            }
            followed.push(current);
            let c = program.class(current);
            if interner.resolve(c.name).starts_with("JS")
                && program.library(c.library).uri == "dart:js_interop"
            {
                break true;
            }
            if self.in_cycle.contains(&current) {
                break false;
            }
            let of = c
                .representation
                .and_then(|v| outline.variables[v.0 as usize].declared_type);
            match of.map(|t| table.get(t)) {
                Some(&Type::ExtensionType { decl, .. }) => current = decl,
                _ => break false,
            }
        };
        self.known.extend(followed.into_iter().map(|c| (c, answer)));
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_since_3_14() {
        let applies = |version| applies(SdkVersion::parse(version));
        assert!(applies("3.14.0") && applies("3.14.5-1.0.dev") && applies("4.0.0"));
        assert!(!applies("3.6.2") && !applies("3.13.9"));
        assert!(!super::applies(None));
    }
}
