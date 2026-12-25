//! The compile-time errors of the VM's front end for classes marked with
//! `@pragma('vm:deeply-immutable')`, whose instances isolates share without a
//! copy: `DeeplyImmutableValidator` of the SDK 3.6.2, which `dart run` and
//! `dart compile exe` run. The analyzer and dart2js do not have them.

use dartforge_analysis::rejection::CompileError;
use dartforge_elements::model::{ClassId, ClassKind, Program, UnitId, VariableRef};
use dartforge_frontend::ast::{DeclKind, MemberKind, Name};
use dartforge_intern::Interner;
use dartforge_types::{Type, TypeId, TypeTable, resolve::OutlineTypes};
use std::collections::HashSet;

const SUBTYPE: &str = "Subtypes of deeply immutable classes must be deeply immutable.";
const SUPERTYPE: &str = "The super type of deeply immutable classes must be deeply immutable.";
const FINAL_OR_SEALED: &str = "Deeply immutable classes must be final or sealed.";
const FIELD_MODIFIERS: &str =
    "Deeply immutable classes must only have final non-late instance fields.";
const FIELD_TYPE: &str = "Deeply immutable classes must only have deeply immutable instance \
     fields. Deeply immutable types include 'int', 'double', 'bool', 'String', 'Pointer', \
     'Float32x4', 'Float64x2', 'Int32x4', and classes annotated with \
     `@pragma('vm:deeply-immutable')`.";

/// The classes of the SDK that have the annotation in the VM.
const SDK_CLASSES: &[(&str, &[&str])] = &[
    (
        "dart:core",
        &["Null", "String", "bool", "double", "int", "num"],
    ),
    ("dart:ffi", &["Pointer"]),
    ("dart:typed_data", &["Float32x4", "Float64x2", "Int32x4"]),
];

struct Validator<'a> {
    program: &'a Program,
    names: &'a Interner,
    table: &'a TypeTable,
    outline: &'a OutlineTypes,
    marked: HashSet<ClassId>,
}

/// The errors of the program's own classes, in the order of their declarations.
///
/// `annotations` are the annotations of the pragma, by unit and offset
/// (`WeakReferences::deeply_immutable`). Without one there is nothing to
/// check: the marked classes of the SDK have no subclasses in a program.
pub(crate) fn errors(
    program: &Program,
    names: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    annotations: &[(UnitId, usize)],
) -> Vec<CompileError> {
    if annotations.is_empty() {
        return Vec::new();
    }
    let marked = (0..program.classes.len())
        .map(|i| ClassId(i as u32))
        .filter(|&c| {
            program.class(c).decl.is_some_and(|d| {
                (program.unit(d.unit).ast.decl(d.decl).metadata.iter())
                    .any(|m| annotations.contains(&(d.unit, m.span.start)))
            })
        })
        .collect();
    let v = Validator {
        program,
        names,
        table,
        outline,
        marked,
    };
    let mut found = Vec::new();
    for (i, class) in program.classes.iter().enumerate() {
        if !program.library(class.library).is_sdk {
            v.class(ClassId(i as u32), &mut found);
        }
    }
    found
}

impl Validator<'_> {
    fn is_marked(&self, c: ClassId) -> bool {
        let class = self.program.class(c);
        let library = self.program.library(class.library);
        if !library.is_sdk {
            return self.marked.contains(&c);
        }
        let name = self.names.resolve(class.name);
        SDK_CLASSES
            .iter()
            .any(|(uri, classes)| *uri == library.uri && classes.contains(&name))
    }

    /// Nullability does not matter, and a type variable is its bound.
    fn is_immutable_type(&self, ty: TypeId) -> bool {
        let mut ty = ty;
        for _ in 0..64 {
            match self.table.get(ty) {
                Type::Null => return true,
                Type::Interface { class, .. } => return self.is_marked(*class),
                Type::TypeParameter { param, .. } => ty = self.table.param(*param).bound,
                _ => return false,
            }
        }
        false
    }

    fn class(&self, id: ClassId, found: &mut Vec<CompileError>) {
        let class = self.program.class(id);
        let Some(decl) = class.decl else { return };
        let unit = self.program.unit(decl.unit);
        let (name, final_or_sealed) = match &unit.ast.decl(decl.decl).kind {
            DeclKind::Class(c) => (c.name, c.modifiers.final_ || c.modifiers.sealed),
            DeclKind::Mixin(m) => (m.name, false),
            DeclKind::Enum(e) => (e.name, false),
            _ => return,
        };
        let mut report = |name: Name, message: &str| {
            let error = CompileError::in_source(
                &self.program.unit_path(decl.unit),
                &unit.source,
                name.span.start,
                message,
                None,
            );
            if !found.contains(&error) {
                found.push(error);
            }
        };
        let is_marked = |c: &ClassId| self.is_marked(*c);

        // The front end gives each mixin of a `with` a class of its own between
        // the superclass and the class, and `mixin M on A, B` one that
        // implements both. Those classes have no annotation. The last mixin of
        // `class C = S with M;` is applied by `C` itself.
        let mut generated = 0;
        let mut own = class.interface_classes.clone();
        let superclass = if class.kind == ClassKind::Mixin {
            if let [one] = class.on_classes[..] {
                Some(one)
            } else {
                generated = class.on_classes.len();
                if class.on_classes.iter().any(is_marked) {
                    report(name, SUBTYPE);
                }
                None
            }
        } else {
            let mut mixins = &class.mixin_classes[..];
            if class.kind == ClassKind::MixinApplication
                && let Some((last, before)) = mixins.split_last()
            {
                own.push(*last);
                mixins = before;
            }
            generated = mixins.len();
            if generated > 0
                && (mixins.iter().any(is_marked)
                    || class.supertype_class.as_ref().is_some_and(is_marked))
            {
                report(name, SUBTYPE);
            }
            class.supertype_class
        };
        let superclass = superclass.filter(|_| generated == 0);

        if !self.marked.contains(&id) {
            if superclass.iter().chain(&own).any(is_marked) {
                report(name, SUBTYPE);
            }
            return;
        }
        let object = superclass.is_none_or(|s| self.program.class(s).supertype_class.is_none());
        // The superclass of an enum is the SDK's `_Enum`.
        if generated > 0
            || class.kind == ClassKind::Enum
            || !object && !superclass.as_ref().is_some_and(is_marked)
        {
            report(name, SUPERTYPE);
        }
        if !final_or_sealed {
            report(name, FINAL_OR_SEALED);
        }
        for &field in &class.fields {
            let variable = &self.program.variables[field.0 as usize];
            let VariableRef::Field { member, index, .. } = variable.node else {
                continue;
            };
            let MemberKind::Field(list) = &unit.ast.member(member).kind else {
                continue;
            };
            // An abstract or external field is a getter and a setter.
            if list.static_ || list.abstract_ || list.external {
                continue;
            }
            let name = list.variables[index].name;
            let data = &self.outline.variables[field.0 as usize];
            if !(data.inferred.or(data.declared_type)).is_some_and(|t| self.is_immutable_type(t)) {
                report(name, FIELD_TYPE);
            }
            if !list.final_ || list.late {
                report(name, FIELD_MODIFIERS);
            }
        }
    }
}
