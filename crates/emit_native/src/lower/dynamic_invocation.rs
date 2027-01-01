//! Dynamic invocations, the only code that can reach `noSuchMethod`
//! (WebAssembly modules), and the helpers the program registers itself.
//!
//! A statically checked call cannot miss: the receiver's class has the member
//! the static type promises (an implementation or a `noSuchMethod` forwarder),
//! and the arguments fit its signature — except in a program with an
//! `external` field nothing implements, or with a class that cannot have the
//! private members of another library's supertype ([`static_calls_may_miss`]),
//! which registers the helpers whatever it calls. Only a dynamic invocation — a member of
//! a `dynamic` receiver (also a type variable bounded by `dynamic`), a call of
//! a value whose static type is not a function type (`Function`, `dynamic`, a
//! type variable), a relational pattern —, a
//! `noSuchMethod` forwarder, `Function.apply` and the dynamic operators of the
//! runtime can make the runtime build an `Invocation` and call `noSuchMethod`
//! (`runtime/src/selectors.rs`, `closures.rs`, `dispatch.rs`), as in
//! dart2wasm, whose TFA keeps `noSuchMethod` only for dynamic calls.
//!
//! Each dynamic invocation calls `dartforge_dynamic_invocation` (an empty
//! runtime function the module's LTO removes), and the two Dart helpers of
//! that machinery are registered by the program under a `df.ref-when` on the
//! producers ([`guarded_helper`]): when no live function cites one, the link
//! leaves the registration out, and with it `NoSuchMethodError`,
//! `_InvocationMirror` and the `LinkedHashMap` of `namedArguments` (−330 KB
//! of a hello world). The same guard keeps the helper that indexes again the
//! maps of a copied message only when the program has ports. The program
//! first registers each one with address 0, so a path this analysis missed
//! stops with an internal error (`natives_lists.rs`, `helper`) instead of
//! answering with another error than the VM's.
//!
//! Native executables guard only the helpers of the copied maps and of the copied
//! `Expando`s, whose producers are natives; they keep the other two (the mark is not emitted).

use super::fn_builder::FnBuilder;
use crate::context::Context;
use crate::hir::*;
use dartforge_frontend::ast::{self, AssignOp, BinaryOp, ExprId, ExprKind, UnaryOp};
use dartforge_types::table::TypeId;

/// The runtime entry each dynamic invocation calls.
pub const MARK: &str = "dartforge_dynamic_invocation";

/// What lets the runtime call `_dartforgeNoSuchMethod`: the mark, the
/// forwarders of a class with its own `noSuchMethod`, `Function.apply` and the
/// runtime's operators over `dynamic`.
const NO_SUCH_METHOD_PRODUCERS: &[&str] = &[
    MARK,
    "dartforge_forward_nsm",
    "dartforge_native_Function_apply",
    "dartforge_dyn_op",
];

/// What lets the runtime build the SDK's `NoSuchMethodError` through
/// `_dartforgeCallError`: the producers of `noSuchMethod` and the generated
/// code that throws it directly (`FnBuilder::throw_nsm`).
const CALL_ERROR_PRODUCERS: &[&str] = &[
    MARK,
    "dartforge_forward_nsm",
    "dartforge_native_Function_apply",
    "dartforge_dyn_op",
    "dartforge_no_such_method_error_new",
];

/// What can deliver a copied message, whose maps and sets the runtime asks
/// `_dartforgeRebuildCopiedIndex` to index again (`runtime/src/ports.rs`,
/// `redo_copied_indices`): a port of the program and the isolate natives.
const PORT_PRODUCERS: &[&str] = &[
    "dartforge_native_DartForge_port_*",
    "dartforge_native_DartForge_ports_dispatcher",
    "dartforge_native_Isolate_*",
    "dartforge_api_post_*",
];

/// What writes an entry of an `Expando`: without one, no message has an entry to find
/// again (`runtime/src/ports.rs`, `redo_copied_expandos`).
const EXPANDO_PRODUCERS: &[&str] = &["dartforge_native_WeakProperty_setKey"];

/// A producer that is always live (the program's entry, in the HIR pruning
/// and in the link's): the guard of a helper the program needs whatever it
/// calls ([`static_calls_may_miss`]). The SDK libraries of wasm never
/// register the guarded helpers, so the program still does it.
const ALWAYS: &[&str] = &["dartforge_entry"];

