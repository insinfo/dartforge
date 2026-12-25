//! Patterns: JS conditions with bindings made by side effect.

use crate::body::FnEmitter;
use crate::js::{self, Js, P_AND, P_OR, P_PRIMARY};
use crate::ty::Ty;
use dartforge_frontend::ast::{self, BinaryOp, PatternKind};
use dartforge_intern::SymbolId;

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// JS condition that tests `value_js` (of type `vty`) against the pattern,
    /// binding variables (`(x = v, true)`); `binds` receives the (symbol, type)
    /// pairs to declare.
    /// The type schema a declaration pattern gives its initializer as the
    /// context (`var (IntFn a) = C()` tears off `C.call`); `None` for the
    /// unknown `_`.
    pub fn pattern_schema(&mut self, p: ast::PatternId) -> Option<Ty> {
        match &self.ast().pattern(p).kind {
            PatternKind::Wildcard { ty } | PatternKind::Variable { ty, .. } => {
                ty.map(|t| self.resolve_type(t))
            }
            PatternKind::Parenthesized(inner) => self.pattern_schema(*inner),
            PatternKind::Object { ty, .. } => Some(self.resolve_type(*ty)),
            PatternKind::List {
                type_args,
                elements,
            } => {
                if let Some(&t) = type_args.first() {
                    return Some(self.ctx.t_list(self.resolve_type(t)));
                }
                let mut elem: Option<Ty> = None;
                for e in elements.iter() {
                    let ast::ListPatternElement::Pattern(q) = e else {
                        return None;
                    };
                    let t = self.pattern_schema(*q)?;
                    match &elem {
                        Some(prev) if *prev != t => return None,
                        _ => elem = Some(t),
                    }
                }
                elem.map(|t| self.ctx.t_list(t))
            }
            PatternKind::Map {
                type_args, entries, ..
            } => {
                if let [k, v] = &type_args[..] {
                    let (k, v) = (self.resolve_type(*k), self.resolve_type(*v));
                    return Some(self.ctx.t_map(k, v));
                }
                let mut value: Option<Ty> = None;
                for e in entries.iter() {
                    let t = self.pattern_schema(e.value)?;
                    match &value {
                        Some(prev) if *prev != t => return None,
                        _ => value = Some(t),
                    }
                }
                value.map(|v| self.ctx.t_map(Ty::Dynamic, v))
            }
            PatternKind::Record { fields } => {
                let mut pos = Vec::new();
                let mut named = Vec::new();
                for f in fields.iter() {
                    let t = self.pattern_schema(f.pattern).unwrap_or(Ty::Dynamic);
                    match f.name {
                        Some(n) => named.push((self.name(n.sym).to_string(), t)),
                        None => pos.push(t),
                    }
                }
                if pos
                    .iter()
                    .chain(named.iter().map(|(_, t)| t))
                    .all(|t| t.is_dynamic())
                {
                    return None;
                }
                named.sort_by(|a, b| a.0.cmp(&b.0));
                Some(Ty::Record {
                    pos,
                    named,
                    nullable: false,
                })
            }
            _ => None,
        }
    }

    pub fn pattern_cond(
        &mut self,
        p: ast::PatternId,
        value_js: &str,
        vty: &Ty,
        binds: &mut Vec<(SymbolId, Ty, String)>,
        irrefutable: bool,
    ) -> String {
        let pat = self.ast().pattern(p);
        let v = Js::prim(value_js.to_string());
        match &pat.kind {
            PatternKind::Wildcard { ty } => match ty {
                Some(t) => {
                    let t = self.resolve_type(*t);
                    if self.ctx.proves_subtype(vty, &t) && !vty.is_dynamic() {
                        "true".into()
                    } else {
                        self.is_test(&v, &t).code
                    }
                }
                None => "true".into(),
            },
            PatternKind::Variable {
                ty,
                name,
                final_,
                var_,
            } if !irrefutable
                && ty.is_none()
                && !*final_
                && !*var_
                && !matches!(
                    self.resolve_ident(name.sym),
                    crate::expr::IdentTarget::Unknown
                ) =>
            {
                // Bare identifier in a matching context: a constant pattern.
                let (c, cty) = self.emit_identifier_value(name.sym);
                self.emit_equals(&c, &cty, &v, vty).code
            }
            PatternKind::Variable { ty, name, .. } => {
                let (test, bty) = match ty {
                    Some(t) => {
                        let t = self.resolve_type(*t);
                        if self.ctx.proves_subtype(vty, &t) && !vty.is_dynamic() {
                            (None, t)
                        } else {
                            (Some(self.is_test(&v, &t).code), t)
                        }
                    }
                    None => (None, vty.clone()),
                };
                let jsn = match binds.iter().find(|(s, _, _)| *s == name.sym) {
                    Some((_, _, j)) => j.clone(),
                    None if self.pattern_assign => match self.lookup_local(name.sym) {
                        Some(l) => l.js.clone(),
                        None => {
                            // Assignment to a non-local: use the name as a simple target.
                            let (js, _) = self.emit_assign_to_name(name.sym);
                            js
                        }
                    },
                    None => {
                        let j = self.declare(name.sym, bty.clone());
                        binds.push((name.sym, bty, j.clone()));
                        j
                    }
                };
                // A `dynamic` value is cast to the declared type of the
                // variable it is assigned to (`AssignedVariablePattern.
                // needsCast` of the CFE). This `as` is not marked as implicit
                // (`isTypeError`), so `dart2js` keeps it at `-O3` and `-O4`,
                // unlike the conversion of the whole value
                // (`FnEmitter::coerce_to_pattern`), which is implicit.
                let target = if self.pattern_assign && vty.is_dynamic() {
                    self.common_pattern_type(p)
                } else {
                    None
                };
                let value = match target {
                    Some(t)
                        if self.checks.explicit_casts && !crate::own_sdk::is_top(self.ctx, &t) =>
                    {
                        self.as_cast(&v, &t).code
                    }
                    _ => value_js.to_string(),
                };
                let assign = format!("({jsn} = {value}, true)");
                match test {
                    Some(t) => format!("{} && {assign}", Js::new(t, P_PRIMARY).at(P_AND)),
                    None => assign,
                }
            }
            PatternKind::Constant(e) => {
                // The expression of a constant pattern is a constant (`const
                // (<int>[42])` is canonical).
                let saved = std::mem::replace(&mut self.in_const, true);
                let (c, cty) = self.emit_expr(*e, Some(vty));
                self.in_const = saved;
                self.emit_equals(&c, &cty, &v, vty).code
            }
            PatternKind::Relational { op, value } => {
                // `== .x` / `!= .x` (3.10): the shorthand uses the type of the matched value.
                let (c, cty) = if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
                    let matched = vty.clone();
                    self.with_shorthand_context(*value, &matched, |s| s.emit_expr(*value, None))
                } else {
                    // The operand's context is the operator's parameter type
                    // (a generic function constant is instantiated for it).
                    let param = self
                        .ctx
                        .lookup_member(
                            &vty.non_null(),
                            crate::expr::binop_name(*op),
                            false,
                            self.lib,
                        )
                        .and_then(|m| match self.ctx.member_ty(&m) {
                            Ty::Fn { pos, .. } => pos.first().cloned(),
                            _ => None,
                        });
                    self.emit_expr(*value, param.as_ref())
                };
                match op {
                    BinaryOp::Eq => self.emit_equals(&v, vty, &c, &cty).code,
                    BinaryOp::NotEq => {
                        format!("!{}", self.emit_equals(&v, vty, &c, &cty).paren().code)
                    }
                    _ => self.emit_binop_values(*op, v, vty, c, &cty, None).0.code,
                }
            }
            PatternKind::Or(a, b) => {
                let ca = self.pattern_cond(*a, value_js, vty, binds, irrefutable);
                let cb = self.pattern_cond(*b, value_js, vty, binds, irrefutable);
                format!(
                    "{} || {}",
                    Js::new(ca, P_PRIMARY).at(P_OR),
                    Js::new(cb, P_PRIMARY).at(P_OR + 1)
                )
            }
            PatternKind::And(a, b) => {
                let ca = self.pattern_cond(*a, value_js, vty, binds, irrefutable);
                let cb = self.pattern_cond(*b, value_js, vty, binds, irrefutable);
                and(&ca, &cb)
            }
            PatternKind::NullCheck(inner) => {
                let c = self.pattern_cond(*inner, value_js, &vty.non_null(), binds, irrefutable);
                and(&format!("{value_js} != null"), &c)
            }
            PatternKind::NullAssert(inner) => {
                let c = self.pattern_cond(*inner, value_js, &vty.non_null(), binds, irrefutable);
                and(
                    &format!("({value_js} != null || dart.nullCheck({value_js}))"),
                    &c,
                )
            }
            PatternKind::Cast { pattern, ty } => {
                let t = self.resolve_type(*ty);
                let cast = if self.checks.explicit_casts {
                    self.as_cast(&v, &t)
                } else {
                    v.clone()
                };
                if cast.code == v.code {
                    return self.pattern_cond(*pattern, &cast.code, &t, binds, irrefutable);
                }
                // The cast runs even when the subpattern is statically true
                // (`(A() || B()) as A` throws for a `B`), and only once.
                let temp = self.temp();
                let inner = self.pattern_cond(*pattern, &temp, &t, binds, irrefutable);
                and(&format!("({temp} = {}, true)", cast.code), &inner)
            }
            PatternKind::Parenthesized(inner) => {
                self.pattern_cond(*inner, value_js, vty, binds, irrefutable)
            }
            PatternKind::List {
                type_args,
                elements,
            } => {
                let elem_ty = if let Some(t) = type_args.first() {
                    self.resolve_type(*t)
                } else {
                    self.ctx
                        .list_
                        .and_then(|l| self.ctx.as_super(&vty.non_null(), l))
                        .and_then(|t| t.args().first().cloned())
                        .unwrap_or_else(|| {
                            if vty.is_dynamic() {
                                Ty::Dynamic
                            } else {
                                self.ctx.t_object_q()
                            }
                        })
                };
                let list_ty = self.ctx.t_list(elem_ty.clone());
                let mut conds = Vec::new();
                if !(self.ctx.proves_subtype(vty, &list_ty) && !vty.is_dynamic()) {
                    conds.push(self.is_test(&v, &list_ty).code);
                }
                let rest_idx = elements
                    .iter()
                    .position(|e| matches!(e, ast::ListPatternElement::Rest(_)));
                let n = elements.len();
                let len_access = self.member_access(&list_ty, "length", false);
                let get = self.member_access(&list_ty, "[]", false);
                match rest_idx {
                    None => conds.push(format!("{value_js}{len_access} === {n}")),
                    Some(_) => {
                        if n - 1 > 0 {
                            conds.push(format!("{value_js}{len_access} >= {}", n - 1));
                        }
                    }
                }
                for (i, el) in elements.iter().enumerate() {
                    match el {
                        ast::ListPatternElement::Pattern(p) => {
                            let idx = match rest_idx {
                                Some(r) if i > r => format!("{value_js}{len_access} - {}", n - i),
                                _ => i.to_string(),
                            };
                            let sub = format!("{value_js}{get}({idx})");
                            let c = self.pattern_cond(*p, &sub, &elem_ty, binds, irrefutable);
                            if c != "true" {
                                conds.push(c);
                            }
                        }
                        ast::ListPatternElement::Rest(Some(p)) => {
                            let after = n - i - 1;
                            let sublist = self.member_access(&list_ty, "sublist", false);
                            let sub = if after == 0 {
                                format!("{value_js}{sublist}({i})")
                            } else {
                                format!(
                                    "{value_js}{sublist}({i}, {value_js}{len_access} - {after})"
                                )
                            };
                            let c = self.pattern_cond(*p, &sub, &list_ty, binds, irrefutable);
                            if c != "true" {
                                conds.push(c);
                            }
                        }
                        ast::ListPatternElement::Rest(None) => {}
                    }
                }
                join_and(conds)
            }
            PatternKind::Map {
                type_args, entries, ..
            } => {
                let (kt, vt) = if type_args.len() == 2 {
                    (
                        self.resolve_type(type_args[0]),
                        self.resolve_type(type_args[1]),
                    )
                } else {
                    match self
                        .ctx
                        .map_
                        .and_then(|m| self.ctx.as_super(&vty.non_null(), m))
                    {
                        Some(t) => (
                            t.args().first().cloned().unwrap_or(Ty::Dynamic),
                            t.args().get(1).cloned().unwrap_or(Ty::Dynamic),
                        ),
                        None => {
                            if vty.is_dynamic() {
                                (Ty::Dynamic, Ty::Dynamic)
                            } else {
                                (self.ctx.t_object_q(), self.ctx.t_object_q())
                            }
                        }
                    }
                };
                let map_ty = self.ctx.t_map(kt.clone(), vt.clone());
                let mut conds = Vec::new();
                if !(self.ctx.proves_subtype(vty, &map_ty) && !vty.is_dynamic()) {
                    conds.push(self.is_test(&v, &map_ty).code);
                }
                let contains = self.member_access(&map_ty, "containsKey", false);
                let get = self.member_access(&map_ty, "[]", false);
                for e in entries.iter() {
                    let (k, _) = self.emit_expr(e.key, Some(&kt));
                    conds.push(format!("{value_js}{contains}({})", k.code));
                    let sub = format!("{value_js}{get}({})", k.code);
                    let c = self.pattern_cond(e.value, &sub, &vt, binds, irrefutable);
                    if c != "true" {
                        conds.push(c);
                    }
                }
                join_and(conds)
            }
            PatternKind::Record { fields } => {
                // Record type: from the value, or a shape of Object?.
                let (pos_tys, named_tys): (Vec<Ty>, Vec<(String, Ty)>) = match &vty.non_null() {
                    Ty::Record { pos, named, .. } => (pos.clone(), named.clone()),
                    _ => {
                        let npos = fields
                            .iter()
                            .filter(|f| f.name.is_none() && !is_inferred_named(self, f))
                            .count();
                        let mut names: Vec<String> = fields
                            .iter()
                            .filter_map(|f| self.pattern_field_name(f))
                            .collect();
                        names.sort();
                        // The fields of a `dynamic` value are `dynamic`.
                        let field = if vty.is_dynamic() {
                            Ty::Dynamic
                        } else {
                            self.ctx.t_object_q()
                        };
                        (
                            vec![field.clone(); npos],
                            names.into_iter().map(|n| (n, field.clone())).collect(),
                        )
                    }
                };
                let rec_ty = Ty::Record {
                    pos: pos_tys.clone(),
                    named: named_tys.clone(),
                    nullable: false,
                };
                let mut conds = Vec::new();
                if !matches!(
                    vty,
                    Ty::Record {
                        nullable: false,
                        ..
                    }
                ) {
                    conds.push(self.is_test(&v, &rec_ty).code);
                }
                let mut pi = 0;
                for f in fields.iter() {
                    match self.pattern_field_name(f) {
                        Some(n) => {
                            let sub = format!("{value_js}{}", js::record_field_access(&n));
                            let fty = named_tys
                                .iter()
                                .find(|(x, _)| *x == n)
                                .map(|(_, t)| t.clone())
                                .unwrap_or(Ty::Dynamic);
                            let c = self.pattern_cond(f.pattern, &sub, &fty, binds, irrefutable);
                            if c != "true" {
                                conds.push(c);
                            }
                        }
                        None => {
                            pi += 1;
                            let sub = format!("{value_js}.${pi}");
                            let fty = pos_tys.get(pi - 1).cloned().unwrap_or(Ty::Dynamic);
                            let c = self.pattern_cond(f.pattern, &sub, &fty, binds, irrefutable);
                            if c != "true" {
                                conds.push(c);
                            }
                        }
                    }
                }
                join_and(conds)
            }
            PatternKind::Object { ty, fields } => {
                let t = self.resolve_type(*ty);
                let mut conds = Vec::new();
                if !(self.ctx.proves_subtype(vty, &t) && !vty.is_dynamic()) {
                    conds.push(self.is_test(&v, &t).code);
                }
                for f in fields.iter() {
                    let Some(n) = self.pattern_field_name(f) else {
                        continue;
                    };
                    let (g, gty) = self.emit_member_get(&v, &t, &n, None);
                    let c = self.pattern_cond(f.pattern, &g.code, &gty, binds, irrefutable);
                    if c != "true" {
                        conds.push(c);
                    }
                }
                join_and(conds)
            }
        }
    }

    /// Field name of a `PatternField` (explicit `name:` or inferred `:x`).
    pub fn pattern_field_name(&self, f: &ast::PatternField) -> Option<String> {
        if let Some(n) = f.name {
            return Some(self.name(n.sym).to_string());
        }
        None
    }
}

fn is_inferred_named(_s: &FnEmitter, _f: &ast::PatternField) -> bool {
    false
}

fn and(a: &str, b: &str) -> String {
    if a == "true" {
        return b.to_string();
    }
    if b == "true" {
        return a.to_string();
    }
    format!(
        "{} && {}",
        Js::new(a.to_string(), P_PRIMARY).at(P_AND),
        Js::new(b.to_string(), P_PRIMARY).at(P_AND + 1)
    )
}

fn join_and(conds: Vec<String>) -> String {
    let conds: Vec<String> = conds.into_iter().filter(|c| c != "true").collect();
    if conds.is_empty() {
        return "true".into();
    }
    conds
        .iter()
        .map(|c| paren_cond(c))
        .collect::<Vec<_>>()
        .join(" && ")
}

fn paren_cond(c: &str) -> String {
    // Parentheses when the condition has low-precedence operators.
    if c.contains("||") || c.contains(" ? ") || c.contains(", ") {
        format!("({c})")
    } else {
        c.to_string()
    }
}
