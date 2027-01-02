//! The Dart members exposed by a JS wrapper, shared by reachability and emission.

use crate::{OutlineTypes, Resolved, Type, TypeId, TypeTable, UnitBodyTypes};
use dartforge_elements::model::{
    ClassId, Element, FunctionElementId, FunctionKind, FunctionRef, Program, UnitId,
};
use dartforge_frontend::ast;
use dartforge_intern::Interner;
use rustc_hash::FxHashMap;

/// The functions of the SDK that wrap a Dart object, with the position of the
/// type of the object among their type parameters.
const WRAPPERS: [(&str, &str, usize); 3] = [
    ("dart:js_interop", "createJSInteropWrapper", 0),
    ("dart:js_util", "createDartExport", 0),
    ("dart:js_util", "createStaticInteropMock", 1),
];

/// The position of the type of the object that `f` wraps, when `f` is one of
/// the SDK's functions that export a Dart object.
pub fn wrapper(program: &Program, interner: &Interner, f: FunctionElementId) -> Option<usize> {
    let f = program.function(f);
    if f.class.is_some() || f.extension.is_some() {
        return None;
    }
    let (library, name) = (
        program.library(f.library).uri.as_str(),
        interner.resolve(f.name),
    );
    WRAPPERS
        .iter()
        .find_map(|&(l, n, index)| (l == library && n == name).then_some(index))
}

/// A concrete instance member and the optional name expression in its annotation.
pub struct Member {
    pub id: FunctionElementId,
    pub rename: Option<(UnitId, ast::ExprId)>,
}

/// A wrapper's static Dart type and its exported members in property order.
/// Getters and setters with the same JS name share a property.
pub struct Export {
    pub object: TypeId,
    pub class: ClassId,
    pub mock: Option<TypeId>,
    pub members: Vec<Member>,
}

/// Resolves an SDK export call before erasure, including inferred type arguments.
///
/// ```
/// use dartforge_types::{js_export, OutlineTypes, TypeTable, UnitBodyTypes};
/// use dartforge_elements::model::{FunctionElementId, Program};
/// use dartforge_frontend::ast::Arguments;
/// use dartforge_intern::Interner;
/// fn exported_count(p: &Program, i: &Interner, t: &TypeTable, o: &OutlineTypes,
///                   u: &UnitBodyTypes, f: FunctionElementId, args: &Arguments) -> usize {
///     js_export::resolve(p, i, t, o, u, f, args, false).map_or(0, |export| export.members.len())
/// }
/// ```
///
/// The program is valid: the static checks of the interop come before, with
/// their own diagnostics.
///
/// A `late final` field without an initializer has a setter in Dart, but the SDK
/// exports no `final` field with one (`ExportChecker._collectOverrides`), and the
/// setter of a superclass with the same name stays. The DDC makes accessors of its
/// `late` fields before that, and exports their setter: `final_setters`, for the
/// development profile.
#[allow(clippy::too_many_arguments)]
pub fn resolve(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    unit: &UnitBodyTypes,
    fid: FunctionElementId,
    args: &ast::Arguments,
    final_setters: bool,
) -> Option<Export> {
    if args.args.is_empty() {
        return None;
    }
    let index = wrapper(program, interner, fid)?;
    let argument = |i| {
        unit.instantiation(args.span.start)
            .and_then(|types| types.get(i))
            .or_else(|| unit.annotation_types.get(args.type_args.get(i)?))
            .copied()
    };
    let object = argument(index).or_else(|| unit.get_type(args.args[0].value))?;
    let Type::Interface { class, .. } = *table.get(object) else {
        return None;
    };
    let mut chain = Vec::new();
    let mut current = Some(class);
    while let Some(c) = current {
        let k = program.class(c);
        if Some(k.library) == program.core || chain.contains(&c) {
            break;
        }
        chain.push(c);
        chain.extend(k.mixin_classes.iter().rev());
        current = k.supertype_class;
    }
    // Override by Dart selector (including unannotated overrides) before renaming.
    let mut slots = FxHashMap::default();
    let mut members = Vec::new();
    for c in chain.into_iter().rev() {
        let k = program.class(c);
        let all = whole_class(program, interner, c);
        let mut declared: Vec<_> = k.instance_members.iter().collect();
        // The SDK visits procedures before fields.
        declared.sort_by_key(|&(_, &id)| (program.function(id).variable.is_some(), id));
        for (&selector, &id) in declared {
            let member = program.function(id);
            // The synthetic `index` and `name` of an enum stand for the
            // members of `_Enum` in `dart:core`, which the SDK does not export.
            let synthetic = matches!(member.node, FunctionRef::None) && member.variable.is_none();
            let final_setter = !final_setters
                && member.variable.is_some_and(|v| {
                    let v = program.variable(v);
                    v.final_ && v.setter == Some(id)
                });
            if member.abstract_
                || final_setter
                || member.external
                || member.kind == FunctionKind::Operator
                || synthetic
            {
                continue;
            }
            let private = interner
                .resolve(selector)
                .starts_with('_')
                .then_some(k.library);
            let slot = *slots.entry((private, selector)).or_insert_with(|| {
                members.push(None);
                members.len() - 1
            });
            let own = own_annotation(program, interner, id);
            members[slot] = ((all || own.is_some())
                && outline.functions[id.0 as usize].type_params.is_empty())
            .then_some(Member {
                id,
                rename: own.flatten(),
            });
        }
    }
    let members = members.into_iter().flatten().collect();
    Some(Export {
        object,
        class,
        mock: if index == 1 { argument(0) } else { None },
        members,
    })
}