/// The producers (`df.ref-when` patterns) of a runtime helper the program
/// registers only when some live function cites one.
/// `None`: the SDK library registers it at startup.
pub fn guarded_helper(ctx: &Context, name: &str) -> Option<&'static [&'static str]> {
    match name {
        // It reaches every hash table of the SDK: 66 KB of a hello world.
        "_dartforgeRebuildCopiedIndex" => Some(PORT_PRODUCERS),
        "_rehashObjects" => Some(EXPANDO_PRODUCERS),
        _ if !crate::target::is_wasm() => None,
        "_dartforgeNoSuchMethod" | "_dartforgeCallError" if static_calls_may_miss(ctx) => {
            Some(ALWAYS)
        }
        "_dartforgeNoSuchMethod" => Some(NO_SUCH_METHOD_PRODUCERS),
        "_dartforgeCallError" => Some(CALL_ERROR_PRODUCERS),
        _ => None,
    }
}

/// Whether a statically checked call of the program can miss its member
/// and reach `noSuchMethod` (the program then registers the helpers under a
/// guard that always holds, [`ALWAYS`]). Two cases, found by the whole
/// `tests/language` suite on wasm:
///
/// * an `external` instance field nothing implements: its accessors are not
///   in the class's table, and the VM answers `NoSuchMethodError`
///   (`external_fields`);
/// * a concrete class whose supertype from another library declares private
///   instance members the class cannot have: an interface it implements, or
///   an abstract private member of a class it extends. The other library's
///   statically checked call of that member misses, or reaches the stub that
///   throws `NoSuchMethodError` (`private_name_implementation`,
///   `sdk_source::generate_nsm_forwarder`).
///
/// Conservative: a supertype with private members only implemented counts,
/// whether or not some call of them exists.
pub fn static_calls_may_miss(ctx: &Context) -> bool {
    use dartforge_elements::model::ClassId;
    let program = &ctx.program;
    for (k, class) in program.classes.iter().enumerate() {
        if program.library(class.library).is_sdk {
            continue;
        }
        if class.fields.iter().any(|&v| {
            !program.variables[v.0 as usize].static_
                && super::members::external_without_implementation(ctx, v)
        }) {
            return true;
        }
        if class.modifiers.abstract_ {
            continue;
        }
        // The classes whose members this one inherits: the superclass chain
        // and its mixins.
        let mut chain: std::collections::HashSet<ClassId> = Default::default();
        let mut pending = vec![ClassId(k as u32)];
        while let Some(c) = pending.pop() {
            if !chain.insert(c) {
                continue;
            }
            let d = &program.classes[c.0 as usize];
            pending.extend(d.supertype_class);
            pending.extend(d.mixin_classes.iter().copied());
        }
        let Some(h) = ctx.outline.hierarchy.get(ClassId(k as u32)) else {
            continue;
        };
        for sup in h.supertypes.keys() {
            let s = &program.classes[sup.0 as usize];
            if s.library == class.library {
                continue;
            }
            let inherited = chain.contains(sup);
            let missing = s.instance_members.iter().any(|(n, f)| {
                ctx.symbol_name(*n).starts_with('_')
                    && (!inherited || program.functions[f.0 as usize].abstract_)
            });
            if missing {
                return true;
            }
        }
    }
    false
}

