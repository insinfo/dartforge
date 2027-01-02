//! The Dart members exposed by a JS wrapper, shared by reachability and emission.

use crate::annotations::{annotated_constant, annotation_element, written_element};
use crate::const_eval::evaluation::Engine;
use crate::const_eval::value::{Field, InstanceState};
use crate::{BodyTypes, CoreTypes, OutlineTypes, Type, TypeId, TypeTable, UnitBodyTypes};
use dartforge_elements::model::{
    ClassId, Element, FunctionElementId, FunctionKind, FunctionRef, LibraryId, Program, UnitId,
    VariableId, VariableRef,
};
use dartforge_frontend::ast;
use dartforge_intern::Interner;
use rustc_hash::{FxHashMap, FxHashSet};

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

/// A concrete instance member and its name in JavaScript.
pub struct Member {
    pub id: FunctionElementId,
    pub name: String,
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
/// use dartforge_types::{js_export, BodyTypes, OutlineTypes, TypeTable, UnitBodyTypes};
/// use dartforge_elements::model::{FunctionElementId, Program};
/// use dartforge_frontend::ast::Arguments;
/// use dartforge_intern::Interner;
/// fn exported_count(p: &Program, i: &Interner, t: &TypeTable, o: &OutlineTypes, b: &BodyTypes,
///                   u: &UnitBodyTypes, f: FunctionElementId, args: &Arguments) -> usize {
///     let annotations = js_export::Annotations::read(p, i, t, o, b);
///     js_export::resolve(p, i, t, o, u, f, args, || &annotations, false)
///         .map_or(0, |export| export.members.len())
/// }
/// ```
///
/// `annotations` gives the annotations of the program; it is asked only when `fid`
/// is one of the functions that export an object.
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
pub fn resolve<'a>(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    unit: &UnitBodyTypes,
    fid: FunctionElementId,
    args: &ast::Arguments,
    annotations: impl FnOnce() -> &'a Annotations,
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
    let annotations = annotations();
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
            members[slot] = annotations
                .name(program, interner, c, id)
                .filter(|_| outline.functions[id.0 as usize].type_params.is_empty())
                .map(|name| Member { id, name });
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

/// The classes and the members that the program exports with `@JSExport`. An
/// annotation counts by its value, as in the SDK: the class may be written in place
/// or be the target of a `typedef`, and the value may be that of a constant.
#[derive(Debug, Default)]
pub struct Annotations {
    /// The classes whose annotation exports all their members.
    classes: FxHashSet<ClassId>,
    /// The name in the annotation of each member that has one; empty when it gives
    /// none, and the member keeps its own.
    members: FxHashMap<FunctionElementId, String>,
}

impl Annotations {
    /// The annotations of the classes outside the SDK, which exports none.
    pub fn read(
        program: &Program,
        interner: &Interner,
        table: &TypeTable,
        outline: &OutlineTypes,
        bodies: &BodyTypes,
    ) -> Annotations {
        let marks = Marks {
            program,
            interner,
            table,
            outline,
            bodies,
        };
        // The declaration of each annotated method: its element has no link to it.
        let mut methods = FxHashMap::default();
        for (index, unit) in program.units.iter().enumerate() {
            if program.library(unit.library).is_sdk {
                continue;
            }
            for (member, declaration) in unit.ast.members.iter().enumerate() {
                if let ast::MemberKind::Method(f) = declaration.kind
                    && !declaration.metadata.is_empty()
                {
                    methods.insert((UnitId(index as u32), f), ast::MemberId(member as u32));
                }
            }
        }
        // In the order of the source, for each class and member: the last one wins.
        let mut classes = Vec::new();
        let mut members = Vec::new();
        for (index, class) in program.classes.iter().enumerate() {
            if program.library(class.library).is_sdk {
                continue;
            }
            let id = ClassId(index as u32);
            if let Some(d) = class.decl {
                for a in &program.unit(d.unit).ast.decl(d.decl).metadata {
                    classes.extend(marks.of(d.unit, None, a).map(|m| (id, d.unit, m)));
                }
            }
            for &f in class.instance_members.values() {
                let e = program.function(f);
                let declared = match (e.variable, e.node) {
                    (Some(v), _) => match program.variable(v).node {
                        VariableRef::Field { unit, member, .. } => Some((unit, member)),
                        _ => None,
                    },
                    (None, FunctionRef::Function { unit, function }) => {
                        methods.get(&(unit, function)).map(|&m| (unit, m))
                    }
                    _ => None,
                };
                if let Some((unit, member)) = declared {
                    for a in &program.unit(unit).ast.member(member).metadata {
                        members.extend(marks.of(unit, Some(id), a).map(|m| (f, unit, m)));
                    }
                }
            }
        }
        let mut result = Annotations::default();
        if classes.is_empty() && members.is_empty() {
            return result;
        }
        let mut table = table.clone();
        let core = CoreTypes::init(&mut table, program, interner);
        let libraries = (0..program.libraries.len())
            .map(|index| LibraryId(index as u32))
            .collect();
        let mut engine = Engine::new(
            program, interner, &mut table, &core, outline, bodies, &libraries,
        );
        for (class, unit, mark) in classes {
            if marks.name(&mut engine, unit, mark).is_some() {
                result.classes.insert(class);
            }
        }
        for (member, unit, mark) in members {
            if let Some(name) = marks.name(&mut engine, unit, mark) {
                result.members.insert(member, name);
            }
        }
        result
    }

