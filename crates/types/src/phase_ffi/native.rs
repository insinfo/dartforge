//! What the front end of the VM says of a declaration with `@Native`
//! (`pkg/vm/lib/modular/transformations/ffi/native.dart` and the conversions between
//! the types of C and of Dart in `common.dart`, SDK 3.14.5).
//!
//! Kernel knows a function, a getter and a setter. An `external` variable is a getter
//! and, when it is not final, a setter; an instance member of an extension or of an
//! extension type is a function that takes the receiver first. A native type that is a
//! function makes any of them a call; another one makes an accessor stand for data.
//!
//! Up to 3.6 the front end compares the types without their `?`, a `Handle` is an
//! `Object` and the native type of a function is not inferred.

use super::*;
use crate::annotations::written_element;
use crate::js_annotations::has_member;

/// A declaration whose annotations count.
pub(super) struct Annotated<'a> {
    of: Of,
    pub(super) unit: UnitId,
    name: ast::Name,
    metadata: &'a [ast::Annotation],
    /// It is `external` in Kernel. A field of a compound is not: the front end has
    /// already given it a body.
    external: bool,
}

#[derive(Clone, Copy)]
enum Of {
    Function(FunctionElementId),
    Variable(VariableId),
}

/// A function, a getter or a setter of Kernel.
struct Procedure {
    /// Of an accessor, the type of what it reads or writes.
    data: Option<TypeId>,
    /// The type of the function, with the receiver first.
    dart: TypeId,
    /// It is a member of an object: Kernel does not have the receiver as a parameter.
    of_object: bool,
}

/// Where a native type is, for the types that only some places take.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Data,
    Argument,
    Result,
    /// Inside an `Array`.
    Element,
}

impl Of {
    /// The class or extension of the declaration, and whether it is static there.
    fn owner(self, program: &Program) -> (Option<Element>, bool) {
        let (class, extension, static_) = match self {
            Of::Function(f) => {
                let f = program.function(f);
                (f.class, f.extension, f.static_)
            }
            Of::Variable(v) => {
                let v = program.variable(v);
                (v.class, v.extension, v.static_)
            }
        };
        let owner = (class.map(Element::Class)).or(extension.map(Element::Extension));
        (owner, static_)
    }
}

/// The name and the annotations of the variable `v` in its unit.
fn written_variable(program: &Program, v: VariableId) -> Option<(ast::Name, &[ast::Annotation])> {
    match program.variable(v).node {
        VariableRef::TopLevel { unit, decl, index } => {
            let decl = program.unit(unit).ast.decl(decl);
            let DeclKind::Variables(list) = &decl.kind else {
                return None;
            };
            Some((list.variables.get(index)?.name, &decl.metadata[..]))
        }
        VariableRef::Field {
            unit,
            member,
            index,
        } => {
            let member = program.unit(unit).ast.member(member);
            let MemberKind::Field(list) = &member.kind else {
                return None;
            };
            Some((list.variables.get(index)?.name, &member.metadata[..]))
        }
        VariableRef::EnumConstant { unit, decl, index } => {
            let DeclKind::Enum(e) = &program.unit(unit).ast.decl(decl).kind else {
                return None;
            };
            let constant = e.constants.get(index)?;
            Some((constant.name, &constant.metadata[..]))
        }
        VariableRef::Representation { .. } | VariableRef::None => None,
    }
}

