//! The rules on uses: tear-offs of external members, constructors that do not
//! exist, `toJS`, `isA` and the functions that wrap a Dart object. They hold in
//! code that nobody reaches too.

use super::exports::Status;
use super::types::Core;
use super::{
    Check, ClassKind, Element, ExprKind, FunctionElementId, FunctionKind, FunctionRef, MemberKind,
    ParameterKind, Span, Type, TypeId, UnitId, ast,
};
use dartforge_types::{MemberRef, Resolved};

const SYNTHETIC: &str = "Synthetic constructors on `@staticInterop` classes can not be used.";

fn function(r: &Resolved) -> Option<FunctionElementId> {
    match r {
        Resolved::Element(Element::Function(f))
        | Resolved::Constructor(f)
        | Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }
        | Resolved::ExtensionMember { member: f, .. } => Some(*f),
        _ => None,
    }
}

impl Check<'_> {
    pub(super) fn uses(&mut self, u: UnitId) {
        let Some(body) = self.eval.body.units.get(u.0 as usize) else {
            return;
        };
        let p = self.eval.program;
        let ast = self.eval.ast(u);
        let mut calls: Option<Vec<Option<&ast::Arguments>>> = None;
        for (e, r) in body.resolved_targets() {
            let Some(id) = function(r) else { continue };
            let f = p.function(id);
            let lib = p.library(f.library);
            if f.kind == FunctionKind::SyntheticConstructor {
                self.synthetic_constructor(u, e, id);
                continue;
            }
            let interop = lib.is_sdk
                && matches!(
                    lib.uri.as_str(),
                    "dart:js_interop" | "dart:js_util" | "dart:js_interop_unsafe"
                );
            // Nearly every target stops here.
            if !(interop || f.external && !lib.is_sdk) {
                continue;
            }
            let (name, receiver) = match ast.expr(e).kind {
                ExprKind::Property { target, name, .. } => (name.span, Some(target)),
                ExprKind::Identifier(n) => (n.span, None),
                _ => continue,
            };
            let calls = calls.get_or_insert_with(|| {
                let mut calls = vec![None; ast.exprs.len()];
                for e in &ast.exprs {
                    if let ExprKind::Call { target, arguments } = &e.kind {
                        calls[target.0 as usize] = Some(arguments.as_ref());
                    }
                }
                calls
            });
            let call = calls[e.0 as usize];
            if interop {
                let public = p.function(p.public(id));
                let text = self.eval.interner.resolve(public.name);
                if let Some(arguments) = call {
                    self.interop_call(u, name, text, arguments);
                    continue;
                }
                match text {
                    // As in `tear_off`.
                    "isA" if receiver.is_some_and(|r| self.is_application(u, r)) => {}
                    "isA" => self.report(u, name, "'isA' can't be torn off."),
                    "toJS" if self.on_function(public.extension) => {
                        self.to_js(u, name, e, receiver);
                    }
                    _ => {}
                }
                // A patched function is not `external` to the official check.
                if !public.external || public.patched_by.is_some() || f.public_declaration.is_some()
                {
                    continue;
                }
            }
            if call.is_none() && f.external {
                self.tear_off(u, name, receiver, id);
            }
        }
    }

    /// The name of the class in `C`, `p.C` or `C<T>`, before `.new`.
    fn class_reference(&self, u: UnitId, e: ast::ExprId) -> Span {
        let expr = self.eval.ast(u).expr(e);
        match expr.kind {
            ExprKind::Identifier(n) => n.span,
            ExprKind::Property { target, name, .. } => {
                match self.eval.resolved(u, target) {
                    // `p.C`; in `C.named` the class is the target.
                    Some(Resolved::Element(Element::Class(_) | Element::Typedef(_))) => {
                        self.class_reference(u, target)
                    }
                    _ => name.span,
                }
            }
            ExprKind::TypeArguments { target, .. } => self.class_reference(u, target),
            _ => expr.span,
        }
    }

    fn synthetic_constructor(&mut self, u: UnitId, e: ast::ExprId, id: FunctionElementId) {
        let Some(c) = self.eval.program.function(id).class else {
            return;
        };
        if !self.class_marks(c).static_interop {
            return;
        }
        let ast = self.eval.ast(u);
        let span = match ast.expr(e).kind {
            ExprKind::InstanceCreation { ty, .. } => type_name(ast, ty),
            // The target of `S()` is the class.
            ExprKind::Call { target, .. } | ExprKind::Property { target, .. } => {
                self.class_reference(u, target)
            }
            _ => ast.expr(e).span,
        };
        self.report(u, span, SYNTHETIC);
    }

    /// `_checkDisallowedTearoff`.
    fn tear_off(
        &mut self,
        u: UnitId,
        name: Span,
        receiver: Option<ast::ExprId>,
        id: FunctionElementId,
    ) {
        let p = self.eval.program;
        let f = p.function(id);
        if !matches!(f.kind, FunctionKind::Function | FunctionKind::Constructor) {
            return;
        }
        let owner = if let Some(c) = f.class {
            if p.class(c).kind == ClassKind::ExtensionType {
                if self.core_extension_type(c).is_none() {
                    return;
                }
                "extension type interop"
            } else if self.class_marks(c).static_interop {
                "@staticInterop"
            } else {
                return;
            }
        } else if let Some(e) = f.extension {
            // 3.6.2 lets the tear-off of `E(x).m` pass; 3.14.5 refuses it.
            if receiver.is_some_and(|r| self.is_application(u, r)) || self.extension_on(e).is_none()
            {
                return;
            }
            "extension interop"
        } else if self.function_marks(id).dart_js || self.library_marks(f.library).dart_js {
            "top-level"
        } else {
            return;
        };
        let mut span = name;
        let mut text = self.eval.interner.resolve(f.name);
        if f.kind == FunctionKind::Constructor {
            if let Some(r) = receiver {
                span = self.class_reference(u, r);
            }
            if text.is_empty() {
                text = "new";
            }
        }
        self.report(
            u,
            span,
            format!("Tear-offs of external {owner} member '{text}' are disallowed."),
        );
    }

    /// `E(x)`, with `E` an extension.
    fn is_application(&self, u: UnitId, e: ast::ExprId) -> bool {
        let ast = self.eval.ast(u);
        let ExprKind::Call { target, .. } = ast.expr(e).kind else {
            return false;
        };
        // The name of an extension has no resolution of its own; what hides it
        // has one.
        if self.eval.resolved(u, target).is_some() {
            return false;
        }
        let p = self.eval.program;
        let binding = match ast.expr(target).kind {
            ExprKind::Identifier(n) => p.lookup_in_unit(u, n.sym),
            ExprKind::Property { target, name, .. } => match ast.expr(target).kind {
                ExprKind::Identifier(prefix) => p.lookup_prefixed_in_unit(u, prefix.sym, name.sym),
                _ => None,
            },
            _ => None,
        };
        matches!(binding.and_then(|b| b.getter), Some(Element::Extension(_)))
    }

    fn on_function(&self, e: Option<super::ExtensionId>) -> bool {
        let name = e.and_then(|e| self.eval.program.extension(e).name);
        name.is_some_and(|n| self.eval.interner.resolve(n) == "FunctionToJSExportedDartFunction")
    }

    /// `_checkFunctionToJSCall`.
    fn to_js(&mut self, u: UnitId, span: Span, e: ast::ExprId, receiver: Option<ast::ExprId>) {
        let ty = match receiver {
            Some(r) if self.is_application(u, r) => {
                let ExprKind::Call { arguments, .. } = &self.eval.ast(u).expr(r).kind else {
                    return;
                };
                let [arg] = &arguments.args[..] else { return };
                self.eval.the_static(u, arg.value)
            }
            Some(r) => self.eval.the_static(u, r),
            // `toJS` alone, in an extension.
            None => match self.enclosing_on(u, e) {
                Some(on) => on,
                None => return,
            },
        };
        if self.eval.table.contains_invalid(ty) {
            return;
        }
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } = self.eval.table.get(ty).clone()
        else {
            let ty = self.label(ty);
            self.report(u, span, format!("`Function.toJS` requires a statically known function type, but Type '{}' is not a precise function type, e.g., `void Function()`.", ty.trim_end_matches('?')));
            return;
        };
        if !type_params.is_empty() {
            self.report(
                u,
                span,
                "Functions converted via `toJS` cannot declare type parameters.",
            );
        }
        if !named.is_empty() {
            self.report(
                u,
                span,
                "Functions converted via `toJS` cannot declare named parameters.",
            );
        }
        let positional = [&positional[..], &optional[..]].concat();
        let names = self.eval.interner;
        let mut named: Vec<_> = (named.iter())
            .map(|&(n, t, required)| (names.resolve(n), t, required))
            .collect();
        if let Some(text) = self.refused_signature(ret, &positional, &mut named) {
            self.report(u, span, format!("Function converted via 'toJS' contains invalid types in its function signature: '{text}'."));
        }
    }

    /// The type of `this` at `e`, inside an extension.
    fn enclosing_on(&self, u: UnitId, e: ast::ExprId) -> Option<TypeId> {
        let ast = self.eval.ast(u);
        let at = ast.expr(e).span.start;
        let index = self.eval.program.index();
        let (_, &ext) = index.unit_extensions[u.0 as usize].iter().find(|(d, _)| {
            let span = ast.decl(**d).span;
            span.start <= at && at < span.end
        })?;
        Some(self.eval.outline.extensions[ext.0 as usize].on)
    }

    fn interop_call(&mut self, u: UnitId, span: Span, name: &str, call: &ast::Arguments) {
        let body = &self.eval.body.units[u.0 as usize];
        let Some(args) = body.instantiation(call.span.start) else {
            return;
        };
        if args.iter().any(|&t| self.eval.table.contains_invalid(t)) {
            return;
        }
        match (name, args) {
            ("isA", &[ty]) => self.is_a(u, span, ty, call.type_args.is_empty()),
            ("createDartExport" | "createJSInteropWrapper", &[dart]) => {
                self.wrapper(u, span, dart);
            }
            ("createStaticInteropMock", &[js, dart]) => {
                let exports = self.wrapper(u, span, dart);
                let js_class = match *self.eval.table.get(js) {
                    Type::Interface { class, .. } => {
                        let m = self.class_marks(class);
                        if m.unknown {
                            return;
                        }
                        m.static_interop.then_some(class)
                    }
                    _ => None,
                };
                let Some(js_class) = js_class else {
                    let js = self.label(js);
                    self.report(
                        u,
                        span,
                        format!("Type argument '{js}' needs to be a `@staticInterop` type."),
                    );
                    self.at_bounds(u, span, dart);
                    return;
                };
                let bounds = self.at_bounds(u, span, js) & self.at_bounds(u, span, dart);
                if let Some((class, exports)) = exports.filter(|_| bounds) {
                    self.mock(u, span, js_class, class, &exports);
                }
            }
            _ => {}
        }
    }

    fn is_a(&mut self, u: UnitId, span: Span, ty: TypeId, inferred: bool) {
        let core = match *self.eval.table.get(ty) {
            Type::ExtensionType { decl, .. } if !inferred => {
                self.core_extension_type(decl).and_then(|core| match core {
                    Core::Js(js) => Some((decl, js)),
                    Core::Class => None,
                })
            }
            _ => None,
        };
        let text = if inferred {
            "dynamic".to_owned()
        } else {
            self.label(ty)
        };
        let Some((decl, js)) = core else {
            self.report(u, span, format!("Type argument '{text}' provided to 'isA' cannot be a type variable and must be an interop extension type that can be determined at compile-time."));
            return;
        };
        let js_name = self.name(js);
        let primitive = matches!(
            js_name,
            "JSNumber" | "JSBoolean" | "JSString" | "JSBigInt" | "JSSymbol"
        );
        if primitive {
            if decl != js {
                self.report(u, span, format!("Type argument '{text}' wraps primitive JS type '{js_name}', which is specially handled using 'typeof'."));
            }
        } else if self.has_literal_constructor(decl) {
            self.report(u, span, format!("Type argument '{text}' has an object literal constructor. Because 'isA' uses the type's name or '@JS()' rename, this may result in an incorrect type check."));
        }
    }

    fn has_literal_constructor(&self, c: super::ClassId) -> bool {
        let p = self.eval.program;
        p.class(c).constructors.values().any(|&f| {
            let FunctionRef::Constructor { unit, member } = p.function(f).node else {
                return false;
            };
            let MemberKind::Constructor(k) = &self.eval.ast(unit).member(member).kind else {
                return false;
            };
            k.external && k.parameters.iter().any(|p| p.kind == ParameterKind::Named)
        })
    }

    /// `_verifyExportable`: the class and what it exports, when it does.
    fn wrapper(
        &mut self,
        u: UnitId,
        span: Span,
        ty: TypeId,
    ) -> Option<(super::ClassId, std::rc::Rc<super::exports::Exports>)> {
        let &Type::Interface { class, .. } = self.eval.table.get(ty) else {
            let text = self.label(ty);
            self.report(
                u,
                span,
                format!("Type argument '{text}' needs to be an interface type."),
            );
            return None;
        };
        let m = self.class_marks(class);
        if m.js() || m.static_interop || m.anonymous {
            let text = self.label(ty);
            self.report(
                u,
                span,
                format!("Type argument '{text}' needs to be a non-JS interop type."),
            );
            return None;
        }
        match self.export_status(class) {
            Status::Exports(e) => Some((class, e)),
            Status::Broken => None,
            Status::NotMarked => {
                let name = self.name(class);
                self.report(
                    u,
                    span,
                    format!(
                        "Class '{name}' does not have a `@JSExport` on it or any of its members."
                    ),
                );
                None
            }
        }
    }

    /// `_validateNoTypeParametersInTypeArgument`: each type argument is
    /// `dynamic` or the bound itself.
    fn at_bounds(&mut self, u: UnitId, span: Span, ty: TypeId) -> bool {
        let Type::Interface { class, args, .. } = self.eval.table.get(ty) else {
            return true;
        };
        let params = &self.eval.outline.classes[class.0 as usize].type_params;
        let table = &self.eval.table;
        let ok = params.iter().zip(args).all(|(&p, &arg)| {
            matches!(table.get(arg), Type::Dynamic)
                || table.canonical(arg) == table.canonical(table.param(p).bound)
        });
        if !ok {
            let text = self.label(ty);
            self.report(u, span, format!("Type argument '{text}' has type parameters that do not match their bound. createStaticInteropMock requires instantiating all type parameters to their bound to ensure mocking conformance."));
        }
        ok
    }
}

/// The class in a type annotation: `C` of `p.C<T>`.
fn type_name(ast: &ast::Ast, ty: ast::TypeId) -> Span {
    let t = ast.ty(ty);
    match &t.kind {
        ast::TypeKind::Named { name, .. } => name.last().map_or(t.span, |n| n.span),
        _ => t.span,
    }
}
