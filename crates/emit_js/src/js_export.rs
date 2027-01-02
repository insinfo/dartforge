//! Lower the SDK's Dart export intrinsics to JavaScript property descriptors.

use crate::body::FnEmitter;
use crate::ctx::Ctx;
use crate::js::{self, Js, P_ASSIGN};
use crate::ty::Ty;
use dartforge_elements::model::{FunctionElementId, FunctionKind};
use dartforge_frontend::ast;
use dartforge_types::js_export::{Export, Member};
use rustc_hash::FxHashSet;

impl Ctx<'_> {
    /// The name of the exported `member` in JavaScript: the one of its annotation,
    /// or the one it has in Dart.
    fn export_name(&self, member: &Member) -> String {
        member
            .rename
            .and_then(|(unit, expr)| self.constant_text(unit, expr))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| self.name(self.program.function(member.id).name).to_string())
    }

    /// The names that the members of the program have in JavaScript when an
    /// object of their class is exported. No text of the program shows who reads
    /// them: they are never renamed.
    pub fn export_names(&self) -> FxHashSet<String> {
        dartforge_types::js_export::exportable(self.program, self.interner)
            .iter()
            .map(|member| self.export_name(member))
            .collect()
    }
}

impl FnEmitter<'_, '_> {
    pub(crate) fn wrap_js_function(&self, function: &str, arity: usize, capture: bool) -> Js {
        self.m.use_sdk("js_util");
        Js::prim(if capture {
            format!("js_util._functionToJSCaptureThisN({function}, {arity})")
        } else if arity <= 5 {
            format!("js_util._functionToJS{arity}({function})")
        } else {
            format!("js_util._functionToJSN({function}, {arity})")
        })
    }

    pub(crate) fn emit_js_export(
        &mut self,
        fid: FunctionElementId,
        args: &ast::Arguments,
        export: Export,
    ) -> (Js, Ty) {
        let object = self
            .common_ty_in_scope(export.object)
            .unwrap_or_else(|| self.ctx.ty_of(export.object));
        let result = export
            .mock
            .unwrap_or(self.ctx.outline.functions[fid.0 as usize].return_type);
        let result = self.ctx.ty_of(result);
        let (instance, _) = self.emit_expr(args.args[0].value, Some(&object));
        let proto = args.args.get(1).map_or_else(
            || "null".to_string(),
            |arg| self.emit_expr(arg.value, None).0.into_at(P_ASSIGN),
        );
        // A computed key also handles "__proto__" and non-identifier renames.
        let mut properties: Vec<(String, Vec<String>)> = Vec::new();
        for member in export.members {
            let name = self.ctx.export_name(&member);
            let part = self.export_descriptor(&object, member.id);
            if let Some((_, parts)) = properties.iter_mut().find(|(key, _)| *key == name) {
                parts.push(part);
            } else {
                properties.push((name, vec![part]));
            }
        }
        let descriptors = properties
            .into_iter()
            .map(|(name, parts)| {
                format!("[{}]: {{{}}}", js::string_literal(&name), parts.join(", "))
            })
            .collect::<Vec<_>>()
            .join(", ");
        // Capture both arguments once, in source order. A method stays bound
        // even when JS calls it without the wrapper as its receiver.
        let code = format!(
            "((t$o, t$p) => Object.create(t$p, {{{descriptors}}}))({}, {proto})",
            instance.at(P_ASSIGN)
        );
        (Js::prim(code), result)
    }

    fn export_descriptor(&self, object: &Ty, id: FunctionElementId) -> String {
        let f = self.ctx.program.function(id);
        let name = self.ctx.name(f.name);
        let setter = f.kind == FunctionKind::Setter
            || f.variable
                .is_some_and(|v| self.ctx.program.variable(v).setter == Some(id));
        let key = if name.starts_with('_') {
            self.private_sym(f.library, name)
        } else {
            self.member_key_string(object, name)
        };
        if f.kind == FunctionKind::Function {
            let arity = self.ctx.outline.functions[id.0 as usize]
                .parameters
                .iter()
                .filter(|p| p.kind != ast::ParameterKind::Named)
                .count();
            let method = self.wrap_js_function(&format!("dart.bind(t$o, {key})"), arity, false);
            return format!(
                "value: {}, writable: true, enumerable: true, configurable: true",
                method.code
            );
        }
        let ty = self
            .ctx
            .lookup_member(object, name, setter, f.library)
            .map_or(Ty::Dynamic, |member| self.ctx.member_ty(&member));
        let (kind, closure, pos, ret) = if setter {
            (
                "set",
                format!("v => {{ t$o[{key}] = v; }}"),
                vec![ty],
                Ty::Void,
            )
        } else {
            ("get", format!("() => t$o[{key}]"), vec![], ty)
        };
        let arity = pos.len();
        let rti = self.rti(&Ty::Fn {
            type_params: vec![],
            ret: Box::new(ret),
            pos,
            opt: vec![],
            named: vec![],
            nullable: false,
        });
        let accessor = self.wrap_js_function(&format!("dart.fn({closure}, {rti})"), arity, false);
        format!("{kind}: {}", accessor.code)
    }
}