/// The declarations of `libraries` whose annotations count: the `external` ones, and
/// the others that may have a `@Native`, which is an error.
pub(super) fn annotated<'a>(
    program: &'a Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    libraries: &[LibraryId],
) -> Vec<Annotated<'a>> {
    let libraries: HashSet<LibraryId> = libraries.iter().copied().collect();
    // The annotated functions, by node: their elements have no link to the metadata.
    let mut functions: HashMap<(UnitId, ast::FunctionId), &[ast::Annotation]> = HashMap::new();
    for (i, unit) in program.units.iter().enumerate() {
        if !libraries.contains(&unit.library) {
            continue;
        }
        let id = UnitId(i as u32);
        for d in unit.ast.decls.iter().filter(|d| !d.metadata.is_empty()) {
            if let DeclKind::Function(f) = d.kind {
                functions.insert((id, f), &d.metadata[..]);
            }
        }
        for m in unit.ast.members.iter().filter(|m| !m.metadata.is_empty()) {
            if let MemberKind::Method(f) = m.kind {
                functions.insert((id, f), &m.metadata[..]);
            }
        }
    }
    let mut all = Vec::new();
    for (i, f) in program.functions.iter().enumerate() {
        if let FunctionRef::Function { unit, function } = f.node
            && f.variable.is_none()
            && let Some(&metadata) = functions.get(&(unit, function))
            && let Some(name) = program.unit(unit).ast.function(function).name
        {
            all.push(Annotated {
                of: Of::Function(FunctionElementId(i as u32)),
                unit,
                name,
                metadata,
                external: f.external,
            });
        }
    }
    for (i, v) in program.variables.iter().enumerate() {
        let id = VariableId(i as u32);
        if libraries.contains(&v.library)
            && let Some(unit) = v.node.unit()
            && let Some((name, metadata)) = written_variable(program, id)
            && !metadata.is_empty()
        {
            all.push(Annotated {
                of: Of::Variable(id),
                unit,
                name,
                metadata,
                external: v.external,
            });
        }
    }

    let may_be_native = |class: ClassId| {
        let class = program.class(class);
        class.kind == ClassKind::ExtensionType
            || interner.resolve(class.name) == "Native"
                && program.library(class.library).uri == "dart:ffi"
    };
    // A wider type, or none, may hide the class of the value. The SDK has no such
    // constant: `override` is an `Object`, and is on many declarations.
    let may_hold_one = |v: VariableId| {
        if program.library(program.variable(v).library).is_sdk {
            return false;
        }
        let types = &outline.variables[v.0 as usize];
        match (types.inferred.or(types.declared_type)).map(|t| table.get(t)) {
            Some(Type::Interface { class, .. }) => {
                Some(*class) == core.object_class || may_be_native(*class)
            }
            Some(Type::Record { .. } | Type::Function { .. } | Type::Null) => false,
            _ => true,
        }
    };
    let of_compound = |owner: Option<Element>| {
        let Some(Element::Class(c)) = owner else {
            return false;
        };
        program.class(c).supertype_class.is_some_and(|s| {
            let s = program.class(s);
            program.library(s.library).uri == "dart:ffi"
                && matches!(interner.resolve(s.name), "Struct" | "Union")
        })
    };
    all.retain_mut(|a| {
        let (owner, static_) = a.of.owner(program);
        a.external &= static_ || !of_compound(owner);
        a.external
            || a.metadata.iter().any(|m| {
                let name = m.name.first().map(|n| n.sym);
                if owner.is_some_and(|o| has_member(program, o, name)) {
                    return true;
                }
                match written_element(program, a.unit, m) {
                    Some(Element::Class(c)) if m.arguments.is_some() => may_be_native(c),
                    Some(Element::Variable(v)) => may_hold_one(v),
                    Some(Element::Function(f)) => {
                        program.function(f).variable.is_some_and(may_hold_one)
                    }
                    _ => true,
                }
            })
    });
    all
}

impl<'a> V<'a> {
    /// The `@Native` of the declaration `of`, with the other annotations of an
    /// `external` one.
    pub(super) fn native_layout(&mut self, declared: Annotated<'a>, found: &mut LayoutAnnotations) {
        let Annotated {
            of,
            unit,
            name,
            metadata,
            external,
        } = declared;
        let values = if external {
            self.layout_values(metadata, found)
        } else {
            Vec::new()
        };
        let mut natives = Vec::new();
        for m in metadata {
            let value = if external {
                found.values.get(&(unit, m.span.start)).cloned()
            } else {
                let value = self.engine().evaluate_annotation(unit, m);
                value.and_then(|v| self.layout_value(&v).ok().flatten())
            };
            natives.extend(value.and_then(|v| v.native).map(|native| (m, native)));
        }
        let message = match &natives[..] {
            [] => return,
            [_] if external => None,
            [_] => Some("Native functions and fields must be marked external."),
            _ => Some("Native functions and fields must not have more than @Native annotation."),
        };
        if let Some(message) = message {
            let error = (unit, name.span, message.to_string());
            return found.errors.push(error);
        }
        let (m, native) = &natives[0];
        // A constant is at its last name, and the call of a constructor at the first.
        let place = match m.arguments {
            Some(_) => m.name.first(),
            None => m.name.last(),
        };
        let place = place.map_or(m.span, |n| n.span);
        // The getter and the setter of a variable may say the same.
        let before = found.errors.len();
        for procedure in self.procedures(of) {
            let errors = &mut Vec::new();
            let inferred =
                self.native_procedure(&procedure, native, &values, (place, name), errors);
            for (at, message) in errors.drain(..) {
                let error = (unit, at, message);
                if !found.errors[before..].contains(&error) {
                    found.errors.push(error);
                }
            }
            if let Some(t) = inferred
                && let Some(value) = found.values.get_mut(&(unit, m.span.start))
                && let Some(native) = &mut value.native
            {
                native.native_type = t;
            }
        }
    }

