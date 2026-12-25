//! The rules on declarations (`JsInteropChecks`): classes, extension types,
//! members and `external` functions.

use super::{
    Check, ClassId, ClassKind, ExtensionId, FunctionElementId, FunctionKind, FunctionRef,
    LibraryId, Marks, MemberKind, ParameterKind, Span, Type, TypeId, UnitId, VariableId, ast,
};
use dartforge_frontend::features::LanguageVersion;

const WRONG_CLASS: &str = "Member has a JS interop annotation but the enclosing class does not.";
const NOT_EXTERNAL: &str = "This JS interop member must be annotated with `external`. Only factories and static methods can be non-external.";
const CONSTRUCTOR_NOT_EXTERNAL: &str =
    "JS interop classes do not support non-external constructors.";
const GENERATIVE: &str = "`@staticInterop` classes should not contain any generative constructors.";
const PLAIN_EXTERNAL: &str = "Only JS interop members may be 'external'.";
const EXTENSION_TYPE_MEMBER: &str = "Extension type member is marked 'external', but the representation type of its extension type is not a valid JS interop type.";
const EXTENSION_MEMBER: &str = "JS interop type or @Native type from an SDK web library required for 'external' extension members.";
const STATIC_EXTENSION_MEMBER: &str = "External extension members with the keyword 'static' on JS interop and @Native types are disallowed.";
const OPERATOR: &str = "JS interop types do not support overloading external operator methods, with the exception of '[]' and '[]=' using static interop.";
const RENAMED_OPERATOR: &str =
    "JS interop operator methods cannot be renamed using the '@JS' annotation.";
const DOTTED_STATIC: &str = "JS interop static class members cannot have '.' in their JS name.";
const NAMED_PARAMETERS: &str = "Named parameters for JS interop functions are only allowed in object literal constructors or @anonymous factories.";
const DART_JS_ON_CLASS: &str = "The '@JS' annotation from 'dart:js_interop' can only be used for static interop, either through extension types or '@staticInterop' classes.";

/// The superclass that a class has in the official tree, where each mixin of a
/// `with` clause makes a class of its own.
struct Superclass {
    name: String,
    js: bool,
    static_interop: bool,
}

