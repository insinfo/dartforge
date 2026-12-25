//! Types as the official messages write them.

use super::{Check, Type, TypeId};
use dartforge_types::table::DisplayDecoration;
use std::fmt::Write;

/// Who writes the type: they only differ in the named parameters.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    /// The front end's `TypeLabeler`, where the message takes a type:
    /// `{int a}`, without `required`.
    Label,
    /// `DartType.toText`, where it takes a text: `{required a: int}`.
    Text,
}

impl Check<'_> {
    pub(super) fn is_nullable_never(&self, ty: TypeId) -> bool {
        let decoration = self.eval.table.decoration(ty);
        matches!(decoration, Some(DisplayDecoration::NeverNullable))
    }

    pub(super) fn label(&self, ty: TypeId) -> String {
        self.write(ty, Style::Label)
    }

    pub(super) fn write(&self, ty: TypeId, style: Style) -> String {
        let mut out = String::new();
        self.write_type(&mut out, ty, style);
        out
    }

    fn write_type(&self, out: &mut String, ty: TypeId, style: Style) {
        let table = &self.eval.table;
        let names = self.eval.interner;
        let t = table.get(ty);
        match t {
            Type::Dynamic => out.push_str("dynamic"),
            Type::Void => out.push_str("void"),
            Type::Never => out.push_str("Never"),
            Type::Null if self.is_nullable_never(ty) => out.push_str("Never?"),
            Type::Null => out.push_str("Null"),
            Type::Interface { class: c, args, .. } | Type::ExtensionType { decl: c, args, .. } => {
                out.push_str(self.name(*c));
                if !args.is_empty() {
                    out.push('<');
                    self.write_list(out, args, style);
                    out.push('>');
                }
            }
            Type::FutureOr { arg, .. } => {
                out.push_str("FutureOr<");
                self.write_type(out, *arg, style);
                out.push('>');
            }
            Type::TypeParameter { param, .. } | Type::Intersection { param, .. } => {
                out.push_str(names.resolve(table.param(*param).name));
            }
            Type::Record {
                positional, named, ..
            } => {
                out.push('(');
                self.write_list(out, positional, style);
                if !named.is_empty() {
                    out.push_str(if positional.is_empty() { "{" } else { ", {" });
                    let mut named: Vec<_> =
                        named.iter().map(|&(n, t)| (names.resolve(n), t)).collect();
                    named.sort_unstable_by_key(|&(n, _)| n);
                    for (i, (name, t)) in named.into_iter().enumerate() {
                        separate(out, i);
                        self.write_type(out, t, style);
                        let _ = write!(out, " {name}");
                    }
                    out.push('}');
                }
                out.push(')');
            }
            Type::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                self.write_type(out, *ret, style);
                out.push_str(" Function");
                for (i, &p) in type_params.iter().enumerate() {
                    out.push_str(if i == 0 { "<" } else { ", " });
                    let param = table.param(p);
                    out.push_str(names.resolve(param.name));
                    let core = self.eval.core;
                    if param.bound != core.object_nullable && param.bound != core.dynamic_ {
                        out.push_str(" extends ");
                        self.write_type(out, param.bound, style);
                    }
                }
                if !type_params.is_empty() {
                    out.push('>');
                }
                out.push('(');
                self.write_list(out, positional, style);
                if !optional.is_empty() {
                    out.push_str(if positional.is_empty() { "[" } else { ", [" });
                    self.write_list(out, optional, style);
                    out.push(']');
                }
                if !named.is_empty() {
                    out.push_str(if positional.is_empty() { "{" } else { ", {" });
                    let mut named: Vec<_> = (named.iter())
                        .map(|&(n, t, required)| (names.resolve(n), t, required))
                        .collect();
                    named.sort_unstable_by_key(|&(n, _, _)| n);
                    for (i, (name, t, required)) in named.into_iter().enumerate() {
                        separate(out, i);
                        match style {
                            Style::Label => {
                                self.write_type(out, t, style);
                                let _ = write!(out, " {name}");
                            }
                            Style::Text => {
                                let required = if required { "required " } else { "" };
                                let _ = write!(out, "{required}{name}: ");
                                self.write_type(out, t, style);
                            }
                        }
                    }
                    out.push('}');
                }
                out.push(')');
            }
        }
        if t.is_declared_nullable() {
            out.push('?');
        }
    }

    fn write_list(&self, out: &mut String, types: &[TypeId], style: Style) {
        for (i, &t) in types.iter().enumerate() {
            separate(out, i);
            self.write_type(out, t, style);
        }
    }

    /// `_disallowedExternalFunctionTypeString`: the types that interop refuses
    /// between asterisks. `None` when it takes them all.
    pub(super) fn refused_signature(
        &mut self,
        ret: TypeId,
        positional: &[TypeId],
        named: &mut [(&str, TypeId, bool)],
    ) -> Option<String> {
        if self.allowed(ret)
            && positional.iter().all(|&t| self.allowed(t))
            && named.iter().all(|&(_, t, _)| self.allowed(t))
        {
            return None;
        }
        let part = |this: &mut Self, ty, prefix: &str| {
            let star = if this.allowed(ty) { "" } else { "*" };
            format!("{star}{prefix}{}{star}", this.write(ty, Style::Text))
        };
        let mut out = part(self, ret, "");
        out.push_str(" Function(");
        for (i, &t) in positional.iter().enumerate() {
            separate(&mut out, i);
            out.push_str(&part(self, t, ""));
        }
        if !named.is_empty() {
            out.push_str(if positional.is_empty() { "{" } else { ", {" });
            named.sort_unstable_by_key(|&(n, _, _)| n);
            for (i, &mut (name, t, required)) in named.iter_mut().enumerate() {
                separate(&mut out, i);
                let required = if required { "required " } else { "" };
                out.push_str(&part(self, t, &format!("{required}{name}: ")));
            }
            out.push('}');
        }
        out.push(')');
        Some(out)
    }
}

fn separate(out: &mut String, i: usize) {
    if i > 0 {
        out.push_str(", ");
    }
}
