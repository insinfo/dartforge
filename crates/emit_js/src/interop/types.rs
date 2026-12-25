//! Which types interop takes (`ExtensionIndex` and `_isAllowedExternalType`).

use super::{Check, ClassId, Type, TypeId};
use dartforge_types::TypeParamId;

/// The "core" interop type an extension type wraps, or a class is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Core {
    /// An extension type `JS…` of `dart:js_interop`.
    Js(ClassId),
    /// A `@staticInterop` class or a `@Native` one of the SDK.
    Class,
}

/// A chain of bounds or of representation types longer than this is a cycle,
/// which has its own error.
const DEPTH: usize = 64;

impl Check<'_> {
    pub(super) fn representation(&self, id: ClassId) -> Option<TypeId> {
        let v = self.eval.program.class(id).representation?;
        self.eval.outline.variables[v.0 as usize].declared_type
    }

    /// `getCoreInteropType`, or `None`.
    pub(super) fn core_type(&mut self, ty: TypeId) -> Option<Core> {
        match self.eval.table.get(ty) {
            &Type::ExtensionType { decl, .. } => self.core_extension_type(decl),
            &Type::Interface { class, .. } => {
                let m = self.class_marks(class);
                (m.static_interop || m.native).then_some(Core::Class)
            }
            _ => None,
        }
    }

    pub(super) fn core_extension_type(&mut self, decl: ClassId) -> Option<Core> {
        if let Some(&core) = self.core_types.get(&decl) {
            return core;
        }
        self.core_types.insert(decl, None);
        let core = if self.in_js_interop(decl) && self.name(decl).starts_with("JS") {
            Some(Core::Js(decl))
        } else {
            // The representation type as declared, without the arguments.
            let rep = self.representation(decl)?;
            self.core_type(rep)
        };
        self.core_types.insert(decl, core);
        core
    }

    fn in_js_interop(&self, c: ClassId) -> bool {
        let p = self.eval.program;
        p.library(p.class(c).library).uri == "dart:js_interop"
    }

    /// `nonTypeVariableBound`.
    pub(super) fn bound(&self, mut param: TypeParamId) -> TypeId {
        let mut bound = self.eval.table.param(param).bound;
        for _ in 0..DEPTH {
            let &Type::TypeParameter { param: next, .. } = self.eval.table.get(bound) else {
                break;
            };
            param = next;
            bound = self.eval.table.param(param).bound;
        }
        bound
    }

    /// `isExternalDartReferenceType`.
    fn is_reference(&self, mut ty: TypeId) -> bool {
        for _ in 0..DEPTH {
            ty = match self.eval.table.get(ty) {
                &Type::TypeParameter { param, .. } => self.bound(param),
                &Type::ExtensionType { decl, .. } => {
                    if self.in_js_interop(decl) && self.name(decl) == "ExternalDartReference" {
                        return true;
                    }
                    let Some(rep) = self.representation(decl) else {
                        return false;
                    };
                    rep
                }
                _ => return false,
            };
        }
        false
    }

    /// `_isAllowedExternalType`. A type with an error of its own is allowed:
    /// that error is the one to report.
    pub(super) fn allowed(&mut self, ty: TypeId) -> bool {
        if let Some(&a) = self.allowed.get(&ty) {
            return a;
        }
        let a = self.eval.table.contains_invalid(ty) || self.compute_allowed(ty);
        self.allowed.insert(ty, a);
        a
    }

    fn compute_allowed(&mut self, ty: TypeId) -> bool {
        match *self.eval.table.get(ty) {
            // `Never?` is `Null` here; the official check refuses it.
            Type::Void | Type::Null => return true,
            Type::TypeParameter { param, .. } => {
                let bound = self.bound(param);
                return self.core_type(bound).is_some() || self.is_reference(bound);
            }
            _ => {}
        }
        if self.core_type(ty).is_some() || self.is_reference(ty) {
            return true;
        }
        match *self.eval.table.get(ty) {
            Type::Interface { class, .. } => {
                Some(self.eval.program.class(class).library) == self.eval.program.core
                    && matches!(
                        self.name(class),
                        "bool" | "num" | "double" | "int" | "String"
                    )
            }
            Type::ExtensionType { .. } => {
                let erased = self.eval.erase(ty);
                erased != ty && self.allowed(erased)
            }
            _ => false,
        }
    }
}