impl Check<'_> {
    pub(super) fn class(&mut self, c: ClassId) {
        let p = self.eval.program;
        let class = p.class(c);
        let Some((u, span)) = class.decl.map(|d| (d.unit, self.class_span(c))) else {
            return;
        };
        let m = self.class_marks(c);
        if class.kind == ClassKind::ExtensionType {
            self.extension_type(c, u, span, &m);
            return;
        }
        self.supertypes(c, u, span, &m);
        if m.trust_types {
            let name = self.name(c);
            if !in_official_tests(&p.unit(u).uri) {
                self.report(u, span, format!("JS interop class '{name}' has an `@trustTypes` annotation, but `@trustTypes` is only supported within the sdk."));
            }
            if !m.static_interop {
                self.report(u, span, format!("JS interop class '{name}' has an `@trustTypes` annotation, but no `@staticInterop` annotation."));
            }
        }
        let mut exports = m.export;
        if class.kind == ClassKind::Enum {
            if m.js() {
                // The front end gives every enum a method of its own.
                self.report(u, span, NOT_EXTERNAL);
            }
            exports |= self.enum_constants(c, &m);
        }
        for (u, mid) in p.class_members(c) {
            exports |= self.member(c, u, mid, &m);
        }
        if exports {
            self.check_exports(c, u, span);
        }
    }

    fn class_span(&self, c: ClassId) -> Span {
        let p = self.eval.program;
        p.class_name(c)
            .map_or(Span { start: 0, end: 0 }, |(_, s)| s)
    }

    fn extension_type(&mut self, c: ClassId, u: UnitId, span: Span, m: &Marks) {
        if m.package_js {
            self.report(u, span, "Extension types should use the '@JS' annotation from 'dart:js_interop' and not from 'package:js'.");
        }
        if m.dart_js
            && self.core_extension_type(c).is_none()
            && let Some(rep) = self.representation(c)
            && !self.eval.table.contains_invalid(rep)
        {
            let (name, rep) = (self.name(c), self.label(rep));
            self.report(u, span, format!("Extension type '{name}' is marked with a '@JS' annotation, but its representation type is not a valid JS interop type: '{rep}'."));
        }
    }

    fn supertypes(&mut self, c: ClassId, u: UnitId, span: Span, m: &Marks) {
        let p = self.eval.program;
        let class = p.class(c);
        let name = self.name(c);
        let superclass = self.superclass(c, u, span);
        if let Some(s) = &superclass {
            if m.js() && !s.js {
                self.report(
                    u,
                    span,
                    format!(
                        "JS interop class '{name}' cannot extend Dart class '{}'.",
                        s.name
                    ),
                );
            } else if !m.js() && s.js && !m.unknown {
                self.dart_extends_js(u, span, name, &s.name);
            }
        }
        if m.js() && !m.anonymous && !m.static_interop {
            self.native_name(c, u, span, m);
        }
        if m.static_interop {
            if !m.js() && !m.unknown {
                self.report(
                    u,
                    span,
                    "`@staticInterop` classes should also have the `@JS` annotation.",
                );
            }
            let mut plain: Vec<String> = Vec::new();
            plain.extend(superclass.filter(|s| !s.static_interop).map(|s| s.name));
            for &i in &class.interface_classes {
                let marks = self.class_marks(i);
                if !marks.static_interop && !marks.unknown {
                    plain.push(self.name(i).to_owned());
                }
            }
            for other in plain {
                self.report(u, span, format!("JS interop class '{name}' has an `@staticInterop` annotation, but has supertype '{other}', which does not."));
            }
        } else if !m.unknown {
            if m.dart_js {
                self.report(u, span, DART_JS_ON_CLASS);
            }
            if let Some(s) = superclass.filter(|s| s.static_interop) {
                self.plain_with_static(u, span, name, &s.name);
            }
            for &i in &class.interface_classes {
                if self.class_marks(i).static_interop {
                    self.plain_with_static(u, span, name, self.name(i));
                }
            }
        }
    }

    /// The superclass, unless it is `Object`. Reports what the class of the
    /// first mixin of the clause breaks.
    fn superclass(&mut self, c: ClassId, u: UnitId, span: Span) -> Option<Superclass> {
        let class = self.eval.program.class(c);
        let object = self.eval.core.object_class;
        let base = match class.kind {
            ClassKind::Mixin => {
                if let [first, rest @ ..] = &class.on_classes[..]
                    && !rest.is_empty()
                {
                    return Some(self.synthetic(self.name(*first), rest));
                }
                class.on_classes.first().copied()
            }
            _ => class.supertype_class,
        };
        let base = base.filter(|&b| Some(b) != object);
        let marks = base.map(|b| self.class_marks(b));
        if marks.as_ref().is_some_and(|m| m.unknown) {
            return None;
        }
        // `class A = B with M` is itself the class of its last mixin.
        let mixins = match class.kind {
            ClassKind::MixinApplication => {
                class.mixin_classes.split_last().map_or(&[][..], |m| m.1)
            }
            _ => &class.mixin_classes[..],
        };
        let base_name = match base {
            Some(b) => self.name(b),
            None if class.kind == ClassKind::Enum => "_Enum",
            None => "Object",
        };
        if let [first, ..] = mixins {
            if let Some(m) = &marks {
                let name = format!("{base_name} with {}", self.name(*first));
                if m.js() {
                    self.dart_extends_js(u, span, &name, base_name);
                }
                if m.static_interop {
                    self.plain_with_static(u, span, &name, base_name);
                }
            }
            return Some(self.synthetic(base_name, mixins));
        }
        match marks {
            Some(m) => Some(Superclass {
                name: base_name.to_owned(),
                js: m.js(),
                static_interop: m.static_interop,
            }),
            None if class.kind == ClassKind::Enum => Some(self.synthetic(base_name, &[])),
            None => None,
        }
    }

    fn synthetic(&self, base: &str, mixins: &[ClassId]) -> Superclass {
        let mut name = base.to_owned();
        for (i, &m) in mixins.iter().enumerate() {
            name.push_str(if i == 0 { " with " } else { ", " });
            name.push_str(self.name(m));
        }
        Superclass {
            name,
            js: false,
            static_interop: false,
        }
    }

    fn dart_extends_js(&mut self, u: UnitId, span: Span, name: &str, superclass: &str) {
        self.report(
            u,
            span,
            format!("Dart class '{name}' cannot extend JS interop class '{superclass}'."),
        );
    }

    fn plain_with_static(&mut self, u: UnitId, span: Span, name: &str, superclass: &str) {
        self.report(u, span, format!("Class '{name}' does not have an `@staticInterop` annotation, but has supertype '{superclass}', which does."));
    }

    /// `_checkJsInteropClassNotUsingNativeClass`.
    fn native_name(&mut self, c: ClassId, u: UnitId, span: Span, m: &Marks) {
        let p = self.eval.program;
        let lib = p.class(c).library;
        let version = LanguageVersion::new(2, 13);
        if p.library(lib).features.version() < version {
            return;
        }
        let l = self.library_marks(lib);
        let global = |s: &str| matches!(s, "self" | "window");
        if l.unknown || l.js() && !l.js_name.is_empty() && !l.js_name.split('.').all(global) {
            return;
        }
        let mut name = if m.js_name.is_empty() {
            self.name(c)
        } else {
            &m.js_name
        };
        while let Some((first, rest)) = name.split_once('.')
            && global(first)
        {
            name = rest;
        }
        if let Some((native, uri)) = self.native_class(name) {
            let name = self.name(c);
            self.report(u, span, format!("Non-static JS interop class '{name}' conflicts with natively supported class '{native}' in '{uri}'."));
        }
    }

    /// The annotations of an enum's constants, which are static fields. Tells
    /// whether one is `@JSExport`.
    fn enum_constants(&mut self, c: ClassId, class: &Marks) -> bool {
        let Some(d) = self.eval.program.class(c).decl else {
            return false;
        };
        let ast::DeclKind::Enum(e) = &self.eval.ast(d.unit).decl(d.decl).kind else {
            return false;
        };
        let mut found = false;
        for constant in e.constants.iter().filter(|k| !k.metadata.is_empty()) {
            let m = self.marks(d.unit, &constant.metadata);
            if m.js() && !class.js() && !class.unknown {
                self.report(d.unit, constant.name.span, WRONG_CLASS);
            }
            if m.export {
                found = true;
                let name = self.eval.interner.resolve(constant.name.sym);
                self.not_exportable(d.unit, constant.name.span, name);
            }
        }
        found
    }

    /// The rules of a member of a class, apart from what being `external` asks.
    /// Tells whether it is annotated with `@JSExport`.
    fn member(&mut self, c: ClassId, u: UnitId, mid: ast::MemberId, class: &Marks) -> bool {
        let ast = self.eval.ast(u);
        let member = ast.member(mid);
        if member.metadata.is_empty() && !class.js() && !class.static_interop {
            return false;
        }
        let m = self.marks(u, &member.metadata);
        let names = self.eval.interner;
        let wrong = m.js() && !class.js() && !class.unknown;
        let mut instance = |this: &mut Self, span| {
            let name = this.name(c);
            this.report(u, span, format!("JS interop class '{name}' with `@staticInterop` annotation cannot declare instance members."));
        };
        match &member.kind {
            MemberKind::Method(id) => {
                let f = ast.function(*id);
                let Some(name) = f.name else { return m.export };
                let abstract_ = !f.external && matches!(f.body, ast::FunctionBody::Empty);
                if wrong {
                    self.report(u, name.span, WRONG_CLASS);
                }
                if class.js() && !f.external && !abstract_ && !f.static_ {
                    self.report(u, name.span, NOT_EXTERNAL);
                }
                if class.static_interop && !f.static_ {
                    instance(self, name.span);
                }
                if m.export && !super::exports::exportable_method(f) {
                    self.not_exportable(u, name.span, names.resolve(name.sym));
                }
            }
            MemberKind::Constructor(k) => {
                let span = k.class_name.span;
                if wrong {
                    self.report(u, span, WRONG_CLASS);
                }
                if !k.factory {
                    if class.js() && !k.external {
                        self.report(u, span, CONSTRUCTOR_NOT_EXTERNAL);
                    }
                    if class.static_interop {
                        self.report(u, span, GENERATIVE);
                    }
                }
                if m.export {
                    let name = k.name.map_or("<unnamed>", |n| names.resolve(n.sym));
                    self.not_exportable(u, span, name);
                }
            }
            MemberKind::Field(v) => {
                for x in &v.variables {
                    if wrong {
                        self.report(u, x.name.span, WRONG_CLASS);
                    }
                    if class.static_interop && !v.static_ {
                        instance(self, x.name.span);
                    }
                    if m.export && !super::exports::exportable_field(v) {
                        self.not_exportable(u, x.name.span, names.resolve(x.name.sym));
                    }
                }
            }
        }
        m.export
    }

    fn not_exportable(&mut self, u: UnitId, span: Span, name: &str) {
        self.report(u, span, format!("Member '{name}' is not a concrete instance member or declares type parameters, and therefore can't be exported."));
    }

    /// `@JSExport` on what is not a member of a class: the front end names a
    /// member of an extension `E|name`, and counts the extensions without a name
    /// (3.14.5 from zero).
    pub(super) fn exported_outside_classes(&mut self, lib: LibraryId) {
        let p = self.eval.program;
        let names = self.eval.interner;
        let mut unnamed = 0;
        for &u in &p.library(lib).units {
            let ast = self.eval.ast(u);
            for d in &ast.decls {
                let (owner, members) = match &d.kind {
                    ast::DeclKind::Function(f) if self.marks(u, &d.metadata).export => {
                        if let Some(name) = ast.function(*f).name {
                            self.not_exportable(u, name.span, names.resolve(name.sym));
                        }
                        continue;
                    }
                    ast::DeclKind::Variables(v) if self.marks(u, &d.metadata).export => {
                        for x in &v.variables {
                            self.not_exportable(u, x.name.span, names.resolve(x.name.sym));
                        }
                        continue;
                    }
                    ast::DeclKind::ExtensionType(e) => {
                        (names.resolve(e.name.sym).to_owned(), &e.members)
                    }
                    ast::DeclKind::Extension(e) => {
                        let owner = e.name.map(|n| names.resolve(n.sym).to_owned());
                        let owner = owner.unwrap_or_else(|| {
                            unnamed += 1;
                            format!("_extension#{unnamed}")
                        });
                        (owner, &e.members)
                    }
                    _ => continue,
                };
                for &mid in members {
                    let member = ast.member(mid);
                    if !self.marks(u, &member.metadata).export {
                        continue;
                    }
                    match &member.kind {
                        MemberKind::Method(id) => {
                            let f = ast.function(*id);
                            let Some(name) = f.name else { continue };
                            let kind = match f.kind {
                                ast::FunctionKind::Getter if !f.static_ => "get#",
                                ast::FunctionKind::Setter if !f.static_ => "set#",
                                _ => "",
                            };
                            let text = names.resolve(name.sym);
                            self.not_exportable(u, name.span, &format!("{owner}|{kind}{text}"));
                        }
                        MemberKind::Constructor(k) => {
                            let text = k.name.map_or("", |n| names.resolve(n.sym));
                            let text = format!("{owner}|constructor#{text}");
                            self.not_exportable(u, k.class_name.span, &text);
                        }
                        MemberKind::Field(v) => {
                            for x in &v.variables {
                                let text = format!("{owner}|{}", names.resolve(x.name.sym));
                                self.not_exportable(u, x.name.span, &text);
                            }
                        }
                    }
                }
            }
        }
    }

    /// The rules of an `external` function, wherever it is declared.
    pub(super) fn external(&mut self, id: FunctionElementId) {
        let p = self.eval.program;
        let f = p.function(id);
        // An external variable has one report, that of its getter.
        if f.variable.is_some_and(|v| p.variable(v).getter != Some(id)) {
            return;
        }
        let Some((u, mut span)) = p.non_synthetic_function_name(id) else {
            return;
        };
        let mut params: &[ast::Parameter] = &[];
        match f.node {
            FunctionRef::Constructor { member, .. } => {
                if let MemberKind::Constructor(k) = &self.eval.ast(u).member(member).kind {
                    span = k.class_name.span;
                    params = &k.parameters;
                }
            }
            FunctionRef::Function { function, .. } => {
                let function = self.eval.ast(u).function(function);
                params = function.parameters.as_deref().unwrap_or_default();
            }
            FunctionRef::None => {}
        }
        let constructor = f.kind == FunctionKind::Constructor;
        let named = params.iter().find(|p| p.kind == ParameterKind::Named);

        // Whether its types are checked, and who an object literal comes from.
        let strict;
        let mut literal = None;
        let mut instance_operator = f.kind == FunctionKind::Operator;
        if let Some(c) = f.class {
            if p.class(c).kind == ClassKind::ExtensionType {
                if self.core_extension_type(c).is_none() {
                    let rep = self.representation(c);
                    if rep.is_some_and(|r| !self.eval.table.contains_invalid(r)) {
                        self.report(u, span, EXTENSION_TYPE_MEMBER);
                    }
                    return;
                }
                strict = true;
                instance_operator &= !self.is_index(id);
                if constructor && named.is_some() {
                    literal = Some("Object literal constructors");
                }
            } else {
                let class = self.class_marks(c);
                if !class.js() {
                    let m = self.function_marks(id);
                    // An annotated one has the error of its class.
                    if !m.js() && !m.unknown && !class.unknown {
                        self.report(u, span, PLAIN_EXTERNAL);
                    }
                    return;
                }
                if constructor && !f.factory {
                    self.no_named(u, named);
                    return;
                }
                if class.anonymous && f.factory {
                    literal = Some("@anonymous factories");
                }
                if (f.static_ || f.factory) && self.function_marks(id).js_name.contains('.') {
                    self.report(u, span, DOTTED_STATIC);
                }
                strict = class.static_interop && class.dart_js;
            }
        } else if let Some(e) = f.extension {
            let on = self.eval.outline.extensions[e.0 as usize].on;
            let Some(dart_js) = self.external_extension(on) else {
                if !self.eval.table.contains_invalid(on) {
                    self.report(u, span, EXTENSION_MEMBER);
                }
                return;
            };
            if f.static_ {
                self.report(u, span, STATIC_EXTENSION_MEMBER);
            }
            strict = dart_js;
            instance_operator &= !self.is_index(id);
        } else {
            let m = self.function_marks(id);
            let l = self.library_marks(f.library);
            if !m.js() && (l.dart_js || !l.package_js) {
                if !m.unknown && !l.unknown {
                    self.report(u, span, PLAIN_EXTERNAL);
                }
                return;
            }
            strict = m.dart_js || l.dart_js;
        }
        if f.kind == FunctionKind::Operator {
            if instance_operator {
                self.report(u, span, OPERATOR);
            }
            if !self.function_marks(id).js_name.is_empty() {
                self.report(u, span, RENAMED_OPERATOR);
            }
        }
        match literal {
            Some(what) => {
                if let Some(p) = params.iter().find(|p| p.kind != ParameterKind::Named) {
                    let span = p.name.map_or(p.span, |n| n.span);
                    self.report(
                        u,
                        span,
                        format!("{what} should not contain any positional parameters."),
                    );
                }
            }
            None => self.no_named(u, named),
        }
        if strict {
            self.signature(id, u, span);
        }
    }

    /// An `external` static field of an extension: it has no accessors.
    pub(super) fn static_field(&mut self, v: VariableId) {
        let p = self.eval.program;
        let (Some(e), Some((u, span))) = (p.variable(v).extension, p.variable_name(v)) else {
            return;
        };
        let on = self.eval.outline.extensions[e.0 as usize].on;
        match self.external_extension(on) {
            Some(dart_js) => {
                self.report(u, span, STATIC_EXTENSION_MEMBER);
                let ty = self.eval.outline.variables[v.0 as usize].declared_type;
                if let Some(ty) = ty.filter(|_| dart_js) {
                    self.accessor(u, span, ty);
                }
            }
            None if self.eval.table.contains_invalid(on) => {}
            None => self.report(u, span, EXTENSION_MEMBER),
        }
    }

    fn accessor(&mut self, u: UnitId, span: Span, ty: TypeId) {
        if !self.allowed(ty) {
            let ty = self.label(ty);
            self.report(
                u,
                span,
                format!("External JS interop member contains an invalid type: '{ty}'."),
            );
        }
    }

    fn is_index(&self, id: FunctionElementId) -> bool {
        let name = self.eval.program.function(id).name;
        matches!(self.eval.interner.resolve(name), "[]" | "[]=")
    }

    fn no_named(&mut self, u: UnitId, named: Option<&ast::Parameter>) {
        if let Some(p) = named {
            self.report(u, p.name.map_or(p.span, |n| n.span), NAMED_PARAMETERS);
        }
    }

    /// Whether an extension on `on` may have external members
    /// (`getExtensionAnnotatable`), and then whether `dart:js_interop` checks
    /// their types. A type parameter is not looked through: 3.14.5 does, 3.6.2
    /// does not.
    pub(super) fn external_extension(&mut self, on: TypeId) -> Option<bool> {
        match *self.eval.table.get(on) {
            Type::Interface { class, .. } => {
                let m = self.class_marks(class);
                (m.js() || m.native).then_some(m.dart_js)
            }
            Type::ExtensionType { decl, .. } => self.core_extension_type(decl).map(|_| true),
            _ => None,
        }
    }

    pub(super) fn extension_on(&mut self, e: ExtensionId) -> Option<bool> {
        let on = self.eval.outline.extensions[e.0 as usize].on;
        self.external_extension(on)
    }

    /// `_reportExternalProcedureIfNotAllowedFunctionType`.
    fn signature(&mut self, id: FunctionElementId, u: UnitId, span: Span) {
        let sig = &self.eval.outline.functions[id.0 as usize];
        if matches!(
            self.eval.program.function(id).kind,
            FunctionKind::Getter | FunctionKind::Setter | FunctionKind::ImplicitAccessor
        ) {
            let ty = sig.parameters.first().map_or(sig.return_type, |p| p.ty);
            self.accessor(u, span, ty);
            return;
        }
        let names = self.eval.interner;
        let mut positional = Vec::new();
        let mut named = Vec::new();
        for p in &sig.parameters {
            if p.kind != ParameterKind::Named {
                positional.push(p.ty);
            } else if let Some(name) = p.external_name {
                named.push((names.resolve(name), p.ty, p.required));
            }
        }
        if let Some(text) = self.refused_signature(sig.return_type, &positional, &mut named) {
            self.report(u, span, format!("External JS interop member contains invalid types in its function signature: '{text}'."));
        }
    }
}

/// `_allowedTrustTypesTestPatterns`: the SDK's own tests.
fn in_official_tests(uri: &str) -> bool {
    uri.contains("tests/lib/js") && !uri.contains("generated_tests/lib/js")
}