    /// The declaration `of` as Kernel has it.
    fn procedures(&mut self, of: Of) -> Vec<Procedure> {
        let void = self.core.void_;
        // The data of each one and its parameters, without the receiver, and result.
        let list = match of {
            Of::Function(f) => {
                let element = self.program.function(f);
                let types = &self.outline.functions[f.0 as usize];
                let (data, result) = match element.kind {
                    FunctionKind::Getter => (Some(types.return_type), types.return_type),
                    FunctionKind::Setter => (types.parameters.first().map(|p| p.ty), void),
                    _ => (None, types.return_type),
                };
                let signature = self.ty(types.signature);
                vec![(data, signature, result)]
            }
            Of::Variable(v) => {
                let variable = self.program.variable(v);
                let t = self.variable_type(v);
                let accessor = |parameter: Option<TypeId>| Type::Function {
                    type_params: Box::new([]),
                    ret: void,
                    positional: parameter.into_iter().collect(),
                    optional: Box::new([]),
                    named: Box::new([]),
                    nullable: false,
                };
                let mut list = vec![(Some(t), accessor(None), t)];
                if !variable.final_ {
                    list.push((Some(t), accessor(Some(t)), void));
                }
                list
            }
        };
        let (owner, static_) = of.owner(self.program);
        let owner = owner.filter(|_| !static_);
        let receiver = owner.map(|o| self.receiver_type(o, matches!(of, Of::Variable(_))));
        // A member of an object, and not of an extension or of an extension type.
        let of_object = match owner {
            Some(Element::Class(c)) => self.program.class(c).kind != ClassKind::ExtensionType,
            _ => false,
        };
        let mut procedures = Vec::new();
        for (data, signature, ret) in list {
            let Type::Function {
                type_params,
                positional,
                optional,
                named,
                ..
            } = signature
            else {
                continue;
            };
            let positional = receiver.into_iter().chain(positional.iter().copied());
            let dart = Type::Function {
                type_params,
                ret,
                positional: positional.collect(),
                optional,
                named,
                nullable: false,
            };
            procedures.push(Procedure {
                data: data.filter(|_| receiver.is_none() || of_object),
                dart: self.table().intern(dart),
                of_object,
            });
        }
        procedures
    }

    /// The type of `this` in a member of the class or extension `owner`. In the accessors
    /// of a `variable` of an extension type it is the declared type of the representation,
    /// and not the extension type as in its methods and getters.
    fn receiver_type(&mut self, owner: Element, variable: bool) -> TypeId {
        let outline = self.outline;
        let class = match owner {
            Element::Extension(x) => return outline.extensions[x.0 as usize].on,
            Element::Class(c) => c,
            _ => return self.core.dynamic_,
        };
        if variable && let Some(v) = self.program.class(class).representation {
            return self.variable_type(v);
        }
        let parameters = &outline.classes[class.0 as usize].type_params;
        let args = (parameters.iter())
            .map(|&param| {
                self.table().intern(Type::TypeParameter {
                    param,
                    nullable: false,
                })
            })
            .collect();
        let t = match self.program.class(class).kind {
            ClassKind::ExtensionType => Type::ExtensionType {
                decl: class,
                args,
                nullable: false,
            },
            _ => Type::Interface {
                class,
                args,
                nullable: false,
            },
        };
        self.table().intern(t)
    }