    /// The name in JavaScript of the member `id` of the class `class`, when some
    /// annotation exports it.
    pub fn name(
        &self,
        program: &Program,
        interner: &Interner,
        class: ClassId,
        id: FunctionElementId,
    ) -> Option<String> {
        match self.members.get(&id) {
            Some(name) if !name.is_empty() => Some(name.clone()),
            None if !self.classes.contains(&class) => None,
            _ => Some(interner.resolve(program.function(id).name).to_string()),
        }
    }

    /// The names of all the members that an export of some object may have, whether
    /// or not the program exports an object that has them.
    pub fn names(&self, program: &Program, interner: &Interner) -> FxHashSet<String> {
        let annotated = self.members.keys().copied();
        let inherited = self
            .classes
            .iter()
            .flat_map(|&c| program.class(c).instance_members.values().copied());
        annotated
            .chain(inherited)
            .filter_map(|id| self.name(program, interner, program.function(id).class?, id))
            .collect()
    }
}

/// An annotation that may be a `@JSExport`.
enum Mark<'a> {
    /// A call of the constructor, by the name of the class or of a `typedef` of it.
    Call(&'a ast::Annotation),
    /// The value of a constant.
    Constant(VariableId),
}

struct Marks<'a> {
    program: &'a Program,
    interner: &'a Interner,
    table: &'a TypeTable,
    outline: &'a OutlineTypes,
    bodies: &'a BodyTypes,
}

impl Marks<'_> {
    fn is_export(&self, class: ClassId) -> bool {
        let c = self.program.class(class);
        self.interner.resolve(c.name) == "JSExport"
            && matches!(
                self.program.library(c.library).uri.as_str(),
                "dart:_js_annotations" | "dart:js_interop"
            )
    }

    fn is_object(&self, class: ClassId) -> bool {
        let c = self.program.class(class);
        Some(c.library) == self.program.core && self.interner.resolve(c.name) == "Object"
    }

    /// The annotation `a`, written in `unit`, if by what its name refers to it may
    /// be a `@JSExport`. `class` is the class of an annotated member.
    fn of<'a>(
        &self,
        unit: UnitId,
        class: Option<ClassId>,
        a: &'a ast::Annotation,
    ) -> Option<Mark<'a>> {
        let (program, outline, table) = (self.program, self.outline, self.table);
        if let Some(v) = annotated_constant(program, outline, table, unit, class, a) {
            return self.may_be_export(v).then_some(Mark::Constant(v));
        }
        let class = match written_element(self.program, unit, a)? {
            Element::Class(c) => c,
            Element::Typedef(t) => {
                let target = self.outline.typedefs[t.0 as usize].target_type;
                let Type::Interface { class, .. } = self.table.get(target) else {
                    return None;
                };
                *class
            }
            _ => return None,
        };
        // The scopes of a unit are only built for an annotation that matters.
        let called = self.is_export(class)
            && annotation_element(self.program, self.interner, unit, a).is_some();
        called.then_some(Mark::Call(a))
    }

    /// Whether the constant `v` may be a `JSExport`, by the type of its
    /// initializer: only such a constant is evaluated.
    fn may_be_export(&self, v: VariableId) -> bool {
        let variable = self.program.variable(v);
        // The constants of the SDK (`override`) are of other classes.
        if !variable.const_ || self.program.library(variable.library).is_sdk {
            return false;
        }
        let (unit, list, index) = match variable.node {
            VariableRef::TopLevel { unit, decl, index } => {
                match &self.program.unit(unit).ast.decl(decl).kind {
                    ast::DeclKind::Variables(list) => (unit, list, index),
                    _ => return false,
                }
            }
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &self.program.unit(unit).ast.member(member).kind {
                ast::MemberKind::Field(list) => (unit, list, index),
                _ => return false,
            },
            _ => return false,
        };
        let initializer = list.variables[index].initializer;
        let typed = self.bodies.units.get(unit.0 as usize);
        match initializer.and_then(|e| typed?.get_type(e)) {
            Some(t) => match self.table.get(t) {
                // A value of the class of a constant read through a wider type.
                Type::Interface { class, .. } => self.is_export(*class) || self.is_object(*class),
                _ => true,
            },
            None => true,
        }
    }

    /// The name that the annotation `mark` gives, empty without one; `None` when its
    /// value is not a `JSExport`. The SDK takes the text before the first comma.
    fn name(&self, engine: &mut Engine<'_>, unit: UnitId, mark: Mark<'_>) -> Option<String> {
        let value = match mark {
            Mark::Call(a) => engine.evaluate_annotation(unit, a),
            Mark::Constant(v) => engine.variable_value(v)?.value().cloned(),
        }?;
        let Type::Interface { class, .. } = engine.table.get(value.ty) else {
            return None;
        };
        if !self.is_export(*class) {
            return None;
        }
        let InstanceState::Generic { fields, .. } = &value.state else {
            return Some(String::new());
        };
        let name = fields.iter().find_map(|(field, value)| {
            matches!(field, Field::MemberName(n) if self.interner.resolve(*n) == "name")
                .then(|| value.as_text())?
        });
        let name = name.map_or_else(String::new, |text| String::from_utf16_lossy(text));
        Some(name.split(',').next().unwrap_or_default().to_string())
    }
}