/// `DARTFORGE_TRACE_DYNAMIC=1`: every function that gets the mark, and why, on
/// stderr (finding what keeps `noSuchMethod` in a module).
fn trace() -> bool {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *T.get_or_init(|| std::env::var("DARTFORGE_TRACE_DYNAMIC").is_ok_and(|v| v == "1"))
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Marks a dynamic invocation (`why` names it for the trace).
    pub(super) fn note_dynamic_invocation(&mut self, why: &str) {
        if !crate::target::is_wasm() {
            return;
        }
        if trace() {
            eprintln!("[dynamic] {}: {why}", self.func.symbol);
        }
        self.emit(
            Instruction::CallRuntime {
                name: MARK.to_string(),
                args: Vec::new(),
                ret_ty: Type::Void,
            },
            Type::Void,
        );
    }

    /// Marks `expr` when it invokes a member of a `dynamic` receiver: the
    /// hook of every expression the lowering visits (`lower_expr`). The call
    /// of a value is decided where it is lowered ([`Self::note_value_call`]).
    pub(super) fn note_dynamic_expression(&mut self, ast: &ast::Ast, expr: ExprId) {
        if !crate::target::is_wasm() {
            return;
        }
        if let Some(why) = self.dynamic_invocation(ast, expr) {
            if trace() {
                let span = ast.expr(expr).span;
                let text = self.source().get(span.start..span.end).unwrap_or("");
                eprintln!(
                    "[dynamic]   `{}`",
                    text.chars().take(80).collect::<String>()
                );
            }
            self.note_dynamic_invocation(why);
        }
    }

    /// Marks the call of a function value whose static type `typ` (that of the
    /// called expression) is not a function type: `Function`, `dynamic`, a
    /// type variable or unknown — a call whose arguments nothing checked.
    pub(super) fn note_value_call(&mut self, typ: Option<TypeId>) {
        if !crate::target::is_wasm() || typ.is_some_and(|t| self.function_type(t)) {
            return;
        }
        self.note_dynamic_invocation("call of a value without a function type");
    }

    /// `(f as Function)(…)` (parentheses allowed) where `f` has a function type
    /// whose parameters accept the call's shape: the cast only loosens the
    /// static checks of the argument types, which the callee still makes
    /// (`TypeError`); the arity, which the static type fixed, cannot miss
    /// (`dart:_compact_hash` calls its `_equality` and `_hasher` this way).
    pub(super) fn call_shape_proved(
        &self,
        ast: &ast::Ast,
        target: ExprId,
        arguments: &ast::Arguments,
    ) -> bool {
        use dartforge_types::table::Type as T;
        let mut e = target;
        while let ExprKind::Parenthesized(inner) = ast.expr(e).kind {
            e = inner;
        }
        let ExprKind::As { value, .. } = ast.expr(e).kind else {
            return false;
        };
        let Some(t) = self.ctx.get_type_raw(self.unit_id, value) else {
            return false;
        };
        let T::Function {
            type_params,
            positional,
            optional,
            named,
            ..
        } = self.ctx.table.get(t)
        else {
            return false;
        };
        let given = arguments.args.iter().filter(|a| a.name.is_none()).count();
        let names: Vec<_> = arguments
            .args
            .iter()
            .filter_map(|a| a.name.map(|n| n.sym))
            .collect();
        (arguments.type_args.is_empty() || arguments.type_args.len() == type_params.len())
            && given >= positional.len()
            && given <= positional.len() + optional.len()
            && names.iter().all(|n| named.iter().any(|(m, _, _)| m == n))
            && named
                .iter()
                .all(|(m, _, required)| !required || names.contains(m))
    }

    /// A function type, also as the bound of a promoted type variable.
    fn function_type(&self, t: TypeId) -> bool {
        use dartforge_types::table::Type as T;
        match self.ctx.table.get(t) {
            T::Function { .. } => true,
            T::Intersection { bound, .. } => self.function_type(*bound),
            _ => false,
        }
    }

    /// The static type of `e` (an expression read as a value) is `dynamic`.
    /// With the extension types kept: the members of one are static even when
    /// its representation is `dynamic`. `this`, `super` and the receiver of a
    /// cascade section never are (the cascade's own target is checked).
    fn is_dynamic(&self, ast: &ast::Ast, e: ExprId) -> bool {
        use dartforge_elements::model::Element;
        use dartforge_types::resolved::Resolved;
        if matches!(
            ast.expr(e).kind,
            ExprKind::This | ExprKind::Super | ExprKind::CascadeTarget
        ) {
            return false;
        }
        // An import prefix or a type named as the target of a static member is
        // not a value (inference gives it no type).
        if matches!(
            self.ctx.get_resolved(self.unit_id, e),
            Some(
                Resolved::Prefix(_)
                    | Resolved::TypeParameter(_)
                    | Resolved::Element(
                        Element::Class(_)
                            | Element::Extension(_)
                            | Element::Typedef(_)
                            | Element::Prefix(..)
                    )
            )
        ) {
            return false;
        }
        self.ctx
            .get_type_raw(self.unit_id, e)
            .is_some_and(|t| self.dynamic_type(t))
    }

    /// `dynamic`, or a type variable whose bound is (`S extends dynamic`: its
    /// members are those of `dynamic`, `static_extension_resolution_7`).
    fn dynamic_type(&self, t: TypeId) -> bool {
        use dartforge_types::table::Type as T;
        let mut t = t;
        // A bound chain is finite (the front end rejects a cycle); the guard
        // stops a malformed one anyway.
        for _ in 0..64 {
            if t == self.ctx.core.dynamic_ {
                return true;
            }
            t = match self.ctx.table.get(t) {
                T::TypeParameter { param, .. } => self.ctx.table.param(*param).bound,
                T::Intersection { bound, .. } => *bound,
                _ => return false,
            };
        }
        false
    }

    /// `t.x` or `t[i]` with a `dynamic` `t` (the target of an assignment or
    /// of `++`).
    fn dynamic_place(&self, ast: &ast::Ast, e: ExprId) -> bool {
        match &ast.expr(e).kind {
            ExprKind::Property { target, .. } | ExprKind::Index { target, .. } => {
                self.is_dynamic(ast, *target)
            }
            _ => false,
        }
    }

    /// Why `expr` is a dynamic invocation, if it is one. The members of
    /// `Object` read the way every class has them (`hashCode`, `runtimeType`,
    /// `toString()`, `==`) are not: the runtime's root selectors keep them in
    /// every live class.
    fn dynamic_invocation(&self, ast: &ast::Ast, expr: ExprId) -> Option<&'static str> {
        let name = |n: &ast::Name| self.ctx.symbol_name(n.sym);
        match &ast.expr(expr).kind {
            ExprKind::Property {
                target, name: n, ..
            } => (self.is_dynamic(ast, *target) && !matches!(name(n), "hashCode" | "runtimeType"))
                .then_some("member of a dynamic receiver"),
            ExprKind::Index { target, .. } => self
                .is_dynamic(ast, *target)
                .then_some("index of a dynamic receiver"),
            ExprKind::Call { target, arguments } => match &ast.expr(*target).kind {
                ExprKind::Property {
                    target: receiver,
                    name: n,
                    ..
                } => (self.is_dynamic(ast, *receiver)
                    && !(name(n) == "toString" && arguments.args.is_empty()))
                .then_some("method of a dynamic receiver"),
                _ => None,
            },
            ExprKind::Unary { op, operand } => match op {
                UnaryOp::Not | UnaryOp::NullAssert => None,
                UnaryOp::Neg | UnaryOp::BitNot => self
                    .is_dynamic(ast, *operand)
                    .then_some("operator of a dynamic operand"),
                // The place is not typed as a value: the increment has the type
                // of the value it reads.
                UnaryOp::PrefixInc
                | UnaryOp::PrefixDec
                | UnaryOp::PostfixInc
                | UnaryOp::PostfixDec => (self.is_dynamic(ast, expr)
                    || self.dynamic_place(ast, *operand))
                .then_some("increment of a dynamic value"),
            },
            ExprKind::Binary { op, left, .. } => (!matches!(
                op,
                BinaryOp::Eq | BinaryOp::NotEq | BinaryOp::And | BinaryOp::Or | BinaryOp::IfNull
            ) && self.is_dynamic(ast, *left))
            .then_some("operator of a dynamic operand"),
            // A compound assignment has the type of its operator's result.
            ExprKind::Assign { op, target, .. } => (self.dynamic_place(ast, *target)
                || (matches!(op, AssignOp::Compound(o) if *o != BinaryOp::IfNull)
                    && self.is_dynamic(ast, expr)))
            .then_some("assignment through a dynamic receiver"),
            ExprKind::Cascade { target, .. } => self
                .is_dynamic(ast, *target)
                .then_some("cascade on a dynamic receiver"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PORT_PRODUCERS;
    use crate::pruning::name_matches;

    /// Every native that copies an object of the program for a message, and so
    /// may ask for `_dartforgeRebuildCopiedIndex`, is a producer of its guard:
    /// without one, the program would stop where the message arrives.
    #[test]
    fn the_natives_that_copy_a_message_keep_the_helper_of_the_copied_tables() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../runtime/src");
        let (mut files, mut natives) = (Vec::new(), Vec::new());
        let mut pending = vec![dir];
        while let Some(d) = pending.pop() {
            for entry in std::fs::read_dir(&d).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                if !text.contains("copy_to_graph(") {
                    continue;
                }
                files.push(path.file_name().unwrap().to_str().unwrap().to_string());
                // The body of each exported function goes up to the next line
                // that starts with `}`.
                for (at, mark) in text.match_indices("extern \"C\" fn dartforge_") {
                    let name = &text[at + mark.len() - "dartforge_".len()..];
                    let body = &name[..name.find("\n}").unwrap_or(name.len())];
                    if body.contains("copy_to_graph(") || body.contains("copy_to_other_isolate(") {
                        let end = name.find('(').unwrap();
                        natives.push(name[..end].to_string());
                    }
                }
            }
        }
        files.sort();
        natives.sort();
        // Another file here needs its entry points in `PORT_PRODUCERS`. What
        // `isolates.rs` copies outside its natives runs in a spawned isolate or
        // answers a control message, which one of these natives asked for.
        assert_eq!(files, ["isolates.rs", "ports.rs"]);
        assert_eq!(
            natives,
            [
                "dartforge_native_DartForge_port_send",
                "dartforge_native_Isolate_exit_",
                "dartforge_native_Isolate_sendOOB",
                "dartforge_native_Isolate_spawnFunction",
            ]
        );
        for n in &natives {
            assert!(PORT_PRODUCERS.iter().any(|p| name_matches(p, n)), "{n}");
        }
    }
}
