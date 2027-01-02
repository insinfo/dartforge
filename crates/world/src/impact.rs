//! The impact of an element: what its body uses.
//!
//! It is the analogue of dart2js's `ImpactBuilder` (`ir/impact.dart`,
//! `kernel/kernel_impact.dart`), over our AST and the `BodyTypes`. The walk is
//! **exhaustive**: every `match` over `ExprKind`, `StmtKind`, `PatternKind`
//! and `CollectionElement` lists the variants without a `_` arm, so that a new
//! AST variant breaks compilation here instead of being silently forgotten — a
//! forgotten name would be pruned code that someone still calls.
//!
//! Three sources, combined (never one instead of another):
//!
//! 1. every written member **name** (`x.name`, cascade section, object
//!    pattern field — and a bare `name` only on real dispatch on `this`, never
//!    a local, parameter, top-level or static) becomes a selector, whatever
//!    the resolution — that is what makes the world independent of
//!    inference —, with the **receiver cone** when its static type is known
//!    (`x: T` keeps the member only in the subtype classes of `T`; a bare
//!    `name` uses the enclosing class; a dynamic/unknown receiver stays
//!    unrestricted);
//! 2. the `Resolved` of the `BodyTypes`, for static uses;
//! 3. name resolution in scope (`Program::lookup`), for when `Resolved` is
//!    missing or diverges from what the emitter would resolve.
//!
//! Types: the written annotations and the **static type of every traversed
//! expression** (covers the inferred type arguments that the emitter writes in
//! the rti recipes).

use crate::Engine;
use crate::params::{Callee, Value};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, ExtensionId, FunctionElementId, FunctionKind, FunctionRef,
    LibraryId, UnitId, VariableId,
};
use dartforge_frontend::ast::{
    self, AssignOp, CollectionElement, ExprId, ExprKind, ForInTarget, ForInit, FunctionBody,
    Initializer, PatternId, PatternKind, StmtId, StmtKind, StringPart, TypeKind, UnaryOp,
};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::{MemberRef, Resolved};

/// Where the body being traversed is.
#[derive(Clone, Copy)]
pub(crate) struct Context {
    pub unit: UnitId,
    pub library: LibraryId,
    pub class: Option<ClassId>,
    pub extension: Option<ExtensionId>,
    /// No `this` (static function/method, top-level, static field): a bare
    /// `name` is never dispatch on an instance, so it restricts no cone.
    pub no_this: bool,
}

/// What a target of `.` denotes statically.
enum StaticTarget {
    Class(ClassId),
    Extension(ExtensionId),
    Prefix(dartforge_intern::SymbolId),
}

pub(crate) fn of_function(m: &mut Engine<'_>, f: FunctionElementId) {
    let e = m.e;
    let p = e.program;
    let func = p.function(f);
    if let Some(ft) = e.outline.functions.get(f.0 as usize) {
        let s = ft.signature;
        m.visit_type(s);
    }
    native_member_creates(m, Some(f), func.variable);
    match m.function_node(f) {
        FunctionRef::Function { unit, function } => {
            m.host_values_seen |= gives_any_value(m, f, unit, function);
            let ctx = Context {
                unit,
                library: func.library,
                class: func.class,
                extension: func.extension,
                no_this: func.static_,
            };
            walk_function(m, &ctx, function);
        }
        FunctionRef::Constructor { unit, member } => {
            let ctx = Context {
                unit,
                library: func.library,
                class: func.class,
                extension: None,
                no_this: false,
            };
            let ast = &p.unit(unit).ast;
            let ast::MemberKind::Constructor(c) = &ast.member(member).kind else {
                return;
            };
            let Some(k) = func.class else { return };
            walk_parameters(m, &ctx, &c.parameters);
            let mut explicit = false;
            for ini in c.initializers.iter() {
                match ini {
                    Initializer::Field { value, .. } => expr(m, &ctx, *value),
                    Initializer::Super {
                        constructor,
                        arguments,
                        ..
                    } => {
                        explicit = true;
                        let ctor_name = constructor
                            .map(|n| m.e.interner.resolve(n.sym))
                            .unwrap_or("");
                        if let Some(sc) = m.super_constructor(k, ctor_name) {
                            // Super parameters forward arguments the call
                            // does not list: the target stays unproved.
                            if forwards_super(c) {
                                m.use_constructor_from_initializer(sc);
                            } else {
                                initializer_call(m, &ctx, sc, Some(arguments));
                            }
                        }
                        walk_arguments(m, &ctx, arguments);
                    }
                    Initializer::Redirect {
                        constructor,
                        arguments,
                        ..
                    } => {
                        explicit = true;
                        let ctor_name = constructor
                            .map(|n| m.e.interner.resolve(n.sym))
                            .unwrap_or("");
                        if let Some(rc) = m.constructor(k, ctor_name) {
                            initializer_call(m, &ctx, rc, Some(arguments));
                        }
                        walk_arguments(m, &ctx, arguments);
                    }
                    Initializer::Assert { .. } if no_asserts(m) => {}
                    Initializer::Assert {
                        condition, message, ..
                    } => {
                        expr(m, &ctx, *condition);
                        if let Some(x) = message {
                            expr(m, &ctx, *x);
                        }
                    }
                }
            }
            if let Some(r) = &c.redirect {
                // `factory C() = D.n;` — direct calls already go to the target
                // (`module.rs::emit_factory`), but the body forwards to the
                // tearoff, and the target is instantiated.
                ast_type(m, &ctx, r.ty);
                if let Some((dc, ctor_name)) = class_and_constructor(m, &ctx, r.ty, r.constructor) {
                    m.create(dc, ctor_name, false);
                    m.use_constructor_function(dc, ctor_name);
                }
            } else if !c.factory && !explicit {
                // Implicit super: the superclass's unnamed constructor.
                if let Some(sc) = m.super_constructor(k, "") {
                    if forwards_super(c) {
                        m.use_constructor_from_initializer(sc);
                    } else {
                        initializer_call(m, &ctx, sc, None);
                    }
                }
            }
            walk_body(m, &ctx, &c.body);
        }
        FunctionRef::None => {
            late_initializer(m, f);
            // The synthetic `values` of an enum lists every constant.
            if func.static_
                && func.kind == FunctionKind::Getter
                && let Some(k) = func.class.filter(|k| {
                    p.class(*k).kind == ClassKind::Enum && e.interner.resolve(func.name) == "values"
                })
            {
                for &vid in &p.class(k).enum_constants {
                    m.use_variable(vid);
                }
            }
            if func.kind == FunctionKind::SyntheticConstructor
                && let Some(k) = func.class
            {
                // A synthetic mixin application forwards to the
                // superclass constructor of the same name; a regular
                // class, to the unnamed one.
                let ctor_name = if p.class(k).decl.is_none() {
                    m.e.interner.resolve(func.name)
                } else {
                    ""
                };
                if let Some(sc) = m.super_constructor(k, ctor_name) {
                    m.use_constructor_from_initializer(sc);
                }
            }
        }
    }
}