    /// Checks `p` against its annotation, which is at `place`. Gives the native type
    /// that the declaration implies when the annotation has none.
    fn native_procedure(
        &mut self,
        p: &Procedure,
        annotation: &NativeAnnotation,
        values: &[LayoutAnnotation],
        (place, name): (Span, ast::Name),
        errors: &mut Vec<(Span, String)>,
    ) -> Option<TypeId> {
        let mut native = annotation.native_type;
        let inferred = matches!(self.ty(native), Type::Dynamic);
        if let Some(data) = p.data
            && !matches!(self.ty(native), Type::Function { .. })
        {
            if p.of_object {
                errors.push((name.span, "Native fields must be static.".to_string()));
            }
            if inferred {
                let Some(t) = self.native_of(data, false) else {
                    let message = "The native type of this field could not be inferred and must \
                                   be specified in the annotation.";
                    errors.push((name.span, message.to_string()));
                    return None;
                };
                native = t;
            }
            return self
                .native_data_type(native, data, values, name, errors)
                .then_some(native);
        }
        if inferred && self.has_variable_dimension() {
            let t = self.native_signature_of(p.dart, usize::from(p.of_object));
            let Some(t) = t.filter(|t| self.dart_signature(*t, Place::Result).is_some()) else {
                let message = "The native type of this function couldn't be inferred so it must \
                               be specified in the annotation.";
                errors.push((name.span, message.to_string()));
                return None;
            };
            native = t;
        }
        if !matches!(self.ty(native), Type::Function { .. }) {
            errors.push((name.span, self.no_native_type(native)));
            return None;
        }
        self.native_signature_fits(native, p, annotation.leaf, (place, name.span), errors);
        inferred.then_some(native)
    }

    /// `_validateOrInferNativeFieldType`: `native` is the type of data that a
    /// declaration of type `dart` may stand for.
    fn native_data_type(
        &mut self,
        native: TypeId,
        dart: TypeId,
        values: &[LayoutAnnotation],
        name: ast::Name,
        errors: &mut Vec<(Span, String)>,
    ) -> bool {
        let Some(expected) = self.dart_type(native, Place::Data) else {
            errors.push((name.span, self.no_native_type(native)));
            return false;
        };
        let result = |v: &Self, t: TypeId| match v.ty(t) {
            Type::Function { ret, .. } => Some(v.is_void(ret)),
            _ => None,
        };
        let same = result(self, expected).is_none_or(|void| result(self, dart) == Some(void));
        if !same || !self.fits(expected, dart) {
            errors.push((name.span, self.another_type(dart, expected, native)));
            return false;
        }
        if self.is_ffi_t(native, "Array") {
            let mut found = LayoutAnnotations::default();
            self.field_layout(name, native, values, false, &mut found);
            let fits = found.errors.is_empty();
            let layout = found.errors.into_iter();
            errors.extend(layout.map(|(_, at, message)| (at, message)));
            return fits;
        }
        if self.is_ffi_t(native, "Handle") || self.is_ffi_t(native, "NativeFunction") {
            let message = "Unsupported type for native fields. Native fields only support \
                           pointers, compounds and numeric types.";
            errors.push((name.span, message.to_string()));
            return false;
        }
        true
    }