/// Every member that an export of some object may have: those of the annotated
/// classes and the ones annotated on their own, in the classes outside the SDK,
/// whether or not the program exports an object that has them. [`resolve`] picks
/// its members among these.
pub fn exportable(program: &Program, interner: &Interner) -> Vec<Member> {
    let Some(name) = interner.lookup("JSExport") else {
        return Vec::new();
    };
    // Looking for the annotations of a member walks its unit: only the libraries
    // that write the name are worth it.
    let named = |metadata: &[ast::Annotation]| {
        metadata
            .iter()
            .any(|a| a.name.iter().any(|part| part.sym == name))
    };
    let mut libraries = vec![false; program.libraries.len()];
    for unit in &program.units {
        let library = unit.library.0 as usize;
        if !libraries[library] && !program.library(unit.library).is_sdk {
            libraries[library] = unit.ast.decls.iter().any(|d| named(&d.metadata))
                || unit.ast.members.iter().any(|m| named(&m.metadata));
        }
    }
    let mut members = Vec::new();
    for (index, class) in program.classes.iter().enumerate() {
        if !libraries[class.library.0 as usize] {
            continue;
        }
        let all = whole_class(program, interner, ClassId(index as u32));
        for &id in class.instance_members.values() {
            let own = own_annotation(program, interner, id);
            if all || own.is_some() {
                members.push(Member {
                    id,
                    rename: own.flatten(),
                });
            }
        }
    }
    members
}

/// Whether `@JSExport` on the class `c` exports all its members.
fn whole_class(program: &Program, interner: &Interner, c: ClassId) -> bool {
    program.class(c).decl.is_some_and(|d| {
        let metadata = &program.unit(d.unit).ast.decl(d.decl).metadata;
        annotation(program, interner, d.unit, metadata).is_some()
    })
}

/// The `@JSExport` of the member `id` itself, with the name it gives.
fn own_annotation(
    program: &Program,
    interner: &Interner,
    id: FunctionElementId,
) -> Option<Option<(UnitId, ast::ExprId)>> {
    let (metadata, unit) = crate::phase_result::element_annotations(
        program,
        &Resolved::Element(Element::Function(id)),
    );
    annotation(program, interner, unit?, metadata)
}

fn annotation(
    p: &Program,
    i: &Interner,
    unit: UnitId,
    metadata: &[ast::Annotation],
) -> Option<Option<(UnitId, ast::ExprId)>> {
    metadata.iter().rev().find_map(|a| {
        let Element::Class(c) = crate::annotations::annotation_element(p, i, unit, a)? else {
            return None;
        };
        let class = p.class(c);
        if i.resolve(class.name) != "JSExport"
            || !matches!(
                p.library(class.library).uri.as_str(),
                "dart:_js_annotations" | "dart:js_interop"
            )
        {
            return None;
        }
        let arg = a.arguments.as_ref().and_then(|a| a.args.first());
        Some(arg.map(|a| (unit, a.value)))
    })
}