/// The number of arguments of the JavaScript call that starts `rest` (the
/// template text right after a member name): `Some(n)` for `(a, b)`, `None`
/// when `rest` is not a call or the list does not close in this text.
fn template_arity(rest: &str) -> Option<usize> {
    let rest = rest.trim_start();
    let inner = rest.strip_prefix('(')?;
    let mut depth = 0usize;
    let mut commas = 0;
    let mut empty = true;
    let mut quote: Option<char> = None;
    for c in inner.chars() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' | '`' => {
                quote = Some(c);
                empty = false;
            }
            '(' | '[' | '{' => {
                depth += 1;
                empty = false;
            }
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            ')' => return Some(if empty { 0 } else { commas + 1 }),
            ',' if depth == 0 => commas += 1,
            c if !c.is_whitespace() => empty = false,
            _ => {}
        }
    }
    None
}

/// Whether the member read `id` (not a call) may be a method tear-off: its
/// resolution is unknown, dynamic or an instance method. A read resolved to
/// a getter or a field is not — a getter is never overridden by a method.
fn may_tear_off(m: &Engine<'_>, ctx: &Context, id: ExprId) -> bool {
    let resolved =
        m.e.bodies
            .units
            .get(ctx.unit.0 as usize)
            .and_then(|u| u.get_resolved(id));
    match resolved {
        Some(Resolved::Member {
            member: MemberRef::Variable(_),
            ..
        }) => false,
        Some(Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }) => matches!(
            m.e.program.function(*f).kind,
            FunctionKind::Function | FunctionKind::Operator
        ),
        _ => true,
    }
}

/// Whether a constructor has super parameters (`super.x`).
fn forwards_super(c: &ast::Constructor) -> bool {
    c.parameters.iter().any(|p| p.super_)
}

/// `super(..)`, `this.n(..)` or the implicit `super()` (`arguments` is
/// `None`): a call of `f` with these arguments.
fn initializer_call(
    m: &mut Engine<'_>,
    ctx: &Context,
    f: FunctionElementId,
    arguments: Option<&ast::Arguments>,
) {
    let callee = Callee::Direct(f);
    match arguments {
        Some(a) => record_arguments(m, ctx, &callee, a),
        None => m.record_call(&callee, &[], &[]),
    }
    set_permit(m, Some(f));
    m.use_constructor_from_initializer(f);
    set_permit(m, None);
}

fn set_permit(m: &mut Engine<'_>, f: Option<FunctionElementId>) {
    if let Some(pf) = m.params.as_mut() {
        pf.permit = f;
    }
}

/// Records the arguments of a call site of `callee`.
fn record_arguments(m: &mut Engine<'_>, ctx: &Context, callee: &Callee, a: &ast::Arguments) {
    if m.params.is_none() || matches!(callee, Callee::Untracked) {
        return;
    }
    let mut positional = Vec::new();
    let mut named = Vec::new();
    for arg in a.args.iter() {
        let v = m.argument_value(ctx.unit, arg.value);
        match arg.name {
            Some(n) => named.push((n.sym, v)),
            None => positional.push(v),
        }
    }
    m.record_call(callee, &positional, &named);
}

/// The callee of a `Call` target without its type arguments.
fn unwrapped_callee(ast: &ast::Ast, mut t: ExprId) -> ExprId {
    while let ExprKind::TypeArguments { target, .. } = &ast.expr(t).kind {
        t = *target;
    }
    t
}

/// Who the call or creation `id` calls, for the argument tables
/// (`params.rs`). A direct callee found here is only *permitted*: if the
/// engine marks another function, that one is poisoned, so a disagreement
/// costs precision, never soundness.
fn callee_of(m: &Engine<'_>, ctx: &Context, id: ExprId) -> Callee {
    let p = m.e.program;
    let ast = &p.unit(ctx.unit).ast;
    let constructor = |c: ClassId, n: &str| {
        m.constructor(c, n)
            .map_or(Callee::Untracked, Callee::Direct)
    };
    let target = match &ast.expr(id).kind {
        ExprKind::InstanceCreation {
            ty, constructor: k, ..
        } => {
            return match class_and_constructor(m, ctx, *ty, *k) {
                Some((c, n)) => constructor(c, n),
                None => Callee::Untracked,
            };
        }
        ExprKind::Call { target, .. } => unwrapped_callee(ast, *target),
        _ => return Callee::Untracked,
    };
    let resolved =
        m.e.bodies
            .units
            .get(ctx.unit.0 as usize)
            .and_then(|u| u.get_resolved(target));
    match resolved {
        Some(Resolved::Element(Element::Function(f))) | Some(Resolved::Constructor(f)) => {
            return Callee::Direct(*f);
        }
        Some(Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }) if p.function(*f).static_ => return Callee::Direct(*f),
        _ => {}
    }
    match &ast.expr(target).kind {
        ExprKind::Identifier(n) => {
            if let Some(StaticTarget::Class(c)) = static_target(m, ctx, target) {
                return constructor(c, "");
            }
            match resolved {
                None | Some(Resolved::Member { .. }) | Some(Resolved::Dynamic) => {
                    Callee::Name(n.sym)
                }
                Some(_) => Callee::Untracked,
            }
        }
        ExprKind::Property {
            target: receiver,
            name,
            ..
        } => match static_target(m, ctx, *receiver) {
            Some(StaticTarget::Class(c)) => match p.class(c).static_members.get(&name.sym) {
                Some(f) => Callee::Direct(*f),
                None => constructor(c, m.e.interner.resolve(name.sym)),
            },
            Some(StaticTarget::Prefix(pre)) => {
                match p
                    .lookup_prefixed(ctx.library, pre, name.sym)
                    .and_then(|b| b.getter)
                {
                    Some(Element::Function(f)) => Callee::Direct(f),
                    Some(element) => match class_of_element(m, element) {
                        Some(c) => constructor(c, ""),
                        None => Callee::Untracked,
                    },
                    None => Callee::Untracked,
                }
            }
            Some(StaticTarget::Extension(_)) => Callee::Untracked,
            None => Callee::Name(name.sym),
        },
        _ => Callee::Untracked,
    }
}

pub(crate) fn of_variable(m: &mut Engine<'_>, v: VariableId) {
    let e = m.e;
    let var = e.program.variable(v);
    if let dartforge_elements::model::VariableRef::EnumConstant { .. } = var.node {
        enum_constant(m, v);
        return;
    }
    if let Some(vt) = e.outline.variables.get(v.0 as usize)
        && let Some(t) = vt.declared_type.or(vt.inferred)
    {
        m.visit_type(t);
    }
    native_member_creates(m, None, Some(v));
    if let Some((unit, Some(init))) = m.variable_node(v) {
        let ctx = Context {
            unit,
            library: var.library,
            class: var.class,
            extension: var.extension,
            no_this: var.static_ || var.class.is_none(),
        };
        expr(m, &ctx, init);
    }
}

/// The `@Creates` of a live member of a native class
/// ([`crate::native_member_types`]): the classes the browser hands back.
fn native_member_creates(m: &mut Engine<'_>, f: Option<FunctionElementId>, v: Option<VariableId>) {
    let mut created = Vec::new();
    if let Some(cs) = f.and_then(|f| m.native_member_fns.get(&f)) {
        created.extend(cs.iter().copied());
    }
    if let Some(cs) = v.and_then(|v| m.native_member_vars.get(&v)) {
        created.extend(cs.iter().copied());
    }
    for c in created {
        m.mark_type(c);
    }
}

/// Whether a parameter of `f` has a written default value that the world follows.
pub(crate) fn has_default_values(m: &Engine<'_>, f: FunctionElementId) -> bool {
    let p = m.e.program;
    if !m.include_sdk && p.library(p.function(f).library).is_sdk {
        return false;
    }
    let FunctionRef::Function { unit, function } = m.function_node(f) else {
        return false;
    };
    let parameters = &p.unit(unit).ast.function(function).parameters;
    (parameters.as_deref().unwrap_or_default().iter()).any(|q| q.default_value.is_some())
}

/// The default values of the declaration `f`, which a `noSuchMethod` forwarder
/// passes on ([`Engine::forwards`]). Nothing else of `f` runs: it stays dead.
pub(crate) fn of_forward(m: &mut Engine<'_>, f: FunctionElementId) {
    let p = m.e.program;
    let func = p.function(f);
    let FunctionRef::Function { unit, function } = m.function_node(f) else {
        return;
    };
    let ctx = Context {
        unit,
        library: func.library,
        class: func.class,
        extension: None,
        no_this: true,
    };
    let parameters = &p.unit(unit).ast.function(function).parameters;
    for q in parameters.as_deref().unwrap_or_default() {
        if let Some(value) = q.default_value {
            expr(m, &ctx, value);
        }
    }
}

/// Whether `f` is a native member of the DOM whose value may be one that the
/// scripts of the page chose ([`crate::World::host_values_seen`]).
fn gives_any_value(
    m: &Engine<'_>,
    f: FunctionElementId,
    unit: UnitId,
    id: ast::FunctionId,
) -> bool {
    use dartforge_types::table::Type;
    let p = m.e.program;
    let func = p.function(f);
    let uri = p.library(func.library).uri.as_str();
    let name = m.name(func.name);
    // The page may have put a function of its own in the place of the one that
    // gives the promise, such as `fetch`.
    if uri == "dart:js_util" && func.class.is_none() && name == "promiseToFuture" {
        return true;
    }
    if !matches!(p.unit(unit).ast.function(id).body, FunctionBody::Native(_))
        || !crate::DOM_LIBRARIES.contains(&uri)
    {
        return false;
    }
    let class = func.class.map_or("", |c| m.name(p.class(c).name));
    let name = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if crate::BROWSER_VALUES.contains(&(class, name)) {
        return false;
    }
    let Some(signature) = m.e.outline.functions.get(f.0 as usize) else {
        return true;
    };
    match m.e.table.get(signature.return_type) {
        Type::Void | Type::Never | Type::Null => false,
        // For a class of its own a browser gives an object of its own. A list may be of
        // another window (`SlotElement.assignedNodes`): that is not a value of any type.
        Type::Interface { class, .. } => m.core_class("Object") == Some(*class),
        _ => true,
    }
}

/// Initializers of the instance fields (and the constants of an enum) of a
/// class that has just been instantiated — `fieldInit`,
/// `kernel_impact.dart:969`.
pub(crate) fn of_fields(m: &mut Engine<'_>, c: ClassId) {
    let e = m.e;
    let p = e.program;
    let class = p.class(c);
    for &vid in &class.fields {
        let var = p.variable(vid);
        if var.static_ {
            continue;
        }
        if let Some(vt) = e.outline.variables.get(vid.0 as usize)
            && let Some(t) = vt.declared_type.or(vt.inferred)
        {
            m.visit_type(t);
        }
        // A `late` initializer runs at the first read, in the field's getter
        // ([`late_initializer`]), not at construction.
        if var.late && m.lazy_late_initializers() {
            continue;
        }
        if let Some((unit, Some(init))) = m.variable_node(vid) {
            let ctx = Context {
                unit,
                library: var.library,
                class: Some(c),
                extension: None,
                no_this: false,
            };
            expr(m, &ctx, init);
        }
    }
    // The constants of an enum live one by one: each one read (or all of
    // them, through `values`) is created by [`enum_constant`], and the
    // emitter leaves out the others (`docs/JS-PRODUCAO-TAMANHO.md` §12).
}

/// The initializer of a `late` instance field, walked when the field's
/// implicit getter becomes live (the emitter computes it there, on the
/// first read) instead of when the class is instantiated ([`of_fields`]).
fn late_initializer(m: &mut Engine<'_>, f: FunctionElementId) {
    let p = m.e.program;
    let func = p.function(f);
    if func.kind != FunctionKind::ImplicitAccessor || !m.lazy_late_initializers() {
        return;
    }
    let Some(vid) = func.variable else { return };
    let var = p.variable(vid);
    if !var.late || var.static_ || var.getter != Some(f) {
        return;
    }
    let Some(c) = var.class else { return };
    if let Some((unit, Some(init))) = m.variable_node(vid) {
        let ctx = Context {
            unit,
            library: var.library,
            class: Some(c),
            extension: None,
            no_this: false,
        };
        expr(m, &ctx, init);
    }
}

/// An enum constant that has become live: its constructor and arguments.
fn enum_constant(m: &mut Engine<'_>, v: VariableId) {
    let p = m.e.program;
    let var = p.variable(v);
    let dartforge_elements::model::VariableRef::EnumConstant { unit, decl, index } = var.node
    else {
        return;
    };
    let Some(c) = var.class else { return };
    let ast = &p.unit(unit).ast;
    let ast::DeclKind::Enum(ed) = &ast.decl(decl).kind else {
        return;
    };
    let Some(k) = ed.constants.get(index) else {
        return;
    };
    let ctx = Context {
        unit,
        library: p.class(c).library,
        class: Some(c),
        extension: None,
        no_this: false,
    };
    let ctor_name = k
        .constructor
        .map(|n| m.e.interner.resolve(n.sym))
        .unwrap_or("");
    m.create(c, ctor_name, false);
    for t in k.type_args.iter() {
        ast_type(m, &ctx, *t);
    }
    if let Some(a) = &k.arguments {
        walk_arguments(m, &ctx, a);
    }
}

/// Uses the functions of `dart:js_interop` 3.14 that the emitter calls for
/// `x.isA<T>()`, by the same resolved `T`. An earlier library does not have them.
fn is_a_helpers(m: &mut Engine<'_>, ctx: &Context, arguments: &ast::Arguments) {
    use dartforge_elements::js_interop::{IS_JS_ANY, is_a_helper};
    let program = m.e.program;
    let Some(interop) = program
        .libraries
        .iter()
        .position(|l| l.uri == "dart:js_interop")
    else {
        return;
    };
    let of_type = (m.e.bodies.units.get(ctx.unit.0 as usize))
        .and_then(|unit| unit.is_a_type(m.e.table, arguments))
        .and_then(|(_, class, nullable)| {
            let class = program.class(class);
            (class.library.0 as usize == interop)
                .then(|| is_a_helper(m.e.interner.resolve(class.name), nullable))?
        });
    for name in of_type.into_iter().chain([IS_JS_ANY]) {
        let binding =
            (m.e.interner.lookup(name)).and_then(|n| program.libraries[interop].declared.get(&n));
        if let Some(Element::Function(f)) = binding.and_then(|b| b.getter) {
            m.use_function_directly(f);
        }
    }
}

/// Records the `JS_CLASS_REF(C)` arguments of a `JS(type, template, …)`
/// call whose placeholder the template only compares: right after
/// `instanceof`, or next to `===`/`!==`. Such a use tests the class and
/// never constructs or extends it, so `C` does not need to be instantiated
/// (`_isJsObject`'s `# instanceof #` with `RecordImpl` kept the whole record
/// runtime alive).
fn compared_class_refs(m: &mut Engine<'_>, ctx: &Context, arguments: &ast::Arguments) {
    let ast = &m.e.program.unit(ctx.unit).ast;
    let Some(t) = arguments.args.get(1) else {
        return;
    };
    let ExprKind::String(lit) = &ast.expr(t.value).kind else {
        return;
    };
    let Some(template) = lit
        .constant_value()
        .map(|v| v.to_string_lossy().to_string())
    else {
        return;
    };
    let holes: Vec<usize> = template.match_indices('#').map(|(p, _)| p).collect();
    for (k, a) in arguments.args.iter().skip(2).enumerate() {
        let ExprKind::Call { target, .. } = &ast.expr(a.value).kind else {
            continue;
        };
        let is_ref = match &ast.expr(*target).kind {
            ExprKind::Identifier(n) => m.e.interner.resolve(n.sym) == "JS_CLASS_REF",
            _ => false,
        };
        let Some(&p) = holes.get(k) else { continue };
        // A template with `#` used any other way (numbered holes) is not read.
        if !is_ref || holes.len() != arguments.args.len() - 2 {
            continue;
        }
        let before = template[..p].trim_end();
        let after = template[p + 1..].trim_start();
        let compared = before.ends_with("instanceof")
            || before.ends_with("===")
            || before.ends_with("!==")
            || after.starts_with("===")
            || after.starts_with("!==");
        if compared {
            m.compared_class_refs.insert((ctx.unit, a.value));
        }
    }
}

/// The enum constant argument that the emitter folds in an intrinsic of the
/// SDK (`dartforge_emit_js::own_sdk`, `Intrinsic::GetName` and
/// `Intrinsic::Builtin`): its index, when the member is one the emitter
/// knows. Reading it would instantiate `JsGetName`/`JsBuiltin` with all their
/// constants for nothing.
fn folded_enum_argument(
    m: &Engine<'_>,
    ctx: &Context,
    target: ExprId,
    arguments: &ast::Arguments,
) -> Option<usize> {
    if !m.include_sdk || !m.e.program.library(ctx.library).is_sdk {
        return None;
    }
    let ast = &m.e.program.unit(ctx.unit).ast;
    let ExprKind::Identifier(n) = &ast.expr(target).kind else {
        return None;
    };
    let (index, known): (usize, &[&str]) = match m.e.interner.resolve(n.sym) {
        "JS_GET_NAME" => (
            0,
            &[
                "OPERATOR_IS_PREFIX",
                "SIGNATURE_NAME",
                "RTI_NAME",
                "FUTURE_CLASS_TYPE_NAME",
                "LIST_CLASS_TYPE_NAME",
                "RTI_FIELD_AS",
                "RTI_FIELD_IS",
            ],
        ),
        "JS_BUILTIN" => (1, &["dartClosureConstructor", "dartObjectConstructor"]),
        _ => return None,
    };
    let arg = arguments.args.get(index)?;
    let member = match &ast.expr(arg.value).kind {
        ExprKind::Property { name, .. } => name.sym,
        ExprKind::Identifier(i) => i.sym,
        _ => return None,
    };
    known
        .contains(&m.e.interner.resolve(member))
        .then_some(index)
}

// ---------------------------------------------------------------- functions

fn walk_function(m: &mut Engine<'_>, ctx: &Context, id: ast::FunctionId) {
    let e = m.e;
    let f = e.program.unit(ctx.unit).ast.function(id);
    for tp in f.type_params.iter() {
        if let Some(b) = tp.bound {
            ast_type(m, ctx, b);
        }
    }
    if let Some(r) = f.return_type {
        ast_type(m, ctx, r);
    }
    if let Some(ps) = &f.parameters {
        walk_parameters(m, ctx, ps);
    }
    walk_body(m, ctx, &f.body);
}

fn walk_body(m: &mut Engine<'_>, ctx: &Context, b: &FunctionBody) {
    match b {
        FunctionBody::Block(s) => stmt(m, ctx, *s),
        FunctionBody::Expression(x) => expr(m, ctx, *x),
        FunctionBody::Empty | FunctionBody::Native(_) => {}
    }
}

fn walk_parameters(m: &mut Engine<'_>, ctx: &Context, ps: &[ast::Parameter]) {
    for p in ps {
        if let Some(t) = p.ty {
            ast_type(m, ctx, t);
        }
        if let Some(d) = p.default_value {
            expr(m, ctx, d);
        }
        for tp in p.function_type_params.iter() {
            if let Some(b) = tp.bound {
                ast_type(m, ctx, b);
            }
        }
        if let Some(fp) = &p.function_parameters {
            walk_parameters(m, ctx, fp);
        }
    }
}

fn walk_arguments(m: &mut Engine<'_>, ctx: &Context, a: &ast::Arguments) {
    for t in a.type_args.iter() {
        ast_type(m, ctx, *t);
    }
    for arg in a.args.iter() {
        expr(m, ctx, arg.value);
    }
}

// ---------------------------------------------------------------- written types

/// Class named by a type annotation (`C`, `p.C`, a typedef of `C`).
fn class_of_ast_type(m: &Engine<'_>, ctx: &Context, t: ast::TypeId) -> Option<ClassId> {
    let e = m.e;
    let p = e.program;
    let TypeKind::Named { name, .. } = &p.unit(ctx.unit).ast.ty(t).kind else {
        return None;
    };
    let b = match name.len() {
        1 => p.lookup(ctx.library, name[0].sym)?,
        2 => p.lookup_prefixed(ctx.library, name[0].sym, name[1].sym)?,
        _ => return None,
    };
    class_of_element(m, b.getter?)
}

/// The class that a type name denotes, directly or through an alias.
fn class_of_element(m: &Engine<'_>, element: Element) -> Option<ClassId> {
    let e = m.e;
    match element {
        Element::Class(c) => Some(c),
        Element::Typedef(td) => {
            let tt = e.outline.typedefs.get(td.0 as usize)?.target_type;
            match e.table.get(tt) {
                dartforge_types::table::Type::Interface { class, .. }
                | dartforge_types::table::Type::ExtensionType { decl: class, .. } => Some(*class),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `C`, `p.C` or `C.name` (the parser does not tell an import prefix from a
/// named constructor in `new C.name()` / `factory X() = C.name`): the class
/// and the constructor name.
fn class_and_constructor<'n>(
    m: &Engine<'n>,
    ctx: &Context,
    t: ast::TypeId,
    constructor: Option<ast::Name>,
) -> Option<(ClassId, &'n str)> {
    let e = m.e;
    let p = e.program;
    let ctor_name = constructor.map(|n| e.interner.resolve(n.sym)).unwrap_or("");
    if let TypeKind::Named { name, .. } = &p.unit(ctx.unit).ast.ty(t).kind {
        // `C.name` and `p.C.name`, with `C` a class or an alias of one.
        let named = match &name[..] {
            [c, n] => Some((p.lookup(ctx.library, c.sym), n)),
            [q, c, n] => Some((p.lookup_prefixed(ctx.library, q.sym, c.sym), n)),
            _ => None,
        };
        if let Some((b, n)) = named
            && let Some(c) = b.and_then(|b| class_of_element(m, b.getter?))
        {
            return Some((c, e.interner.resolve(n.sym)));
        }
    }
    class_of_ast_type(m, ctx, t).map(|c| (c, ctor_name))
}

fn ast_type(m: &mut Engine<'_>, ctx: &Context, t: ast::TypeId) {
    let e = m.e;
    let p = e.program;
    let ta = p.unit(ctx.unit).ast.ty(t);
    match &ta.kind {
        TypeKind::Named { name, args } => {
            let b = match name.len() {
                1 => p.lookup(ctx.library, name[0].sym),
                2 => p.lookup_prefixed(ctx.library, name[0].sym, name[1].sym),
                _ => None,
            };
            if let Some(el) = b.and_then(|b| b.getter)
                && matches!(el, Element::Class(_) | Element::Typedef(_))
            {
                m.use_element(el);
            }
            for a in args.iter() {
                ast_type(m, ctx, *a);
            }
        }
        TypeKind::Void => {}
        TypeKind::Function {
            return_type,
            type_params,
            parameters,
        } => {
            if let Some(r) = return_type {
                ast_type(m, ctx, *r);
            }
            for tp in type_params.iter() {
                if let Some(b) = tp.bound {
                    ast_type(m, ctx, b);
                }
            }
            walk_parameters(m, ctx, parameters);
        }
        TypeKind::Record { positional, named } => {
            m.see_records();
            for x in positional.iter() {
                ast_type(m, ctx, *x);
            }
            for (_, x) in named.iter() {
                ast_type(m, ctx, *x);
            }
        }
    }
}

// ---------------------------------------------------------------- statements

fn walk_variables(m: &mut Engine<'_>, ctx: &Context, l: &ast::VariableList) {
    if let Some(t) = l.ty {
        ast_type(m, ctx, t);
    }
    for v in l.variables.iter() {
        if let Some(i) = v.initializer {
            expr(m, ctx, i);
        }
    }
}

fn for_in_target(m: &mut Engine<'_>, ctx: &Context, t: &ForInTarget, iterable: ExprId) {
    match t {
        ForInTarget::Declared { ty, .. } => {
            if let Some(t) = ty {
                ast_type(m, ctx, *t);
            }
        }
        ForInTarget::Pattern { pattern, .. } => walk_pattern(m, ctx, *pattern),
        ForInTarget::Expression(x) => {
            // `for (target in ...)` writes to the target (and reads it, if compound).
            write_to_target(m, ctx, *x);
            expr(m, ctx, *x);
        }
    }
    // `for-in` calls the iteration protocol (`kernel_impact.dart:906-918`),
    // with calls the AST does not have.
    iteration_protocol(m, ctx, Some(iterable));
}

/// The calls of the iteration protocol on `iterable`: `iterator` in the cone
/// of its static type and `moveNext`/`current` in that of `Iterator` (with
/// the SDK in the world; unrestricted for a `dynamic` or unknown iterable,
/// or with `DARTFORGE_JSPROD_ITERATION_CONE=0`).
fn iteration_protocol(m: &mut Engine<'_>, ctx: &Context, iterable: Option<ExprId>) {
    let receiver = iterable.and_then(|x| receiver_class(m, ctx, x));
    let iterator = m.core_class("Iterator");
    for s in ["iterator", "moveNext", "current"] {
        m.poison_name_str(s);
    }
    // A `JSArray` is iterated by the JavaScript `for-of` (the emitter's
    // form): its own `Symbol.iterator`, no Dart member. A list literal is a
    // `JSArray` whatever its static type.
    let literal = iterable.is_some_and(|x| {
        matches!(
            m.e.program.unit(ctx.unit).ast.expr(x).kind,
            ExprKind::List { .. }
        )
    });
    if m.include_sdk
        && (literal
            || receiver.is_some_and(|r| {
                let p = m.e.program;
                p.library(p.class(r).library).uri == "dart:_interceptors"
                    && m.e.interner.resolve(p.class(r).name) == "JSArray"
            }))
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_ITERATION_CONE")
            .is_none_or(|v| v != "0")
    {
        return;
    }
    match (receiver, iterator) {
        (Some(r), Some(i))
            if m.include_sdk
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_ITERATION_CONE")
                    .is_none_or(|v| v != "0") =>
        {
            m.new_selector_with_receiver("iterator", Some(r));
            m.new_selector_with_receiver("moveNext", Some(i));
            m.new_selector_with_receiver("current", Some(i));
        }
        _ => {
            for s in ["iterator", "moveNext", "current"] {
                m.new_selector(s);
            }
        }
    }
}

/// The class of the `receiver`'s static type, when known and nominal. `None`
/// is a dynamic or unknown receiver: the selector stays unrestricted (nothing
/// is ever pruned for lack of information).
fn receiver_class(m: &Engine<'_>, ctx: &Context, receiver: ExprId) -> Option<ClassId> {
    let u = m.e.bodies.units.get(ctx.unit.0 as usize)?;
    m.class_of_type(u.get_type(receiver)?)
}

/// The receiver cone of a member use (`x.name`, bare `name`):
///
/// * `x.name` with a static target (`C.name`, `p.name`) is not dispatch on an
///   instance — unrestricted, as before;
/// * `x.name` with a known `x: T` restricts to the cone of `T`;
/// * a bare `name` is an implicit `this.name`: the cone is the enclosing class
///   (top-level and static methods have no `this`, so `ctx.class` is `None`
///   and the selector stays unrestricted).
fn use_receiver(m: &Engine<'_>, ctx: &Context, id: ExprId) -> Option<ClassId> {
    let ast = &m.e.program.unit(ctx.unit).ast;
    match &ast.expr(id).kind {
        ExprKind::Property { target, .. } => {
            if static_target(m, ctx, *target).is_some() {
                return None;
            }
            // `super.s()` runs the superclass's implementation, but the static
            // type of the receiver `super` is the current class (`tipo_this`):
            // restricting by the type could prune the superclass at run time.
            // The cone is the class where the member resolved (static
            // dispatch).
            if matches!(&ast.expr(*target).kind, ExprKind::Super) {
                return m
                    .e
                    .bodies
                    .units
                    .get(ctx.unit.0 as usize)
                    .and_then(|u| u.get_resolved(id))
                    .and_then(|r| match r {
                        Resolved::Member { class, .. } => Some(*class),
                        _ => None,
                    });
            }
            receiver_class(m, ctx, *target)
        }
        ExprKind::Identifier(_) => {
            if ctx.no_this {
                None
            } else {
                ctx.class
            }
        }
        _ => None,
    }
}

/// What a bare `name` records as an instance selector: not every identifier
/// is dispatch on `this` — locals, parameters, types, top-level and statics
/// are not, and recording them (even restricted) would poison
/// `has_restriction` and block the verifier's fix-up in the classes outside the
/// cone. The resolution decides; without a resolution or with `dynamic`, the
/// earlier conservative choice (restricted to the enclosing class, or
/// unrestricted when dynamic).
enum NameTarget {
    Skip,
    Register(Option<ClassId>),
}

fn is_instance_member(m: &Engine<'_>, member: &MemberRef) -> bool {
    match member {
        MemberRef::Function(f) => {
            let f = m.e.program.function(*f);
            !f.static_ && (f.class.is_some() || f.extension.is_some())
        }
        MemberRef::Variable(v) => {
            let v = m.e.program.variable(*v);
            !v.static_ && (v.class.is_some() || v.extension.is_some())
        }
    }
}

fn name_target(m: &Engine<'_>, ctx: &Context, id: ExprId) -> NameTarget {
    let res =
        m.e.bodies
            .units
            .get(ctx.unit.0 as usize)
            .and_then(|u| u.get_resolved(id));
    match res {
        None => NameTarget::Register(if ctx.no_this { None } else { ctx.class }),
        Some(Resolved::Dynamic) => NameTarget::Register(None),
        Some(
            Resolved::Local(_)
            | Resolved::Parameter { .. }
            | Resolved::TypeParameter(_)
            | Resolved::Prefix(_)
            | Resolved::Constructor(_)
            | Resolved::ForwardedConstructor { .. }
            | Resolved::Element(_)
            | Resolved::ExtensionMember { .. },
        ) => NameTarget::Skip,
        Some(Resolved::Member { member, .. }) => {
            if is_instance_member(m, member) {
                NameTarget::Register(if ctx.no_this { None } else { ctx.class })
            } else {
                NameTarget::Skip
            }
        }
    }
}

/// A write use outside a simple `Assign` (`+=`, `++`, a `for-in` target):
/// records the write kind (`name_=`, the `instance_members` key) without
/// suppressing the read, which the normal walk records next. The cone is the
/// target's, by the same rule as for the use.
fn write_to_target(m: &mut Engine<'_>, ctx: &Context, lhs: ExprId) {
    let e = m.e;
    let ast = &e.program.unit(ctx.unit).ast;
    let from = e.program.unit(ctx.unit).library;
    // An extension accessor (`c.x += v` with `x` of an extension): the target
    // resolves to one of the pair, and both run — the getter and the setter
    // of that name, which are functions, not selectors.
    if let Some(Resolved::ExtensionMember { extension, member }) = e
        .bodies
        .units
        .get(ctx.unit.0 as usize)
        .and_then(|u| u.get_resolved(lhs))
    {
        let base = |f: FunctionElementId| {
            let name = e.interner.resolve(e.program.function(f).name);
            name.trim_end_matches('=').trim_end_matches('_').to_string()
        };
        let name = base(*member);
        let pair: Vec<FunctionElementId> = e
            .program
            .extension(*extension)
            .instance_members
            .values()
            .chain(e.program.extension(*extension).static_members.values())
            .copied()
            .filter(|&f| base(f) == name)
            .collect();
        for f in pair {
            m.use_function(f);
        }
    }
    // An accessor of an extension type, likewise.
    let of_extension_type = match &ast.expr(lhs).kind {
        ExprKind::Property { target, name, .. } => {
            extension_type_of(m, ctx, *target).map(|c| (c, name.sym))
        }
        ExprKind::Identifier(name) => ctx
            .class
            .filter(|&c| e.program.class(c).kind == ClassKind::ExtensionType)
            .map(|c| (c, name.sym)),
        _ => None,
    };
    if let Some((of, name)) = of_extension_type {
        let text = e.interner.resolve(name);
        use_extension_type_member(m, Some(of), text, from);
        use_extension_type_member(m, Some(of), &format!("{text}_="), from);
    }
    match &ast.expr(lhs).kind {
        ExprKind::Property { name, .. } => {
            let text = e.interner.resolve(name.sym);
            let receiver = use_receiver(m, ctx, lhs);
            m.new_selector_with_receiver(&format!("{text}_="), receiver);
        }
        ExprKind::Identifier(n) => {
            let sym = n.sym;
            let text = e.interner.resolve(sym).to_string();
            match name_target(m, ctx, lhs) {
                NameTarget::Register(r) => m.new_selector_with_receiver(&format!("{text}_="), r),
                NameTarget::Skip => {}
            }
        }
        // `a[i] += v` on an extension type: its operators are static
        // dispatch (`operator_member`), and the node resolves to the read
        // (`[]`) only. The write `[]=` (of the declaration or of a type it
        // implements) is used here, or nothing keeps it but an unrelated
        // `[]=` selector somewhere in the program.
        ExprKind::Index { target, .. } if extension_type_of(m, ctx, *target).is_some() => {
            let of = extension_type_of(m, ctx, *target);
            if use_extension_type_member(m, of, "[]=", from) && m.operators_by_selector() {
                let receiver = receiver_class(m, ctx, *target);
                m.new_selector_with_receiver("[]=", receiver);
            }
        }
        // `a[i] += v`, `a[i]++`: the read (`[]`) comes from the expression
        // itself.
        ExprKind::Index { target, .. } if m.operators_by_selector() => {
            let receiver = receiver_class(m, ctx, *target);
            m.new_selector_with_receiver("[]=", receiver);
        }
        _ => {}
    }
}

/// The extension type that is the static type of `x` ([`extension_type`]).
fn extension_type_of(m: &Engine<'_>, ctx: &Context, x: ExprId) -> Option<ClassId> {
    let t = m.e.bodies.units.get(ctx.unit.0 as usize)?.get_type(x)?;
    extension_type(m, t)
}

/// The extension type whose members a value of type `t` has: `t` itself, or the
/// bound of the type variable `t`, declared or promoted.
fn extension_type(m: &Engine<'_>, t: dartforge_types::table::TypeId) -> Option<ClassId> {
    use dartforge_types::table::Type;
    let mut current = t;
    let mut seen = Vec::new();
    loop {
        match m.e.table.get(current) {
            Type::ExtensionType { decl, .. } => return Some(*decl),
            Type::TypeParameter { param, .. } if !seen.contains(param) => {
                seen.push(*param);
                current = m.e.table.param(*param).bound;
            }
            Type::Intersection { bound, .. } => current = *bound,
            _ => return None,
        }
    }
}

/// `value(..)` on an extension type runs its `call`, a static function nothing else
/// names. (`call` of a class is always live.)
fn use_called_extension_type(m: &mut Engine<'_>, ctx: &Context, value: ExprId) {
    let of = extension_type_of(m, ctx, value);
    let from = m.e.program.unit(ctx.unit).library;
    use_extension_type_member(m, of, "call", from);
}

/// The members of extensions and of extension types that the call `e` runs through the
/// getters of its values. (`call` of a class is always live.)
fn use_called_values(m: &mut Engine<'_>, ctx: &Context, e: ExprId) {
    let program = m.e.program;
    let unit = m.e.bodies.units.get(ctx.unit.0 as usize);
    let Some(called) = unit.and_then(|u| u.called_values.get(&e)) else {
        return;
    };
    for value in &called.values {
        match &value.call {
            Some(Resolved::ExtensionMember { member, .. }) => m.use_function(*member),
            Some(
                call @ Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                },
            ) if call.is_extension_member(program) => m.use_function(*f),
            _ => {}
        }
    }
}

/// Uses the `call` of each extension type whose value becomes a function at
/// `id` without the source naming it: the conversion of the expression itself
/// (`void Function() f = value;`) and the one of a value that no expression has
/// (the element of a `for`-`in`, the result of `x op= e`) or that its operators
/// take (the index of `x[i] op= e`).
fn use_converted_call(m: &mut Engine<'_>, ctx: &Context, id: ExprId) {
    let Some(unit) = m.e.bodies.units.get(ctx.unit.0 as usize) else {
        return;
    };
    let converted = unit
        .implicit_calls
        .contains(&id)
        .then(|| unit.get_type(id))
        .flatten();
    let index = unit.index_functions.get(&id);
    let written = [
        unit.written_functions.get(&id),
        index.and_then(|f| f.read.as_ref()),
        index.and_then(|f| f.write.as_ref()),
    ];
    let written = written.into_iter().flatten().filter(|w| w.call);
    let from = m.e.program.unit(ctx.unit).library;
    for t in converted.into_iter().chain(written.map(|w| w.from)) {
        let of = extension_type(m, t);
        use_extension_type_member(m, of, "call", from);
    }
}

/// Uses the member `name` (an `instance_members` key) that an operation on a
/// receiver of the extension type `receiver` runs without naming it: the
/// declaration's own, or the one of an extension type it implements. Returns
/// whether the search reached an implemented class, whose member is dispatch by
/// selector. `from` is the library that writes the name: a private one of
/// another library is another member.
fn use_extension_type_member(
    m: &mut Engine<'_>,
    receiver: Option<ClassId>,
    name: &str,
    from: LibraryId,
) -> bool {
    let e = m.e;
    let mut selector = false;
    let mut seen = Vec::new();
    let mut pending: Vec<ClassId> = receiver.into_iter().collect();
    while let Some(c) = pending.pop() {
        if seen.contains(&c) {
            continue;
        }
        seen.push(c);
        let class = e.program.class(c);
        if class.kind != ClassKind::ExtensionType {
            selector = true;
            continue;
        }
        let found = class
            .instance_members
            .iter()
            .find(|(n, _)| e.interner.resolve(**n) == name)
            .map(|(_, f)| *f)
            .filter(|f| !name.starts_with('_') || e.program.function(*f).library == from);
        match found {
            Some(f) => m.use_function(f),
            None => pending.extend(class.interface_classes.iter().copied()),
        }
    }
    selector
}

/// The Dart name (the `instance_members` key) of a user-definable binary
/// operator.
fn binary_operator_name(op: ast::BinaryOp) -> Option<&'static str> {
    use ast::BinaryOp as B;
    Some(match op {
        B::Add => "+",
        B::Sub => "-",
        B::Mul => "*",
        B::Div => "/",
        B::TruncDiv => "~/",
        B::Rem => "%",
        B::Shl => "<<",
        B::Shr => ">>",
        B::UShr => ">>>",
        B::BitAnd => "&",
        B::BitOr => "|",
        B::BitXor => "^",
        B::Lt => "<",
        B::Gt => ">",
        B::LtEq => "<=",
        B::GtEq => ">=",
        // `==` is an `Object` member (universal); the rest are not operators
        // of a class.
        B::Eq | B::NotEq | B::And | B::Or | B::IfNull | B::NotBinary => return None,
    })
}

/// The class and nullability of the static type of `x` when it is an
/// interface type itself (not a type variable, a promotion or `dynamic`).
fn static_interface(m: &Engine<'_>, ctx: &Context, x: ExprId) -> Option<(ClassId, bool)> {
    let t = m.e.bodies.units.get(ctx.unit.0 as usize)?.get_type(x)?;
    match m.e.table.get(t) {
        dartforge_types::table::Type::Interface {
            class, nullable, ..
        } => Some((*class, *nullable)),
        _ => None,
    }
}

/// The `dart:core` function a production SDK patch provides for the call
/// `id` (`Object.hash(a, b)` → `_hash2`, `print(x)` → `_printLine`): the
/// emitter calls it instead of the static
/// (`dartforge_emit_js::arity_specialization` and
/// `print_line_specialization`, the same rules).
fn arity_specialization(
    m: &Engine<'_>,
    ctx: &Context,
    id: ExprId,
    a: &ast::Arguments,
) -> Option<FunctionElementId> {
    if !m.include_sdk || !a.type_args.is_empty() || a.args.iter().any(|x| x.name.is_some()) {
        return None;
    }
    let Callee::Direct(f) = callee_of(m, ctx, id) else {
        return None;
    };
    let p = m.e.program;
    let core = p.core?;
    let func = p.function(f);
    let n = a.args.len();
    // `print(x)` → `_printLine` (`dartforge_emit_js::print_line_specialization`).
    if func.library == core
        && func.class.is_none()
        && n == 1
        && m.e.interner.resolve(func.name) == "print"
    {
        return match p
            .library(core)
            .declared
            .get(&m.e.interner.lookup("_printLine")?)?
            .getter?
        {
            Element::Function(g) if p.function(g).library == core => Some(g),
            _ => None,
        };
    }
    let class = func.class?;
    if func.library != core
        || !func.static_
        || m.e.interner.resolve(p.class(class).name) != "Object"
        || m.e.interner.resolve(func.name) != "hash"
        || !(2..=20).contains(&n)
    {
        return None;
    }
    match p
        .library(core)
        .declared
        .get(&m.e.interner.lookup(&format!("_hash{n}"))?)?
        .getter?
    {
        Element::Function(g) if p.function(g).library == core => Some(g),
        _ => None,
    }
}

/// The receiver `x` of a call `x.toString()` that the production emitter
/// converts in place (`emit_js`'s `interpolation_part`): no arguments, not
/// null-aware, a non-nullable `String`, `int`, `double`, `num` or `bool`.
/// `DARTFORGE_JSPROD_STR_PRIMITIVES=0` (no `strNum` in the runtime) keeps
/// numbers and booleans as calls.
fn primitive_to_string(
    m: &Engine<'_>,
    ctx: &Context,
    target: ExprId,
    a: &ast::Arguments,
) -> Option<ExprId> {
    if !m.include_sdk || !a.args.is_empty() || !a.type_args.is_empty() {
        return None;
    }
    let ast = &m.e.program.unit(ctx.unit).ast;
    let ExprKind::Property {
        target: r,
        name,
        null_aware: false,
    } = &ast.expr(target).kind
    else {
        return None;
    };
    if m.e.interner.resolve(name.sym) != "toString" || matches!(ast.expr(*r).kind, ExprKind::Super)
    {
        return None;
    }
    let (c, nullable) = static_interface(m, ctx, *r)?;
    if nullable {
        return None;
    }
    let p = m.e.program;
    if Some(p.class(c).library) != p.core {
        return None;
    }
    match m.e.interner.resolve(p.class(c).name) {
        "String" => Some(*r),
        "int" | "double" | "num" | "bool" if m.str_num => Some(*r),
        _ => None,
    }
}

/// The receiver `s` of a call `s.startsWith(t)`, `endsWith`, `contains`,
/// `indexOf` or `lastIndexOf` that the production emitter writes as the
/// JavaScript method (`emit_js`'s `string_search_call`): one positional
/// argument, not null-aware, a non-nullable `String` receiver and argument.
/// `DARTFORGE_JSPROD_STRING_SEARCH=0` keeps the calls.
fn string_search_receiver(
    m: &Engine<'_>,
    ctx: &Context,
    target: ExprId,
    a: &ast::Arguments,
) -> Option<ExprId> {
    if !m.include_sdk
        || a.args.len() != 1
        || a.args[0].name.is_some()
        || !a.type_args.is_empty()
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_STRING_SEARCH")
            .is_some_and(|v| v == "0")
    {
        return None;
    }
    let ast = &m.e.program.unit(ctx.unit).ast;
    let ExprKind::Property {
        target: r,
        name,
        null_aware: false,
    } = &ast.expr(target).kind
    else {
        return None;
    };
    if !matches!(
        m.e.interner.resolve(name.sym),
        "startsWith" | "endsWith" | "contains" | "indexOf" | "lastIndexOf"
    ) || matches!(ast.expr(*r).kind, ExprKind::Super)
    {
        return None;
    }
    let p = m.e.program;
    let string = |x: ExprId| {
        static_interface(m, ctx, x).is_some_and(|(c, nullable)| {
            !nullable
                && Some(p.class(c).library) == p.core
                && m.e.interner.resolve(p.class(c).name) == "String"
        })
    };
    (string(*r) && string(a.args[0].value)).then_some(*r)
}

/// The receiver `i` when `id` is `i.isEven` or `i.isOdd` on a non-nullable
/// `int`, which the production emitter writes as the getter's body
/// (`emit_js`'s `parity_get`): only `i` is visited. `DARTFORGE_JSPROD_INT_PARITY=0` keeps the getters.
fn parity_getter(m: &Engine<'_>, ctx: &Context, id: ExprId) -> Option<ExprId> {
    if !m.include_sdk
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_INT_PARITY").is_some_and(|v| v == "0")
    {
        return None;
    }
    let ast = &m.e.program.unit(ctx.unit).ast;
    let ExprKind::Property {
        target,
        name,
        null_aware: false,
    } = &ast.expr(id).kind
    else {
        return None;
    };
    if !matches!(m.e.interner.resolve(name.sym), "isEven" | "isOdd")
        || matches!(ast.expr(*target).kind, ExprKind::Super)
    {
        return None;
    }
    let p = m.e.program;
    static_interface(m, ctx, *target)
        .is_some_and(|(c, nullable)| {
            !nullable
                && Some(p.class(c).library) == p.core
                && m.e.interner.resolve(p.class(c).name) == "int"
        })
        .then_some(*target)
}

/// Whether a value of class `c` is a JavaScript string, number or boolean
/// (`emit_js::ctx::Ctx::is_js_primitive`): `int`, `double`, `num`, `String`,
/// `bool` and their interceptors.
fn primitive_class(m: &Engine<'_>, c: ClassId) -> bool {
    let p = m.e.program;
    let name = m.e.interner.resolve(p.class(c).name);
    match p.library(p.class(c).library).uri.as_str() {
        "dart:core" => matches!(name, "int" | "double" | "num" | "String" | "bool"),
        "dart:_interceptors" => matches!(name, "JSNumber" | "JSString" | "JSBool"),
        _ => false,
    }
}

/// Whether a `JS()` *template* catches an exception and does anything with
/// it but rethrow (`catch (e) { …; throw e; }` keeps it in JavaScript).
fn catch_keeps_exception(t: &str) -> bool {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    for (p, _) in t.match_indices("catch") {
        let rest = &t[p + 5..];
        let Some(open) = rest.find('(') else {
            return true;
        };
        let Some(close) = rest.find(')') else {
            return true;
        };
        let var = rest[open + 1..close].trim();
        let Some(body_start) = rest[close..].find('{') else {
            return true;
        };
        let body = &rest[close + body_start + 1..];
        let mut depth = 1;
        let mut end = body.len();
        for (i, c) in body.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let body = body[..end].replace(&format!("throw {var}"), "");
        let b = body.as_bytes();
        let used = body.match_indices(var).any(|(i, _)| {
            (i == 0 || !word(b[i - 1])) && b.get(i + var.len()).is_none_or(|c| !word(*c))
        });
        if var.is_empty() || used {
            return true;
        }
    }
    false
}

/// Whether `c` is `String` of `dart:core`.
fn string_like(m: &Engine<'_>, c: Option<ClassId>) -> bool {
    let p = m.e.program;
    c.is_some_and(|c| {
        Some(p.class(c).library) == p.core && m.e.interner.resolve(p.class(c).name) == "String"
    })
}

/// Whether `c` is `int`, `double` or `num` of `dart:core`.
fn num_like(m: &Engine<'_>, c: Option<ClassId>) -> bool {
    let p = m.e.program;
    c.is_some_and(|c| {
        Some(p.class(c).library) == p.core
            && matches!(
                m.e.interner.resolve(p.class(c).name),
                "int" | "double" | "num"
            )
    })
}

/// `r` is an `int` literal the emitter takes as a shift count: written in
/// decimal, from 0 to 2^31 - 1 (`emit_js`'s `literal_shift`).
fn literal_shift(m: &Engine<'_>, ctx: &Context, r: ExprId) -> bool {
    let unit = m.e.program.unit(ctx.unit);
    let ExprKind::Int(span) = unit.ast.expr(r).kind else {
        return false;
    };
    let text = &unit.source[span.start..span.end];
    !text.is_empty()
        && !(text.len() > 1 && text.starts_with('0'))
        && text.bytes().all(|b| b.is_ascii_digit())
        && text.parse::<u32>().is_ok_and(|k| k <= 0x7fff_ffff)
}

/// `x` is an `int` literal, possibly negated (`-8`): the static type the
/// emitter sees is `int` even where the bodies record none.
fn int_literal(m: &Engine<'_>, ctx: &Context, x: ExprId) -> bool {
    let ast = &m.e.program.unit(ctx.unit).ast;
    match &ast.expr(x).kind {
        ExprKind::Int(_) => true,
        ExprKind::Parenthesized(y) => int_literal(m, ctx, *y),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => int_literal(m, ctx, *operand),
        _ => false,
    }
}

/// `r` is an `int` literal the emitter takes as a literal modulus: written in
/// decimal, from 1 to 2^31 - 1 (`emit_js`'s `literal_modulus`).
fn literal_modulo(m: &Engine<'_>, ctx: &Context, r: ExprId) -> bool {
    let unit = m.e.program.unit(ctx.unit);
    let ExprKind::Int(span) = unit.ast.expr(r).kind else {
        return false;
    };
    let text = &unit.source[span.start..span.end];
    !text.is_empty()
        && !text.starts_with('0')
        && text.bytes().all(|b| b.is_ascii_digit())
        && text
            .parse::<u32>()
            .is_ok_and(|k| (1..=0x7fff_ffff).contains(&k))
}

/// The selector of a binary operator applied to `left` (the receiver), with
/// [`Engine::operators_by_selector`]. The operators the emitter writes as
/// JavaScript operators on numbers (`emit_binop_values`: `+ - * / & | ^ < >
/// <= >=` with a number on the left and a number or `dynamic` on the right)
/// call no member and register nothing; `right` is `None` for `x++`/`x--`
/// (the `1` is an `int`). A use the analysis misses is still caught by the
/// text verifier.
fn operator_selector(
    m: &mut Engine<'_>,
    ctx: &Context,
    op: ast::BinaryOp,
    left: ExprId,
    right: Option<ExprId>,
) {
    if !m.operators_by_selector() {
        return;
    }
    let Some(name) = binary_operator_name(op) else {
        return;
    };
    use ast::BinaryOp as B;
    let receiver = receiver_class(m, ctx, left);
    // The emitter decides on the static type itself (`emit_binop_values`): a
    // type variable bounded by `num` still dispatches by symbol.
    let exact = static_interface(m, ctx, left);
    let inlined = matches!(
        op,
        B::Add
            | B::Sub
            | B::Mul
            | B::Div
            | B::BitAnd
            | B::BitOr
            | B::BitXor
            | B::Lt
            | B::Gt
            | B::LtEq
            | B::GtEq
    );
    // `i % k` with a non-nullable `int` and a positive literal `k`: the
    // emitter writes the Euclidean modulo inline (`emit_js`'s
    // `literal_modulus`).
    if op == B::Rem
        && m.include_sdk
        && right.is_some_and(|r| literal_modulo(m, ctx, r))
        && exact.is_some_and(|(c, nullable)| {
            !nullable
                && m.int_num.is_some_and(|(int, _)| int == c)
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LITERAL_MODULO")
                    .is_none_or(|v| v != "0")
        })
    {
        return;
    }
    // `i << k`, `i >> k`, `i >>> k` with a non-nullable `int` and a
    // non-negative literal count: the emitter writes the shift inline
    // (`emit_js`'s `literal_shift`).
    if matches!(op, B::Shl | B::Shr | B::UShr)
        && m.include_sdk
        && right.is_some_and(|r| literal_shift(m, ctx, r))
        && (exact
            .is_some_and(|(c, nullable)| !nullable && m.int_num.is_some_and(|(int, _)| int == c))
            || int_literal(m, ctx, left))
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LITERAL_SHIFTS")
            .is_none_or(|v| v != "0")
    {
        return;
    }
    // `s + x` with a (non-nullable: `+` is not callable on `String?`)
    // `String` on the left is the JavaScript `+` (`emit_binop_values`).
    if op == B::Add && exact.is_some_and(|(c, nullable)| !nullable && string_like(m, Some(c))) {
        return;
    }
    if inlined && exact.is_some_and(|(c, _)| num_like(m, Some(c))) {
        let right_ok = match right {
            None => true,
            Some(r) => {
                let ty =
                    m.e.bodies
                        .units
                        .get(ctx.unit.0 as usize)
                        .and_then(|u| u.get_type(r));
                ty.is_some_and(|t| {
                    matches!(m.e.table.get(t), dartforge_types::table::Type::Dynamic)
                }) || static_interface(m, ctx, r).is_some_and(|(c, _)| num_like(m, Some(c)))
            }
        };
        if right_ok {
            return;
        }
    }
    if receiver.is_none()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_SEL_WHY").is_some_and(|v| v == name)
    {
        let ty =
            m.e.bodies
                .units
                .get(ctx.unit.0 as usize)
                .and_then(|u| u.get_type(left));
        eprintln!(
            "[jsprod] operator {name}: left {:?} type {:?}",
            m.e.program.unit(ctx.unit).ast.expr(left).kind,
            ty.map(|t| m.e.table.get(t).clone())
        );
    }
    m.new_selector_with_receiver(name, receiver);
}

fn for_init(m: &mut Engine<'_>, ctx: &Context, i: &ForInit) {
    match i {
        ForInit::Variables(l) => walk_variables(m, ctx, l),
        ForInit::Expression(x) => expr(m, ctx, *x),
        ForInit::Pattern { pattern, value, .. } => {
            walk_pattern(m, ctx, *pattern);
            expr(m, ctx, *value);
        }
    }
}

fn stmt(m: &mut Engine<'_>, ctx: &Context, id: StmtId) {
    let e = m.e;
    let ast = &e.program.unit(ctx.unit).ast;
    match &ast.stmt(id).kind {
        StmtKind::Block(ss) => {
            for s in ss.iter() {
                stmt(m, ctx, *s);
                // What follows a statement that always leaves is dead, and
                // the emitter does not write it (`if (p == null) return;`
                // with `p` always null).
                if m.constants
                    .as_ref()
                    .is_some_and(|c| c.always_exits(ctx.unit, *s))
                {
                    break;
                }
            }
        }
        StmtKind::Variables(l) => walk_variables(m, ctx, l),
        StmtKind::PatternVariables { pattern, value, .. } => {
            walk_pattern(m, ctx, *pattern);
            expr(m, ctx, *value);
        }
        StmtKind::Function(f) => walk_function(m, ctx, *f),
        StmtKind::Expression(x) => expr(m, ctx, *x),
        StmtKind::If {
            condition,
            case_pattern: None,
            guard: None,
            then,
            else_,
        } if constant_condition(m, ctx, *condition).is_some() => {
            // Some backends keep the proven condition's evaluation. Retain its
            // getters and arguments while excluding only the dead branch.
            if m.preserve_constant_conditions {
                expr(m, ctx, *condition);
            }
            if constant_condition(m, ctx, *condition) == Some(true) {
                stmt(m, ctx, *then);
            } else if let Some(x) = else_ {
                stmt(m, ctx, *x);
            }
        }
        StmtKind::If {
            condition,
            case_pattern,
            guard,
            then,
            else_,
        } => {
            expr(m, ctx, *condition);
            if let Some(pp) = case_pattern {
                walk_pattern(m, ctx, *pp);
            }
            if let Some(g) = guard {
                expr(m, ctx, *g);
            }
            stmt(m, ctx, *then);
            if let Some(x) = else_ {
                stmt(m, ctx, *x);
            }
        }
        StmtKind::For {
            init,
            condition,
            updates,
            body,
            ..
        } => {
            if let Some(i) = init {
                for_init(m, ctx, i);
            }
            if let Some(c) = condition {
                expr(m, ctx, *c);
            }
            for u in updates.iter() {
                expr(m, ctx, *u);
            }
            stmt(m, ctx, *body);
        }
        StmtKind::ForIn {
            target,
            iterable,
            body,
            await_,
        } => {
            // `await for`: the emitter walks through a `StreamIterator`
            // (`moveNext`/`current`/`cancel`), calls that the AST does not have.
            if *await_ && m.include_sdk {
                for n in ["moveNext", "current", "cancel"] {
                    m.new_external_selector(n);
                }
            }
            for_in_target(m, ctx, target, *iterable);
            expr(m, ctx, *iterable);
            stmt(m, ctx, *body);
        }
        StmtKind::While { condition, body } | StmtKind::DoWhile { body, condition } => {
            expr(m, ctx, *condition);
            stmt(m, ctx, *body);
        }
        StmtKind::Switch { value, cases } => {
            expr(m, ctx, *value);
            // A case that never matches is not written, nor its body unless
            // an empty case before it falls into it (the emitter's rule,
            // `emit_js::body`).
            let mut falls = false;
            for c in cases.iter() {
                let dead = c.guard.is_none()
                    && c.pattern.is_some_and(|pp| {
                        m.constants
                            .as_ref()
                            .is_some_and(|k| k.dead_case(ctx.unit, pp))
                    });
                if dead && !falls {
                    continue;
                }
                if !dead {
                    if let Some(pp) = c.pattern {
                        walk_pattern(m, ctx, pp);
                    }
                    if let Some(g) = c.guard {
                        expr(m, ctx, g);
                    }
                }
                for s in c.body.iter() {
                    stmt(m, ctx, *s);
                }
                falls = c.body.is_empty() && (!dead || falls);
            }
        }
        StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Empty => {}
        StmtKind::Return(x) => {
            if let Some(x) = x {
                expr(m, ctx, *x);
            }
        }
        StmtKind::Yield { value, .. } => expr(m, ctx, *value),
        StmtKind::Try {
            body,
            catches,
            finally_,
        } => {
            stmt(m, ctx, *body);
            for c in catches.iter() {
                if let Some(t) = c.on_type {
                    ast_type(m, ctx, t);
                }
                stmt(m, ctx, c.body);
            }
            if let Some(f) = finally_ {
                stmt(m, ctx, *f);
            }
        }
        StmtKind::Labeled { body, .. } => stmt(m, ctx, *body),
        StmtKind::Assert { .. } if no_asserts(m) => {}
        StmtKind::Assert { condition, message } => {
            expr(m, ctx, *condition);
            if let Some(x) = message {
                expr(m, ctx, *x);
            }
        }
    }
}

// ---------------------------------------------------------------- patterns

/// Names of the variables declared in a pattern (`:x` in an object pattern is
/// the getter `x`).
fn variable_names(ast: &ast::Ast, p: PatternId, out: &mut Vec<dartforge_intern::SymbolId>) {
    match &ast.pattern(p).kind {
        PatternKind::Variable { name, .. } => out.push(name.sym),
        PatternKind::NullCheck(x)
        | PatternKind::NullAssert(x)
        | PatternKind::Parenthesized(x)
        | PatternKind::Cast { pattern: x, .. } => variable_names(ast, *x, out),
        PatternKind::Or(a, b) | PatternKind::And(a, b) => {
            variable_names(ast, *a, out);
            variable_names(ast, *b, out);
        }
        PatternKind::Wildcard { .. }
        | PatternKind::Constant(_)
        | PatternKind::Relational { .. }
        | PatternKind::List { .. }
        | PatternKind::Map { .. }
        | PatternKind::Record { .. }
        | PatternKind::Object { .. } => {}
    }
}

fn walk_pattern(m: &mut Engine<'_>, ctx: &Context, id: PatternId) {
    let e = m.e;
    let ast = &e.program.unit(ctx.unit).ast;
    match &ast.pattern(id).kind {
        PatternKind::Wildcard { ty } => {
            if let Some(t) = ty {
                ast_type(m, ctx, *t);
            }
        }
        PatternKind::Variable { ty, .. } => {
            if let Some(t) = ty {
                ast_type(m, ctx, *t);
            }
        }
        PatternKind::Constant(x) => {
            expr(m, ctx, *x);
            // `const == value` calls the constant's `==`: identity for a
            // string, number, `bool`, `null` or enum constant (none can
            // override it), which the emitter writes as `===`.
            let identity = m.include_sdk
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_PRIMITIVE_EQUALS")
                    .is_none_or(|v| v != "0")
                && (matches!(m.e.program.unit(ctx.unit).ast.expr(*x).kind, ExprKind::Null)
                    || static_interface(m, ctx, *x).is_some_and(|(c, nullable)| {
                        !nullable
                            && (primitive_class(m, c)
                                || m.e.program.class(c).kind == ClassKind::Enum)
                    }));
            if !identity {
                m.new_selector("==");
            }
        }
        PatternKind::Relational { op, value } => {
            let resolved = e
                .bodies
                .units
                .get(ctx.unit.0 as usize)
                .and_then(|u| u.relational_operators.get(&id));
            if let Some(r) = resolved.filter(|r| r.is_extension_member(e.program)) {
                apply_resolved(m, r, None);
            } else if m.operators_by_selector()
                && let Some(n) = binary_operator_name(*op)
            {
                m.new_selector(n);
            }
            expr(m, ctx, *value)
        }
        PatternKind::Or(a, b) | PatternKind::And(a, b) => {
            walk_pattern(m, ctx, *a);
            walk_pattern(m, ctx, *b);
        }
        PatternKind::NullCheck(x) | PatternKind::NullAssert(x) | PatternKind::Parenthesized(x) => {
            walk_pattern(m, ctx, *x)
        }
        PatternKind::Cast { pattern, ty } => {
            ast_type(m, ctx, *ty);
            walk_pattern(m, ctx, *pattern);
        }
        PatternKind::List {
            type_args,
            elements,
        } => {
            if m.operators_by_selector() {
                m.new_selector("[]");
            }
            for t in type_args.iter() {
                ast_type(m, ctx, *t);
            }
            for el in elements.iter() {
                match el {
                    ast::ListPatternElement::Pattern(x) => walk_pattern(m, ctx, *x),
                    ast::ListPatternElement::Rest(x) => {
                        if let Some(x) = x {
                            walk_pattern(m, ctx, *x);
                        }
                    }
                }
            }
        }
        PatternKind::Map {
            type_args, entries, ..
        } => {
            if m.operators_by_selector() {
                m.new_selector("[]");
            }
            for t in type_args.iter() {
                ast_type(m, ctx, *t);
            }
            for en in entries.iter() {
                expr(m, ctx, en.key);
                walk_pattern(m, ctx, en.value);
            }
        }
        PatternKind::Record { fields } => {
            for f in fields.iter() {
                walk_pattern(m, ctx, f.pattern);
            }
        }
        PatternKind::Object { ty, fields } => {
            ast_type(m, ctx, *ty);
            for f in fields.iter() {
                // A field of an object pattern reads the getter (or tears a
                // method off).
                match f.name {
                    Some(n) => {
                        let s = e.interner.resolve(n.sym);
                        m.read_name(n.sym);
                        m.new_selector(s);
                    }
                    None => {
                        let mut ns = Vec::new();
                        variable_names(ast, f.pattern, &mut ns);
                        for n in ns {
                            let s = e.interner.resolve(n);
                            m.read_name(n);
                            m.new_selector(s);
                        }
                    }
                }
                // A field that reads an extension member (`P(:var b)` with `b`
                // of an extension on `P`): the function itself, not a selector.
                if let Some(r) = e
                    .bodies
                    .units
                    .get(ctx.unit.0 as usize)
                    .and_then(|u| u.field_elements.get(&f.pattern))
                    .filter(|r| r.is_extension_member(e.program))
                {
                    apply_resolved(m, r, None);
                }
                walk_pattern(m, ctx, f.pattern);
            }
        }
    }
}

// ---------------------------------------------------------------- expressions

/// Whether `el` holds a spread, at any depth of `if` and `for`.
fn has_spread(el: &CollectionElement) -> bool {
    match el {
        CollectionElement::Spread { .. } => true,
        CollectionElement::If { then, else_, .. } => {
            has_spread(then) || else_.as_deref().is_some_and(has_spread)
        }
        CollectionElement::For { body, .. } | CollectionElement::ForIn { body, .. } => {
            has_spread(body)
        }
        CollectionElement::Expression(_)
        | CollectionElement::NullAwareExpression(_)
        | CollectionElement::MapEntry { .. } => false,
    }
}

fn walk_element(m: &mut Engine<'_>, ctx: &Context, el: &CollectionElement) {
    match el {
        CollectionElement::Expression(x) | CollectionElement::NullAwareExpression(x) => {
            expr(m, ctx, *x)
        }
        CollectionElement::MapEntry { key, value, .. } => {
            expr(m, ctx, *key);
            expr(m, ctx, *value);
        }
        CollectionElement::Spread { value, .. } => {
            expr(m, ctx, *value);
            // A spread of a map has no iterator: its own protocol stays
            // unrestricted.
            let iterable = m.core_class("Iterable");
            let of_iterable = receiver_class(m, ctx, *value)
                .zip(iterable)
                .is_some_and(|(r, i)| m.is_subclass_of(r, i));
            iteration_protocol(m, ctx, of_iterable.then_some(*value));
        }
        // As a statement `if`: a proven condition leaves only the live branch
        // (the emitter writes only it, `emit_collection_element`).
        CollectionElement::If {
            condition,
            case_pattern: None,
            guard: None,
            then,
            else_,
        } if constant_condition(m, ctx, *condition).is_some() => {
            if m.preserve_constant_conditions {
                expr(m, ctx, *condition);
            }
            if constant_condition(m, ctx, *condition) == Some(true) {
                walk_element(m, ctx, then);
            } else if let Some(x) = else_ {
                walk_element(m, ctx, x);
            }
        }
        CollectionElement::If {
            condition,
            case_pattern,
            guard,
            then,
            else_,
        } => {
            expr(m, ctx, *condition);
            if let Some(pp) = case_pattern {
                walk_pattern(m, ctx, *pp);
            }
            if let Some(g) = guard {
                expr(m, ctx, *g);
            }
            walk_element(m, ctx, then);
            if let Some(x) = else_ {
                walk_element(m, ctx, x);
            }
        }
        CollectionElement::For {
            init,
            condition,
            updates,
            body,
            ..
        } => {
            if let Some(i) = init {
                for_init(m, ctx, i);
            }
            if let Some(c) = condition {
                expr(m, ctx, *c);
            }
            for u in updates.iter() {
                expr(m, ctx, *u);
            }
            walk_element(m, ctx, body);
        }
        CollectionElement::ForIn {
            target,
            iterable,
            body,
            await_,
        } => {
            // `await for` in a literal: the same `StreamIterator` calls as
            // the statement.
            if *await_ && m.include_sdk {
                for n in ["moveNext", "current", "cancel"] {
                    m.new_external_selector(n);
                }
            }
            for_in_target(m, ctx, target, *iterable);
            expr(m, ctx, *iterable);
            walk_element(m, ctx, body);
        }
    }
}

/// The instance operator a binary expression or an increment resolved to,
/// with [`Engine::operators_by_selector`]: [`operator_selector`] records it
/// with the receiver's cone (or not at all, when the emitter writes a
/// JavaScript operator), so the resolution must not record it again without
/// a cone. `DARTFORGE_JSPROD_OPERATOR_RESOLVED=0` records it anyway.
fn operator_member(
    m: &Engine<'_>,
    ctx: &Context,
    ast: &ast::Ast,
    id: ExprId,
    r: &Resolved,
) -> bool {
    let Resolved::Member {
        member: MemberRef::Function(f),
        ..
    } = r
    else {
        return false;
    };
    // An extension type's operator is static dispatch: it lives through the
    // resolution, never by selector.
    let func = m.e.program.function(*f);
    if !m.operators_by_selector()
        || func.static_
        || func.extension.is_some()
        || func
            .class
            .is_none_or(|c| m.e.program.class(c).kind == ClassKind::ExtensionType)
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_OPERATOR_RESOLVED")
            .is_some_and(|v| v == "0")
    {
        return false;
    }
    match &ast.expr(id).kind {
        // `x == null` is the JavaScript `== null`, and a non-nullable string,
        // number or `bool` on the left is compared by identity
        // (`emit_js::expr::Emitter::emit_equals`): no `==` is called.
        ExprKind::Binary {
            op: ast::BinaryOp::Eq | ast::BinaryOp::NotEq,
            left,
            right,
        } => {
            if dartforge_elements::env_switch!("DARTFORGE_JSPROD_PRIMITIVE_EQUALS")
                .is_some_and(|v| v == "0")
            {
                return false;
            }
            let ty = |x: ExprId| {
                m.e.bodies
                    .units
                    .get(ctx.unit.0 as usize)
                    .and_then(|u| u.get_type(x))
                    .map(|t| m.e.table.get(t))
            };
            let null = |x: ExprId| {
                matches!(ast.expr(x).kind, ExprKind::Null)
                    || matches!(ty(x), Some(dartforge_types::table::Type::Null))
            };
            null(*left)
                || null(*right)
                || static_interface(m, ctx, *left)
                    .is_some_and(|(c, nullable)| !nullable && primitive_class(m, c))
        }
        ExprKind::Binary { op, .. } => binary_operator_name(*op).is_some(),
        ExprKind::Unary { op, .. } => matches!(
            op,
            UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec
        ),
        ExprKind::Assign {
            op: AssignOp::Compound(bop),
            ..
        } => binary_operator_name(*bop).is_some(),
        _ => false,
    }
}

fn apply_resolved(m: &mut Engine<'_>, r: &Resolved, receiver: Option<ClassId>) {
    match r {
        Resolved::Element(el) => m.use_element(*el),
        Resolved::Member { member, .. } => match member {
            MemberRef::Function(f) => m.use_function_with_receiver(*f, receiver),
            MemberRef::Variable(v) => m.use_variable_with_receiver(*v, receiver),
        },
        Resolved::ExtensionMember { member, .. } => m.use_function(*member),
        Resolved::Constructor(f) => m.use_constructor(*f, false),
        Resolved::ForwardedConstructor {
            application,
            constructor,
        } => {
            let name = m.name(m.e.program.function(*constructor).name).to_string();
            m.create(*application, &name, false);
        }
        Resolved::Local(_)
        | Resolved::Parameter { .. }
        | Resolved::TypeParameter(_)
        | Resolved::Prefix(_)
        | Resolved::Dynamic => {}
    }
}

/// What `prefix` denotes when it is to the left of `.`: a class or an alias of one
/// (statics and named constructors), an extension (statics) or an import prefix.
fn static_target(m: &Engine<'_>, ctx: &Context, prefix: ExprId) -> Option<StaticTarget> {
    let e = m.e;
    let p = e.program;
    let ast = &p.unit(ctx.unit).ast;
    let body_unit = e.bodies.units.get(ctx.unit.0 as usize);
    match &ast.expr(prefix).kind {
        ExprKind::Identifier(n) => {
            match body_unit.and_then(|u| u.get_resolved(prefix)) {
                // They hide a class, an extension or a prefix of the same name.
                Some(
                    Resolved::Local(_)
                    | Resolved::Parameter { .. }
                    | Resolved::TypeParameter(_)
                    | Resolved::Member { .. }
                    | Resolved::ExtensionMember { .. },
                ) => return None,
                Some(Resolved::Element(Element::Class(c))) => return Some(StaticTarget::Class(*c)),
                Some(Resolved::Element(Element::Extension(x))) => {
                    return Some(StaticTarget::Extension(*x));
                }
                Some(Resolved::Prefix(_)) => return Some(StaticTarget::Prefix(n.sym)),
                _ => {}
            }
            match p.lookup(ctx.library, n.sym).and_then(|b| b.getter)? {
                Element::Extension(x) => Some(StaticTarget::Extension(x)),
                Element::Prefix(..) => Some(StaticTarget::Prefix(n.sym)),
                element => class_of_element(m, element).map(StaticTarget::Class),
            }
        }
        // `C<int>.new`, `p.C<T>.name`
        ExprKind::TypeArguments { target, .. } => static_target(m, ctx, *target),
        ExprKind::Property { target, name, .. } => {
            let Some(StaticTarget::Prefix(pre)) = static_target(m, ctx, *target) else {
                return None;
            };
            match p
                .lookup_prefixed(ctx.library, pre, name.sym)
                .and_then(|b| b.getter)?
            {
                Element::Extension(x) => Some(StaticTarget::Extension(x)),
                element => class_of_element(m, element).map(StaticTarget::Class),
            }
        }
        _ => None,
    }
}

/// `target.name` with a static target.
fn static_member(
    m: &mut Engine<'_>,
    ctx: &Context,
    target: StaticTarget,
    name: dartforge_intern::SymbolId,
    tearoff: bool,
) {
    let e = m.e;
    let p = e.program;
    let text = e.interner.resolve(name);
    let setter = e.interner.lookup(&format!("{text}_="));
    match target {
        StaticTarget::Class(c) => {
            m.mark_type(c);
            let class = p.class(c);
            let mut fs: Vec<FunctionElementId> = Vec::new();
            fs.extend(class.static_members.get(&name).copied());
            if let Some(s) = setter {
                fs.extend(class.static_members.get(&s).copied());
            }
            // A static member is no constructor: a class that declares none
            // ([`Engine::create`]) is not made by `C.name(..)`, and its object is not
            // needed here.
            let constructor = fs.is_empty();
            for f in fs {
                m.use_function(f);
            }
            // An enum constant (`.azul` as a dot shorthand) lives one by one.
            let constants: Vec<VariableId> = class
                .enum_constants
                .iter()
                .copied()
                .filter(|v| p.variable(*v).name == name)
                .collect();
            for v in constants {
                m.use_variable(v);
            }
            // A call (`C.name(..)`) or a tearoff (`C.name` without a call):
            // only the tearoff cites the static `_#name#tearOff`.
            if constructor {
                m.create(c, text, tearoff);
                if tearoff {
                    m.use_constructor_function(c, text);
                }
            }
        }
        StaticTarget::Extension(x) => m.use_extension_static(x, name),
        StaticTarget::Prefix(pre) => {
            if let Some(b) = p.lookup_prefixed(ctx.library, pre, name) {
                for el in [b.getter, b.setter].into_iter().flatten() {
                    m.use_element(el);
                }
            }
        }
    }
}

/// The prefix of an `import … deferred` of the context's library that `x` is.
fn deferred_prefix(m: &Engine<'_>, ctx: &Context, x: ExprId) -> Option<SymbolId> {
    let p = m.e.program;
    let ExprKind::Identifier(n) = &p.unit(ctx.unit).ast.expr(x).kind else {
        return None;
    };
    (matches!(static_target(m, ctx, x), Some(StaticTarget::Prefix(_)))
        && (p.library(ctx.library).imports.iter()).any(|i| i.deferred && i.prefix == Some(n.sym)))
    .then_some(n.sym)
}

/// While [`Engine::edges`] is recorded: notes the element of a deferred access
/// (`p.x`, `p.f(…)`, `new p.C(…)`), which is then traversed as usual. The
/// importing library and the prefix, when `id` is one.
fn deferred_seen(m: &mut Engine<'_>, ctx: &Context, id: ExprId) -> Option<(LibraryId, SymbolId)> {
    let p = m.e.program;
    let ast = &p.unit(ctx.unit).ast;
    let member = |m: &Engine<'_>, x: ExprId| match &ast.expr(x).kind {
        ExprKind::Property { target, name, .. } => deferred_prefix(m, ctx, *target)
            .filter(|_| m.e.interner.resolve(name.sym) != "loadLibrary")
            .map(|prefix| (prefix, name.sym)),
        _ => None,
    };
    let (prefix, name) = match &ast.expr(id).kind {
        ExprKind::Property { .. } => member(m, id)?,
        // The callee is walked next, and noted there.
        ExprKind::Call { target, .. } => {
            let (prefix, _) = member(m, unwrapped_callee(ast, *target))?;
            return Some((ctx.library, prefix));
        }
        ExprKind::InstanceCreation { ty, .. } => match &ast.ty(*ty).kind {
            TypeKind::Named { name, .. }
                if name.len() == 2
                    && (p.library(ctx.library).imports.iter())
                        .any(|i| i.deferred && i.prefix == Some(name[0].sym)) =>
            {
                (name[0].sym, name[1].sym)
            }
            _ => return None,
        },
        _ => return None,
    };
    if let Some(b) = p.lookup_prefixed(ctx.library, prefix, name) {
        for el in [b.getter, b.setter].into_iter().flatten() {
            m.deferred_seen.push((ctx.library, prefix, el));
        }
    }
    Some((ctx.library, prefix))
}

/// With [`Engine::split_deferred`]: a read, call or creation through a deferred
/// prefix (`p.x`, `p.f(…)`, `new p.C(…)`) is recorded with its element, its
/// arguments are walked (they run in the importing code) and its target is
/// not. `p.loadLibrary()` is no access.
fn deferred_entry(m: &mut Engine<'_>, ctx: &Context, id: ExprId) -> bool {
    let p = m.e.program;
    let ast = &p.unit(ctx.unit).ast;
    let access = |m: &Engine<'_>, x: ExprId| -> Option<(SymbolId, SymbolId)> {
        let ExprKind::Property { target, name, .. } = &ast.expr(x).kind else {
            return None;
        };
        let prefix = deferred_prefix(m, ctx, *target)?;
        (m.e.interner.resolve(name.sym) != "loadLibrary").then_some((prefix, name.sym))
    };
    let (prefix, name, arguments) = match &ast.expr(id).kind {
        ExprKind::Property { .. } => match access(m, id) {
            Some((prefix, name)) => (prefix, name, None),
            None => return false,
        },
        ExprKind::Call { target, arguments } => match access(m, unwrapped_callee(ast, *target)) {
            Some((prefix, name)) => {
                use_called_extension_type(m, ctx, *target);
                use_called_values(m, ctx, id);
                (prefix, name, Some(arguments))
            }
            None => return false,
        },
        ExprKind::InstanceCreation { ty, arguments, .. } => match &ast.ty(*ty).kind {
            TypeKind::Named { name, .. }
                if name.len() == 2
                    && (p.library(ctx.library).imports.iter())
                        .any(|i| i.deferred && i.prefix == Some(name[0].sym)) =>
            {
                (name[0].sym, name[1].sym, Some(arguments))
            }
            _ => return false,
        },
        _ => return false,
    };
    if let Some(b) = p.lookup_prefixed(ctx.library, prefix, name) {
        for el in [b.getter, b.setter].into_iter().flatten() {
            m.deferred_entries.push((ctx.library, prefix, el));
        }
    }
    if let Some(arguments) = arguments {
        walk_arguments(m, ctx, arguments);
    }
    true
}

/// `assert`s disabled in the production profile.
fn no_asserts(m: &Engine<'_>) -> bool {
    m.constants.as_ref().is_some_and(|c| c.without_asserts())
}

/// Is the condition `x` constant (`constants.rs`)? Only for the forms that
/// the emitter also folds (identifier, property, `!`, `&&`, `||`,
/// parentheses), including literal booleans so dead branches create no
/// strong edge that could incorrectly retain a weak target.
pub(crate) fn constant_condition(m: &Engine<'_>, ctx: &Context, x: ExprId) -> Option<bool> {
    match &m.e.program.unit(ctx.unit).ast.expr(x).kind {
        ExprKind::Bool(value) => Some(*value),
        ExprKind::Identifier(_)
        | ExprKind::Property { .. }
        | ExprKind::Unary { .. }
        | ExprKind::Binary { .. }
        | ExprKind::Is { .. }
        | ExprKind::Call { .. }
        | ExprKind::Parenthesized(_) => m.constants.as_ref()?.bool_of(ctx.unit, x),
        _ => None,
    }
}

fn expr(m: &mut Engine<'_>, ctx: &Context, id: ExprId) {
    if m.elided_const_initializers.contains(&(ctx.unit, id)) {
        return;
    }
    if let Some(&target) = m.weak_calls.get(&(ctx.unit, id)) {
        m.use_weakly(target);
        if let Some(body) = m.e.bodies.units.get(ctx.unit.0 as usize) {
            if let Some(ty) = body.get_type(id) {
                m.visit_type(ty);
            }
            let ast = &m.e.program.unit(ctx.unit).ast;
            if let ExprKind::Call { arguments, .. } = &ast.expr(id).kind
                && let Some(argument) = arguments.args.first()
                && let Some(ty) = body.get_type(argument.value)
            {
                m.visit_type(ty);
            }
        }
        return;
    }

    if !m.preserve_constant_conditions && constant_condition(m, ctx, id).is_some() {
        return;
    }
    // Before a deferred access: the importing code converts the value it gives.
    use_converted_call(m, ctx, id);
    if m.split_deferred && deferred_entry(m, ctx, id) {
        return;
    }
    if m.edges.is_some() {
        let access = deferred_seen(m, ctx, id);
        let outer = std::mem::replace(&mut m.in_deferred_access, access);
        uses(m, ctx, id);
        m.in_deferred_access = outer;
        return;
    }
    uses(m, ctx, id);
}

/// What the expression `id` uses, the expressions inside it included.
fn uses(m: &mut Engine<'_>, ctx: &Context, id: ExprId) {
    if let Some(receiver) = parity_getter(m, ctx, id) {
        expr(m, ctx, receiver);
        return;
    }
    let e = m.e;
    let p = e.program;
    let ast = &p.unit(ctx.unit).ast;
    // The receiver cone, when the use is dispatch on an instance with a known
    // static type: it applies to the `Resolved` (which does not carry the
    // receiver type) and to the written name (which is independent of the
    // resolution).
    let receiver = use_receiver(m, ctx, id);
    // A call or a creation: its arguments go to the callee's table, and the
    // callee may be used (`Resolved`, the target) without being poisoned.
    if let ExprKind::Call { arguments, .. } | ExprKind::InstanceCreation { arguments, .. } =
        &ast.expr(id).kind
    {
        let callee = callee_of(m, ctx, id);
        if m.params.is_some() {
            record_arguments(m, ctx, &callee, arguments);
            set_permit(
                m,
                match callee {
                    Callee::Direct(f) => Some(f),
                    _ => None,
                },
            );
        }
        // A wrapper tears off methods and reads and writes accessors
        // through the static Dart type, with arguments supplied by JS.
        if let Callee::Direct(f) = callee
            && let Some(unit) = e.bodies.units.get(ctx.unit.0 as usize)
            && let Some(export) = dartforge_types::js_export::resolve(
                p,
                e.interner,
                e.table,
                e.outline,
                unit,
                f,
                arguments,
                || {
                    m.js_annotations.get_or_init(|| {
                        dartforge_types::js_annotations::Annotations::read(
                            p, e.interner, e.table, e.outline, e.bodies, false,
                        )
                    })
                },
                false,
            )
        {
            for member in export.members {
                m.poison_function(member.id);
                m.use_function_with_receiver(member.id, Some(export.class));
            }
        }
    }
    if let Some(u) = e.bodies.units.get(ctx.unit.0 as usize) {
        if let Some(t) = u.get_type(id) {
            m.visit_type(t);
        }
        if let Some((r, _)) = u.compound_extension_members.get(&id) {
            // The `[]=` of an index is called on what is before the `[`.
            let receiver = match &ast.expr(id).kind {
                ExprKind::Index { target, .. } => receiver_class(m, ctx, *target),
                _ => receiver,
            };
            apply_resolved(m, r, receiver);
        }
        if let Some(r) = u.get_resolved(id)
            && !operator_member(m, ctx, ast, id, r)
        {
            let r = r.clone();
            apply_resolved(m, &r, receiver);
        }
    }
    match &ast.expr(id).kind {
        ExprKind::Int(_)
        | ExprKind::Double(_)
        | ExprKind::Bool(_)
        | ExprKind::Null
        | ExprKind::Symbol(_)
        | ExprKind::This
        | ExprKind::Super
        | ExprKind::CascadeTarget
        | ExprKind::Rethrow => {}
        ExprKind::String(lit) => {
            for part in lit.parts.iter() {
                match part {
                    StringPart::Text(_) => {}
                    StringPart::Interpolation(x) => expr(m, ctx, *x),
                }
            }
        }
        ExprKind::Identifier(n) => {
            // A bare `name` may be an implicit `this.name`. In the target of
            // a simple `Assign` it is a write (`name_=`, the setter's key in
            // `instance_members`); otherwise, a read. It only becomes an
            // instance selector on real dispatch (see `name_target`); the rest
            // (local, top-level, static) lives through the `Resolved` and
            // through `use_name`, below.
            let write = if m.write_target == Some(id) {
                m.write_target = None;
                true
            } else {
                false
            };
            let s = e.interner.resolve(n.sym);
            let key = if write {
                format!("{s}_=")
            } else {
                s.to_string()
            };
            match name_target(m, ctx, id) {
                NameTarget::Register(r) => {
                    m.new_selector_with_receiver(&key, r);
                    if !write && m.invoked != Some(id) && may_tear_off(m, ctx, id) {
                        m.read_name(n.sym);
                    }
                }
                NameTarget::Skip => {}
            }
            // A local or a parameter shadows the statics and top-level
            // members with its name (`int hash = …` in `Object.hashAll` is
            // not `Object.hash`); the fallback by name is for the rest.
            let local = m.local_names_resolved()
                && e.bodies
                    .units
                    .get(ctx.unit.0 as usize)
                    .and_then(|u| u.get_resolved(id))
                    .is_some_and(|r| matches!(r, Resolved::Local(_) | Resolved::Parameter { .. }));
            if !local {
                m.use_name(ctx, n.sym);
            }
        }
        ExprKind::Parenthesized(x) | ExprKind::Await(x) | ExprKind::Throw(x) => expr(m, ctx, *x),
        ExprKind::List {
            type_args,
            elements,
            ..
        }
        | ExprKind::SetOrMap {
            type_args,
            elements,
            ..
        } => {
            for t in type_args.iter() {
                ast_type(m, ctx, *t);
            }
            for el in elements.iter() {
                walk_element(m, ctx, el);
            }
            // With the SDK in the world: a literal with `if`/`for`/`...` is
            // built by the emitter with `set.add(v)` and `map[$_set](k, v)` over
            // the implementation (`LinkedHashSet`/`LinkedMap`), with no AST node.
            if m.include_sdk
                && matches!(&ast.expr(id).kind, ExprKind::SetOrMap { .. })
                && elements.iter().any(|x| {
                    !matches!(
                        x,
                        CollectionElement::Expression(_) | CollectionElement::MapEntry { .. }
                    )
                })
            {
                m.new_external_selector("add");
                m.new_external_selector("[]=");
                // A map spread that needs no conversion is `map.addAll(m)`
                // (JS401); `addAll` of a set stays with it, a small excess.
                if elements.iter().any(has_spread) {
                    m.new_external_selector("addAll");
                }
            }
        }
        ExprKind::Record {
            positional, named, ..
        } => {
            m.see_records();
            for x in positional.iter() {
                expr(m, ctx, *x);
            }
            for (_, x) in named.iter() {
                expr(m, ctx, *x);
            }
        }
        ExprKind::InstanceCreation {
            ty,
            constructor,
            arguments,
            ..
        } => {
            ast_type(m, ctx, *ty);
            if let Some((c, ctor_name)) = class_and_constructor(m, ctx, *ty, *constructor) {
                m.create(c, ctor_name, false);
            }
            set_permit(m, None);
            walk_arguments(m, ctx, arguments);
        }
        ExprKind::FunctionExpression(f) => walk_function(m, ctx, *f),
        ExprKind::Property { target, name, .. } => {
            // In the target of a simple `Assign` it is a write (`name_=`, the
            // setter's key in `instance_members`); otherwise, a read or a
            // call. The receiver is still a read, and the `Resolved` (which
            // already tells the getter from the setter) still applies. The
            // cone is the receiver's (`receiver`, above). A static access
            // (`C.name`, `prefix.name`) is no dispatch: it records no
            // selector (`static_member`, below, keeps the target live).
            let is_static = m.static_access_selectors() && static_target(m, ctx, *target).is_some();
            if is_static {
                if m.write_target == Some(id) {
                    m.write_target = None;
                }
            } else if m.write_target == Some(id) {
                m.write_target = None;
                let s = e.interner.resolve(name.sym);
                m.new_selector_with_receiver(&format!("{s}_="), receiver);
            } else {
                let s = e.interner.resolve(name.sym);
                m.new_selector_with_receiver(s, receiver);
                // A read that is not the callee may tear the method off.
                if m.invoked != Some(id) && may_tear_off(m, ctx, id) {
                    m.read_name(name.sym);
                }
            }
            let is_call = m.call_target == Some(id);
            m.call_target = None;
            if let Some(a) = static_target(m, ctx, *target) {
                static_member(m, ctx, a, name.sym, !is_call);
            }
            expr(m, ctx, *target);
        }
        ExprKind::Index { target, index, .. } => {
            if m.operators_by_selector() {
                let receiver = receiver_class(m, ctx, *target);
                if m.write_target == Some(id) {
                    m.write_target = None;
                    m.new_selector_with_receiver("[]=", receiver);
                } else {
                    m.new_selector_with_receiver("[]", receiver);
                }
            }
            expr(m, ctx, *target);
            expr(m, ctx, *index);
        }
        // Dot shorthand (3.10): `.name` is `D.name`, with `D` recorded by
        // `types` in `Resolved` (docs/VERSOES-LINGUAGEM.md §4.3). Where
        // `types` does not reach (`switch` patterns), every declaration that
        // has a static, an enum constant or a constructor with that name
        // counts: more live, never less.
        ExprKind::DotShorthand { name, .. } => {
            let resolved = e
                .bodies
                .units
                .get(ctx.unit.0 as usize)
                .and_then(|u| u.get_resolved(id))
                .and_then(|r| match r {
                    Resolved::Element(Element::Class(c)) => Some(*c),
                    _ => None,
                });
            let classes: Vec<ClassId> = match resolved {
                Some(c) => vec![c],
                None => {
                    let text = e.interner.resolve(name.sym);
                    let ctor_key = if text == "new" {
                        e.interner.lookup("")
                    } else {
                        Some(name.sym)
                    };
                    (0..p.classes.len() as u32)
                        .map(ClassId)
                        .filter(|&c| {
                            let k = p.class(c);
                            k.static_members.contains_key(&name.sym)
                                || k.enum_constants
                                    .iter()
                                    .any(|v| p.variable(*v).name == name.sym)
                                || ctor_key
                                    .is_some_and(|s| p.constructor_or_forwarded(c, s).is_some())
                        })
                        .collect()
                }
            };
            for c in classes {
                static_member(m, ctx, StaticTarget::Class(c), name.sym, true);
            }
        }
        ExprKind::Call { target, arguments } => {
            // `C(..)` / `p.C(..)` without `new`: creation through the unnamed constructor.
            if let Some(StaticTarget::Class(c)) = static_target(m, ctx, *target) {
                m.create(c, "", false);
            }
            use_called_extension_type(m, ctx, *target);
            use_called_values(m, ctx, id);
            // SDK: `JS_CLASS_REF(C)` hands the class to a JS *template*, which
            // extends or constructs it (`class _Record extends #`, `new #(…)`):
            // the class counts as instantiated.
            if m.e.program.library(ctx.library).is_sdk {
                let ast = &m.e.program.unit(ctx.unit).ast;
                let callee = match &ast.expr(*target).kind {
                    ExprKind::Identifier(n) => Some(n.sym),
                    ExprKind::Property { name, .. } => Some(name.sym),
                    _ => None,
                };
                // `extensionSymbol('toString')`: the runtime calls that
                // `Object` member on an unknown receiver.
                if m.include_sdk
                    && callee.is_some_and(|s| m.e.interner.resolve(s) == "extensionSymbol")
                    && let Some(a) = arguments.args.first()
                    && let ExprKind::String(lit) = &ast.expr(a.value).kind
                    && let Some(v) = lit.constant_value()
                {
                    m.runtime_object_selector(&v.to_string_lossy());
                }
                // `JS('', '#.moveNext()', it)`: the member name written in the
                // *template* is called on an untyped receiver — an
                // unrestricted selector, of both kinds.
                if m.include_sdk && callee.is_some_and(|s| m.e.interner.resolve(s) == "JS") {
                    compared_class_refs(m, ctx, arguments);
                    // `JS('creates:_Response;', '#.fetch(#, #)', …)`: the
                    // native classes of the type string come from the
                    // browser, without a `new` in Dart.
                    if let Some(a) = arguments.args.first()
                        && let ExprKind::String(lit) = &ast.expr(a.value).kind
                        && let Some(spec) = lit.constant_value()
                    {
                        for c in crate::native_spec_classes(
                            &m.e,
                            &m.natives,
                            ctx.library,
                            &spec.to_string_lossy(),
                        ) {
                            m.mark_type(c);
                        }
                    }
                    if let Some(a) = arguments.args.get(1)
                        && let ExprKind::String(lit) = &ast.expr(a.value).kind
                    {
                        let mut names: Vec<(String, Option<usize>)> = Vec::new();
                        for part in lit.parts.iter() {
                            if let StringPart::Text(t) = part {
                                let t = t.to_string_lossy();
                                // Every word of the *template* is a JS name (property, object
                                // key, global): property renaming does not touch it.
                                m.record_js_words(&t);
                                // A template's own `catch` that does more than
                                // rethrow hands its exception to Dart code.
                                if catch_keeps_exception(&t) {
                                    m.open_js_errors();
                                }
                                let b = t.as_bytes();
                                for (i, _) in t.match_indices('.') {
                                    let start = i + 1;
                                    let mut f = start;
                                    while f < b.len()
                                        && (b[f].is_ascii_alphanumeric()
                                            || b[f] == b'_'
                                            || b[f] == b'$')
                                    {
                                        f += 1;
                                    }
                                    if f > start && !b[start].is_ascii_digit() {
                                        names.push((
                                            t[start..f].to_string(),
                                            template_arity(&t[f..]),
                                        ));
                                    }
                                }
                            }
                        }
                        for (n, arity) in names {
                            if crate::is_js_function_method(&n) {
                                continue;
                            }
                            // `#.name(a, b)` calls the member with that many
                            // positional arguments of unknown value; any other
                            // use may tear it off.
                            match (arity, m.e.interner.lookup(&n)) {
                                (Some(k), Some(sym)) => {
                                    m.record_call(&Callee::Name(sym), &vec![Value::Top; k], &[]);
                                }
                                _ => m.read_name_str(&n),
                            }
                            if arity.is_some() {
                                m.new_template_call(&n);
                            } else {
                                m.new_template_selector(&n);
                            }
                        }
                    }
                }
            }
            // `x.isA<T>()` from `dart:js_interop` is lowered by the emitter to
            // `JSAnyUtilityExtension|instanceOfString(x, "T")`, or in Dart 3.14
            // to the functions of the library that check it.
            if m.include_sdk {
                let target_ast = &m.e.program.unit(ctx.unit).ast;
                let real_target = match &target_ast.expr(*target).kind {
                    ExprKind::TypeArguments { target: t, .. } => *t,
                    _ => *target,
                };
                if let ExprKind::Property { name, .. } = &target_ast.expr(real_target).kind
                    && m.e.interner.resolve(name.sym) == "isA"
                {
                    m.new_external_selector("instanceOfString");
                    is_a_helpers(m, ctx, arguments);
                }
            }
            if m.e.program.library(ctx.library).is_sdk {
                let ast = &m.e.program.unit(ctx.unit).ast;
                let callee = match &ast.expr(*target).kind {
                    ExprKind::Identifier(n) => Some(n.sym),
                    ExprKind::Property { name, .. } => Some(name.sym),
                    _ => None,
                };
                if callee.is_some_and(|s| m.e.interner.resolve(s) == "JS_CLASS_REF") {
                    let compared = m.compared_class_refs.contains(&(ctx.unit, id));
                    if let Some(a) = arguments.args.first() {
                        if compared {
                            if let Some(StaticTarget::Class(c)) = static_target(m, ctx, a.value) {
                                m.mark_type(c);
                            }
                        } else if let Some(StaticTarget::Class(c)) = static_target(m, ctx, a.value)
                        {
                            m.instantiate(c);
                            // The constructor is called by the *template*
                            // (`Object.getPrototypeOf(#).new.call(…)`).
                            let ctors: Vec<FunctionElementId> =
                                m.e.program
                                    .class(c)
                                    .constructors
                                    .values()
                                    .copied()
                                    .collect();
                            for k in ctors {
                                m.use_constructor(k, false);
                            }
                        }
                    }
                }
            }
            // `JS_GET_NAME(JsGetName.RTI_NAME)`: the emitter folds the enum
            // constant into the name itself, so neither it nor the helper's
            // type (`String Function(JsGetName)`) is read.
            // Production: a static with a patched per-arity version is
            // called through it, as the emitter writes it
            // (`arity_specialization`).
            let special = arity_specialization(m, ctx, id, arguments);
            if let Some(g) = special {
                m.use_function(g);
            }
            let folded = if special.is_some() {
                None
            } else {
                folded_enum_argument(m, ctx, *target, arguments)
            };
            // Production: `x.toString()` on a non-nullable `String`, number or
            // `bool` is converted in place by the emitter (its interpolation
            // conversion), without calling any `toString`.
            // Likewise `s.startsWith(t)` and the other searches of a
            // `String` by a `String`, which call the JavaScript method.
            let primitive_to_string = primitive_to_string(m, ctx, *target, arguments)
                .or_else(|| string_search_receiver(m, ctx, *target, arguments));
            if let Some(r) = primitive_to_string {
                expr(m, ctx, r);
            } else if folded.is_none() && special.is_none() {
                m.call_target = Some(*target);
                let saved = m.invoked.replace(unwrapped_callee(ast, *target));
                expr(m, ctx, *target);
                m.invoked = saved;
                m.call_target = None;
            }
            set_permit(m, None);
            for t in arguments.type_args.iter() {
                ast_type(m, ctx, *t);
            }
            for (i, arg) in arguments.args.iter().enumerate() {
                if folded != Some(i) {
                    expr(m, ctx, arg.value);
                }
            }
        }
        ExprKind::TypeArguments { target, type_args } => {
            expr(m, ctx, *target);
            for t in type_args.iter() {
                ast_type(m, ctx, *t);
            }
        }
        ExprKind::Unary { op, operand } => {
            // `++`/`--` reads and writes (`x++` calls the getter and the setter).
            if matches!(
                op,
                UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec
            ) {
                write_to_target(m, ctx, *operand);
                let bop = if matches!(op, UnaryOp::PrefixInc | UnaryOp::PostfixInc) {
                    ast::BinaryOp::Add
                } else {
                    ast::BinaryOp::Sub
                };
                // The operand of `x++` may carry no read type of its own
                // (it is also a write target); the value of `x++` is the old
                // `x`, and that of `++x` the operator's result, assignable to
                // `x`: a number there means a number operand.
                let left = if static_interface(m, ctx, *operand).is_none()
                    && static_interface(m, ctx, id).is_some_and(|(c, _)| num_like(m, Some(c)))
                {
                    id
                } else {
                    *operand
                };
                operator_selector(m, ctx, bop, left, None);
            }
            if m.operators_by_selector() && matches!(op, UnaryOp::Neg | UnaryOp::BitNot) {
                let receiver = receiver_class(m, ctx, *operand);
                // The emitter writes `-x` and `~x >>> 0` for numbers (a
                // literal operand, `-8`, may carry no recorded type).
                if !num_like(m, receiver) && !int_literal(m, ctx, *operand) {
                    m.new_selector_with_receiver(
                        if *op == UnaryOp::Neg { "unary-" } else { "~" },
                        receiver,
                    );
                }
            }
            expr(m, ctx, *operand);
        }
        ExprKind::Binary { op, left, right } => {
            operator_selector(m, ctx, *op, *left, Some(*right));
            expr(m, ctx, *left);
            expr(m, ctx, *right);
        }
        ExprKind::Conditional {
            condition,
            then,
            else_,
        } => {
            let known = constant_condition(m, ctx, *condition);
            if known.is_none() || m.preserve_constant_conditions {
                expr(m, ctx, *condition);
            }
            match known {
                Some(true) => expr(m, ctx, *then),
                Some(false) => expr(m, ctx, *else_),
                None => {
                    expr(m, ctx, *then);
                    expr(m, ctx, *else_);
                }
            }
        }
        ExprKind::Is { value, ty, .. } | ExprKind::As { value, ty } => {
            expr(m, ctx, *value);
            ast_type(m, ctx, *ty);
        }
        ExprKind::Assign { op, target, value } => {
            match op {
                // A pure write: only the outermost member of the target is
                // `name=`; the rest of the target (receiver, index) is still a
                // read.
                AssignOp::Assign => {
                    // `(x.w) = v`: the real target is inside the parentheses.
                    let mut lhs = *target;
                    while let ExprKind::Parenthesized(x) =
                        &e.program.unit(ctx.unit).ast.expr(lhs).kind
                    {
                        lhs = *x;
                    }
                    m.write_target = Some(lhs);
                    expr(m, ctx, *target);
                    m.write_target = None;
                    expr(m, ctx, *value);
                }
                // Compound (`+=`, `??=`): reads and writes.
                AssignOp::Compound(bop) => {
                    write_to_target(m, ctx, *target);
                    // As for `x++`: the target may carry no read type; the
                    // result of `x op= v` is assigned to `x`, so a number (or
                    // a `String`) there means one in `x`.
                    let left = if static_interface(m, ctx, *target).is_none()
                        && static_interface(m, ctx, id).is_some_and(|(c, nullable)| {
                            num_like(m, Some(c)) || (!nullable && string_like(m, Some(c)))
                        }) {
                        id
                    } else {
                        *target
                    };
                    operator_selector(m, ctx, *bop, left, Some(*value));
                    expr(m, ctx, *target);
                    expr(m, ctx, *value);
                }
            }
        }
        ExprKind::PatternAssign { pattern, value } => {
            walk_pattern(m, ctx, *pattern);
            expr(m, ctx, *value);
        }
        ExprKind::Cascade {
            target, sections, ..
        } => {
            expr(m, ctx, *target);
            for s in sections.iter() {
                expr(m, ctx, *s);
            }
        }
        ExprKind::Switch { value, cases } => {
            expr(m, ctx, *value);
            for c in cases.iter() {
                walk_pattern(m, ctx, c.pattern);
                if let Some(g) = c.guard {
                    expr(m, ctx, g);
                }
                expr(m, ctx, c.body);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{catch_keeps_exception, template_arity};

    #[test]
    fn template_catches() {
        assert!(!catch_keeps_exception(
            "try { value = init(); } catch (e) { initialized = false; throw e; }"
        ));
        assert!(catch_keeps_exception(
            "(function() {try {return new RegExp(#);} catch (e) {return e;}})()"
        ));
        assert!(!catch_keeps_exception("#.split(#)"));
    }

    #[test]
    fn template_call_arity() {
        assert_eq!(template_arity("(#)"), Some(1));
        assert_eq!(template_arity(" ()"), Some(0));
        assert_eq!(template_arity("(#, f(#, #), [#, #])"), Some(3));
        assert_eq!(template_arity("(#, ')', #)"), Some(3));
        assert_eq!(template_arity(" = #"), None);
        assert_eq!(template_arity("(#, "), None);
    }
}