    /// `checkFfiType`: the native function type `native` is one that `p` may call. What
    /// it has of its own is an error at `place`, and the rest at `name`.
    fn native_signature_fits(
        &mut self,
        native: TypeId,
        p: &Procedure,
        leaf: bool,
        (place, name): (Span, Span),
        errors: &mut Vec<(Span, String)>,
    ) {
        if self.dart_signature(native, Place::Result).is_none() {
            let function = self.ffi_type("NativeFunction", &[native]);
            return errors.push((place, self.no_native_type(function)));
        }
        let native = self.without_var_args(native);
        let expected = self.dart_signature(native, Place::Result);
        let (
            Type::Function {
                positional: of_c,
                ret: result_of_c,
                ..
            },
            Type::Function {
                ret,
                positional,
                optional,
                ..
            },
            Some(expected),
        ) = (self.ty(native), self.ty(p.dart), expected)
        else {
            return;
        };
        // The parameters with a name are not part of the call.
        let mut parameters = positional.to_vec();
        parameters.extend_from_slice(&optional);
        let count = parameters.len();
        if count != of_c.len() {
            let mut message = format!(
                "Unexpected number of Native annotation parameters. Expected {count} but has {}.",
                of_c.len()
            );
            if p.of_object {
                message += " Native instance method annotation must have receiver as first \
                            argument.";
            }
            return errors.push((place, message));
        }

        // An object with a native field goes to a pointer as the value of that field.
        let of_void = self.ffi_type("Void", &[]);
        let pointer = self.ffi_type("Pointer", &[of_void]);
        let mut only_wrappers = true;
        for (dart, &c) in parameters.iter_mut().zip(of_c.iter()) {
            if !matches!(self.ty(*dart), Type::Interface { .. }) || !self.fits(c, pointer) {
                continue;
            }
            if self.is_native_wrapper(*dart) {
                *dart = pointer;
            } else if !self.fits(*dart, pointer) {
                only_wrappers = false;
            }
        }
        if !only_wrappers {
            let message = "Only classes extending NativeFieldWrapperClass1 can be passed as \
                           Pointer.";
            return errors.push((place, message.to_string()));
        }
        let of_handle = self.is_ffi_t(result_of_c, "Handle");
        let result = match self.ty(ret) {
            Type::Void => ret,
            t if of_handle && (t.is_declared_nullable() || matches!(t, Type::Dynamic)) => {
                self.core.object_nullable
            }
            _ if of_handle => self.core.object,
            _ => ret,
        };

        let Type::Function {
            positional: expected_parameters,
            ret: expected_result,
            ..
        } = self.ty(expected)
        else {
            return;
        };
        let fits = self.is_void(result) == self.is_void(expected_result)
            && self.fits(expected_result, result)
            && (parameters.iter().zip(expected_parameters.iter()))
                .all(|(&dart, &c)| self.fits(dart, c));
        if !fits {
            let dart = self.table().intern(Type::Function {
                type_params: Box::new([]),
                ret: result,
                positional: parameters.into(),
                optional: Box::new([]),
                named: Box::new([]),
                nullable: false,
            });
            let function = self.ffi_type("NativeFunction", &[native]);
            return errors.push((name, self.another_type(dart, expected, function)));
        }
        if leaf && of_handle {
            let message = "FFI leaf call must not have Handle return type.";
            errors.push((name, message.to_string()));
        }
        if leaf && of_c.iter().any(|t| self.is_ffi_t(*t, "Handle")) {
            let message = "FFI leaf call must not have Handle argument types.";
            errors.push((name, message.to_string()));
        }
    }

    /// The class of `t` extends `NativeFieldWrapperClass1` of `dart:nativewrappers`. In
    /// Kernel the one type of the `on` of a mixin is its superclass, and two are none.
    fn is_native_wrapper(&self, t: TypeId) -> bool {
        let mut class = self.class_of_type(t);
        // The length of a chain without a cycle, which is an error reported elsewhere.
        for _ in 0..=self.program.classes.len() {
            let Some(c) = class else { return false };
            let c = self.program.class(c);
            if self.name(c.name) == "NativeFieldWrapperClass1"
                && self.program.library(c.library).uri == "dart:nativewrappers"
            {
                return true;
            }
            class = match c.on_classes[..] {
                [] => c.supertype_class,
                [one] => Some(one),
                _ => None,
            };
        }
        false
    }

    /// `convertNativeTypeToDartType`: the type of Dart of the native type `t`, or `None`
    /// when it is not one that `place` takes.
    fn dart_type(&mut self, t: TypeId, place: Place) -> Option<TypeId> {
        let class = match self.ty(t) {
            Type::Interface { class, .. } => class,
            _ => return None,
        };
        if self.ffi_class(class, "Array") {
            let element = *self.arguments_of_type(t).first()?;
            return (matches!(place, Place::Data | Place::Element)
                && self.dart_type(element, Place::Element).is_some())
            .then_some(t);
        }
        if self.abi_subtype(t) {
            return Some(self.core.int);
        }
        if self.compound_subtype(t) {
            return Some(t);
        }
        if !self.of_ffi(class) {
            return None;
        }
        let name = self.name(self.program.class(class).name);
        match name {
            "Pointer" => Some(t),
            _ if FIXED_INTEGERS.contains(&name) => Some(self.core.int),
            "Float" | "Double" => Some(self.core.double),
            "Bool" => Some(self.core.bool_),
            "Void" if place == Place::Result => Some(self.core.void_),
            "Handle" if place == Place::Element => None,
            "Handle" if !self.has_variable_dimension() => Some(self.core.object),
            "Handle" if place == Place::Argument => Some(self.core.object_nullable),
            "Handle" => Some(self.core.never),
            "NativeFunction" => {
                let function = *self.arguments_of_type(t).first()?;
                self.dart_signature(function, place)
            }
            _ => None,
        }
    }

    /// The function type of Dart of the native function type `t`, in `place`.
    fn dart_signature(&mut self, t: TypeId, place: Place) -> Option<TypeId> {
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } = self.ty(t)
        else {
            return None;
        };
        if !type_params.is_empty() || !optional.is_empty() || !named.is_empty() {
            return None;
        }
        // What an argument takes it gives: a `Handle` there is the other way around.
        let inside = place == Place::Argument;
        let (argument, result) = match inside {
            true => (Place::Data, Place::Argument),
            false => (Place::Argument, Place::Result),
        };
        let void = self.is_ffi_t(ret, "Void");
        let ret = match void {
            true => self.core.void_,
            false => self.dart_type(ret, result)?,
        };
        let mut parameters = Vec::new();
        for t in self.flatten(&positional) {
            if self.is_ffi_t(t, "Array") {
                return None;
            }
            parameters.push(self.dart_type(t, argument)?);
        }
        Some(self.table().intern(Type::Function {
            type_params,
            ret,
            positional: parameters.into(),
            optional,
            named,
            nullable: false,
        }))
    }

    /// `convertDartTypeToNativeType`: the only native type that `t` may have.
    fn native_of(&mut self, t: TypeId, result: bool) -> Option<TypeId> {
        if result && self.is_void(t) {
            return Some(self.ffi_type("Void", &[]));
        }
        let nullable = self.ty(t).is_declared_nullable() && self.has_variable_dimension();
        let one = self.is_ffi_t(t, "Array") || self.is_ffi_t(t, "Pointer");
        (!nullable && (one || self.compound_subtype(t))).then_some(t)
    }

    /// [`Self::native_of`] of the function type `t` without its first `skip` parameters.
    fn native_signature_of(&mut self, t: TypeId, skip: usize) -> Option<TypeId> {
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } = self.ty(t)
        else {
            return None;
        };
        if !type_params.is_empty() || !optional.is_empty() || !named.is_empty() {
            return None;
        }
        let ret = self.native_of(ret, true)?;
        let parameters = positional.get(skip..)?.iter();
        let positional = parameters
            .map(|&t| self.native_of(t, false))
            .collect::<Option<_>>()?;
        Some(self.table().intern(Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable: false,
        }))
    }

    /// `flattenVarargs` of the function type `t`.
    fn without_var_args(&mut self, t: TypeId) -> TypeId {
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable,
        } = self.ty(t)
        else {
            return t;
        };
        let positional = self.flatten(&positional).into();
        self.table().intern(Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable,
        })
    }

    /// `a` is a subtype of `b`, without looking at `?` up to 3.6.
    fn fits(&mut self, a: TypeId, b: TypeId) -> bool {
        if self.has_variable_dimension() {
            return self.sub(a, b);
        }
        let (a, b) = (self.ignoring_null(a), self.ignoring_null(b));
        self.sub(a, b)
    }

    /// The type that all the types that differ from `t` by `?` have in common here.
    fn ignoring_null(&mut self, t: TypeId) -> TypeId {
        match self.is_core(t, self.core.object_class) {
            true => self.core.object_nullable,
            false => crate::ops::non_nullable(t, self.table()),
        }
    }

    /// The type `name<args>` of `dart:ffi`.
    fn ffi_type(&mut self, name: &str, args: &[TypeId]) -> TypeId {
        let Some(class) = self.ffi_class_by_name(name) else {
            return self.core.dynamic_;
        };
        self.table().intern(Type::Interface {
            class,
            args: args.into(),
            nullable: false,
        })
    }

    fn type_text(&self, t: TypeId) -> String {
        let later = self.has_variable_dimension();
        self.table_ref()
            .format_in_cfe_message(t, self.interner, self.program, later)
    }

    fn no_native_type(&self, t: TypeId) -> String {
        format!(
            "Expected type '{}' to be a valid and instantiated subtype of 'NativeType'.",
            self.type_text(t)
        )
    }

    fn another_type(&self, dart: TypeId, expected: TypeId, native: TypeId) -> String {
        format!(
            "Expected type '{}' to be '{}', which is the Dart type corresponding to '{}'.",
            self.type_text(dart),
            self.type_text(expected),
            self.type_text(native)
        )
    }
}
