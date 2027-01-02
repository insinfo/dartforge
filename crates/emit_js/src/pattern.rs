//! Patterns: JS conditions with bindings made by side effect.

use crate::body::FnEmitter;
use crate::expr::{ExtensionAccess, ExtensionSite};
use crate::js::{self, Js, P_ADD, P_AND, P_ASSIGN, P_EQ, P_OR, P_PRIMARY, P_REL, P_UNARY};
use crate::ty::Ty;
use dartforge_frontend::ast::{self, BinaryOp, PatternKind};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::{MemberRef, Resolved};
use rustc_hash::FxHashMap as HashMap;

impl<'m, 'a> FnEmitter<'m, 'a> {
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

    /// JS condition that tests `value_js` (of type `vty`) against the
    /// pattern, binding variables (`(x = v, true)`); `binds` receives the
    /// (symbol, type, JS name) triples to declare. `value_js` is evaluated
    /// as many times as the condition needs: a temporary or a local.
    pub fn pattern_cond(
        &mut self,
        p: ast::PatternId,
        value_js: &str,
        vty: &Ty,
        binds: &mut Vec<(SymbolId, Ty, String)>,
    ) -> String {
        let (mut scope, reset) = self.pattern_scope(&[p], vty, false);
        let c = self.pattern_js(&mut scope, ROOT, p, &Js::prim(value_js), vty, binds);
        let c = if scope.writes.is_empty() {
            c
        } else {
            and(c, Js::prim(format!("({}, true)", scope.writes.join(", "))))
        };
        match reset {
            Some(r) => and(Js::prim(format!("({r}, true)")), c).code,
            None => c.code,
        }
    }

    /// [`Self::pattern_cond`] for one of several patterns that match the
    /// same value (the cases of a `switch`), sharing the reads of `scope`
    /// (from [`Self::pattern_scope`] over all of them).
    pub fn pattern_cond_in(
        &mut self,
        scope: &mut PatternScope,
        p: ast::PatternId,
        value_js: &str,
        vty: &Ty,
        binds: &mut Vec<(SymbolId, Ty, String)>,
    ) -> String {
        self.pattern_js(scope, ROOT, p, &Js::prim(value_js), vty, binds)
            .code
    }

    /// The reads that `patterns`, matched in turn against one value (of
    /// type `vty`), share: a getter, `length`, `[]`, `sublist`,
    /// `containsKey`, an operator of a relational pattern or the `==` of a
    /// constant one reached by the same path runs once, and the others reuse
    /// its result (the specification's caching of a `switch`, the CFE's
    /// `MatchingCache`). Each read that more than one place may make gets a
    /// flag and a value; the text that clears the flags comes back, to run
    /// before the first pattern. A read without effect (a plain field, a
    /// primitive comparison) needs neither when nothing with an effect can
    /// run between two of its places: no `guarded` case and no read with an
    /// effect in any pattern; it is then made again.
    pub fn pattern_scope(
        &mut self,
        patterns: &[ast::PatternId],
        vty: &Ty,
        guarded: bool,
    ) -> (PatternScope, Option<String>) {
        let mut counts = ReadCounts::default();
        for &p in patterns {
            self.count_pattern_reads(p, ROOT, Some(vty.clone()), &mut counts);
        }
        let effects = guarded || counts.effects;
        let mut shared: Vec<String> = counts
            .places
            .into_iter()
            .filter(|(_, (n, read))| {
                *n > 1
                    && match read {
                        Read::Effect => true,
                        Read::Plain => effects,
                        Read::Stable => false,
                    }
            })
            .map(|(k, _)| k)
            .collect();
        shared.sort();
        let mut scope = PatternScope::default();
        let mut resets = Vec::new();
        for key in shared {
            let (flag, value) = (self.temp(), self.temp());
            resets.push(format!("{flag} = false"));
            scope.slots.insert(key, (flag, value));
        }
        let reset = (!resets.is_empty()).then(|| resets.join(", "));
        (scope, reset)
    }

    /// Counts, per key, the places of `p` that may make a read (the keys of
    /// [`Self::pattern_js`], through the same functions), and whether each
    /// read is free of effects. `known` is the static type of the value at
    /// `path` when it is known here.
    fn count_pattern_reads(
        &mut self,
        p: ast::PatternId,
        path: &str,
        known: Option<Ty>,
        counts: &mut ReadCounts,
    ) {
        match &self.ast().pattern(p).kind {
            PatternKind::Wildcard { .. } | PatternKind::Variable { .. } => {}
            PatternKind::Constant(e) => {
                // `c == v` with a literal `c` is a primitive comparison.
                let read = if self.literal(*e) {
                    Read::Stable
                } else {
                    Read::Effect
                };
                counts.add(constant_key(path, &self.constant_text(*e)), read);
            }
            PatternKind::Relational { op, value } => {
                // The operator of a non-null primitive value is JavaScript's,
                // unless the type lacks it and an extension adds it.
                let operator = self.relational_member_key(p);
                let pure = operator.is_none()
                    && self.literal(*value)
                    && known
                        .as_ref()
                        .is_some_and(|t| self.primitive_operator(t, *op));
                let key = relational_key(path, *op, &self.constant_text(*value));
                let read = if pure { Read::Stable } else { Read::Effect };
                counts.add(key + &operator.unwrap_or_default(), read);
            }
            PatternKind::Or(a, b) | PatternKind::And(a, b) => {
                let (a, b) = (*a, *b);
                self.count_pattern_reads(a, path, known.clone(), counts);
                self.count_pattern_reads(b, path, known, counts);
            }
            PatternKind::Parenthesized(inner) => {
                self.count_pattern_reads(*inner, path, known, counts)
            }
            PatternKind::NullCheck(inner) => {
                let known = known.map(|t| t.non_null());
                self.count_pattern_reads(*inner, path, known, counts)
            }
            PatternKind::NullAssert(inner) => {
                let known = known.map(|t| t.non_null());
                self.count_pattern_reads(*inner, &format!("{path}!"), known, counts)
            }
            PatternKind::Cast { pattern, ty } => {
                let t = self.resolve_type(*ty);
                let path = cast_path(path, &t);
                self.count_pattern_reads(*pattern, &path, Some(t), counts)
            }
            PatternKind::List { elements, .. } => {
                let key = self.list_length_key(path);
                counts.add(key, Read::Effect);
                let rest = elements
                    .iter()
                    .position(|e| matches!(e, ast::ListPatternElement::Rest(_)));
                let n = elements.len();
                for (i, el) in elements.iter().enumerate() {
                    let (key, q) = match el {
                        ast::ListPatternElement::Pattern(q) => (element_key(path, i, n, rest), *q),
                        ast::ListPatternElement::Rest(Some(q)) => {
                            (sublist_key(path, i, n - i - 1), *q)
                        }
                        ast::ListPatternElement::Rest(None) => continue,
                    };
                    counts.add(key.clone(), Read::Effect);
                    self.count_pattern_reads(q, &key, None, counts);
                }
            }
            PatternKind::Map { entries, .. } => {
                for e in entries.iter() {
                    let k = self.constant_text(e.key);
                    counts.add(map_contains_key(path, &k), Read::Effect);
                    let key = map_get_key(path, &k);
                    counts.add(key.clone(), Read::Effect);
                    self.count_pattern_reads(e.value, &key, None, counts);
                }
            }
            PatternKind::Record { fields } => {
                let (pos, named) = match known.as_ref().map(Ty::non_null) {
                    Some(Ty::Record { pos, named, .. }) => (pos, named),
                    _ => (Vec::new(), Vec::new()),
                };
                let mut pi = 0;
                for f in fields.iter() {
                    let (sub, fty) = match self.pattern_field_name(f) {
                        Some(n) => {
                            let fty = named.iter().find(|(x, _)| *x == n).map(|(_, t)| t.clone());
                            (format!("{path}{}", js::record_field_access(&n)), fty)
                        }
                        None => {
                            pi += 1;
                            (format!("{path}.${pi}"), pos.get(pi - 1).cloned())
                        }
                    };
                    self.count_pattern_reads(f.pattern, &sub, fty, counts);
                }
            }
            PatternKind::Object { ty, fields } => {
                let (t, nominal) = self.object_pattern_type(p, *ty);
                for f in fields.iter() {
                    let Some(n) = self.pattern_field_name(f) else {
                        continue;
                    };
                    let key = self.object_field_key(path, f.pattern, &n, nominal.as_ref());
                    let member = self.pattern_field_member(f.pattern);
                    let of_type = (member.as_ref()).and_then(|r| self.resolved_ext_type_member(r));
                    let (known, read) = match (member, of_type) {
                        // The representation is the matched value itself.
                        (_, Some((_, MemberRef::Variable(_)))) => (None, Read::Stable),
                        (Some(Resolved::ExtensionMember { .. }), _) | (_, Some(_)) => {
                            (None, Read::Effect)
                        }
                        _ => match self.effect_free_field(&t, &n) {
                            Some((t, true)) => (Some(t), Read::Stable),
                            Some((t, false)) => (Some(t), Read::Plain),
                            None => (None, Read::Effect),
                        },
                    };
                    counts.add(key.clone(), read);
                    self.count_pattern_reads(f.pattern, &key, known, counts);
                }
            }
        }
    }

    /// The type of the field `n` that every instance of `t` reads as a plain
    /// data property of its own class's declaration (no getter anywhere:
    /// `accessor_inline::plain_field` and `single_target`), so that reading
    /// it has no effect, and whether the field is also `final`: then no
    /// code can change it once the object exists, and reading it again always
    /// gives the same value.
    pub(crate) fn effect_free_field(&self, t: &Ty, n: &str) -> Option<(Ty, bool)> {
        let m = self.ctx.lookup_member(t, n, false, self.lib)?;
        let crate::ctx::MemberKind::Field(v) = m.kind else {
            return None;
        };
        let sym = self.ctx.sym(n)?;
        (crate::accessor_inline::plain_field(self.ctx, m.class, v)
            && crate::accessor_inline::single_target(self.ctx, &t.non_null(), m.class, &[sym]))
        .then(|| (self.ctx.member_ty(&m), self.ctx.program.variable(v).final_))
    }

    /// The guard `e` of a case whose pattern is `p` writes nothing and calls
    /// no code of the program: literals, locals and the pattern's own
    /// variables, `!`, `&&`, `||`, `is`, and the operators of non-null
    /// primitive values (`==` and `!=` also of nullable ones). A guard that
    /// may throw (`~/`) is fine: it ends the `switch`.
    pub fn effect_free_guard(&self, e: ast::ExprId, p: Option<ast::PatternId>) -> bool {
        let mut names = Vec::new();
        if let Some(p) = p {
            self.pattern_variable_names(p, &mut names);
        }
        self.effect_free_expr(e, &names)
    }

    fn effect_free_expr(&self, e: ast::ExprId, names: &[SymbolId]) -> bool {
        let primitive = |x: ast::ExprId, nullable: bool| {
            self.common_type(x).is_some_and(|t| {
                self.ctx.is_js_primitive(&t.non_null()) && (nullable || !t.is_nullable())
            })
        };
        // The operator of an extension type is a function, whatever it is erased to.
        let operator = |x: ast::ExprId, op: &str| {
            !self
                .common_resolution(e)
                .is_some_and(|r| r.is_extension_member(self.ctx.program))
                && self
                    .common_type(x)
                    .is_some_and(|t| self.primitive_member(&t, op))
        };
        match &self.expr(e).kind {
            // A `late` local with an initializer runs it on its first read.
            ast::ExprKind::Identifier(n) => {
                names.contains(&n.sym)
                    || (matches!(
                        self.resolve_ident(n.sym),
                        crate::expr::IdentTarget::Local(..)
                    ) && self
                        .lookup_local(n.sym)
                        .is_some_and(|l| l.lazy_init.is_none()))
            }
            ast::ExprKind::Parenthesized(x) => self.effect_free_expr(*x, names),
            ast::ExprKind::Is { value, .. } => self.effect_free_expr(*value, names),
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Not,
                operand,
            } => self.effect_free_expr(*operand, names),
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                operand,
            } => self.effect_free_expr(*operand, names) && operator(*operand, "unary-"),
            ast::ExprKind::Binary { op, left, right } => {
                let operands =
                    self.effect_free_expr(*left, names) && self.effect_free_expr(*right, names);
                operands
                    && match op {
                        BinaryOp::And | BinaryOp::Or => true,
                        BinaryOp::Eq | BinaryOp::NotEq => primitive(*left, true),
                        BinaryOp::IfNull | BinaryOp::NotBinary => false,
                        _ => operator(*left, crate::expr::binop_name(*op)),
                    }
            }
            _ => self.literal(e),
        }
    }

    /// `op` of a value of type `t` is the SDK's own operator of a non-null
    /// primitive (`==` and `!=` always are, also of a nullable one).
    fn primitive_operator(&self, t: &Ty, op: BinaryOp) -> bool {
        match op {
            BinaryOp::Eq | BinaryOp::NotEq => self.ctx.is_js_primitive(&t.non_null()),
            _ => self.primitive_member(t, crate::expr::binop_name(op)),
        }
    }

    /// The member `name` of the non-null primitive type `t` is declared by
    /// the type itself, not added by an extension (`String < String`).
    pub(crate) fn primitive_member(&self, t: &Ty, name: &str) -> bool {
        !t.is_nullable()
            && self.ctx.is_js_primitive(t)
            && self.ctx.lookup_member(t, name, false, self.lib).is_some()
    }

    /// The variables that the pattern `p` declares.
    fn pattern_variable_names(&self, p: ast::PatternId, out: &mut Vec<SymbolId>) {
        match &self.ast().pattern(p).kind {
            PatternKind::Variable { name, .. } => out.push(name.sym),
            PatternKind::Wildcard { .. }
            | PatternKind::Constant(_)
            | PatternKind::Relational { .. } => {}
            PatternKind::Or(a, b) | PatternKind::And(a, b) => {
                self.pattern_variable_names(*a, out);
                self.pattern_variable_names(*b, out);
            }
            PatternKind::NullCheck(q)
            | PatternKind::NullAssert(q)
            | PatternKind::Parenthesized(q)
            | PatternKind::Cast { pattern: q, .. } => self.pattern_variable_names(*q, out),
            PatternKind::List { elements, .. } => {
                for el in elements.iter() {
                    match el {
                        ast::ListPatternElement::Pattern(q)
                        | ast::ListPatternElement::Rest(Some(q)) => {
                            self.pattern_variable_names(*q, out)
                        }
                        ast::ListPatternElement::Rest(None) => {}
                    }
                }
            }
            PatternKind::Map { entries, .. } => {
                for en in entries.iter() {
                    self.pattern_variable_names(en.value, out);
                }
            }
            PatternKind::Record { fields } | PatternKind::Object { fields, .. } => {
                for f in fields.iter() {
                    self.pattern_variable_names(f.pattern, out);
                }
            }
        }
    }

    /// A number, string (without interpolation), `true`, `false` or `null`.
    pub(crate) fn literal(&self, e: ast::ExprId) -> bool {
        match &self.expr(e).kind {
            ast::ExprKind::Int(_)
            | ast::ExprKind::Double(_)
            | ast::ExprKind::Bool(_)
            | ast::ExprKind::Null => true,
            ast::ExprKind::String(s) => s
                .parts
                .iter()
                .all(|p| matches!(p, ast::StringPart::Text(_))),
            _ => false,
        }
    }

    /// The text that identifies a constant of a pattern in a key: equal texts
    /// are the same constant (the CFE keys it by its value, `ConstantKey`).
    /// Numbers, strings, `true`, `false` and `null` are their values; a name
    /// of a constant variable is its initializer's text, and any other name its
    /// source and what it is resolved to; a constant creation
    /// or literal is its static type (inferred type arguments included) and
    /// the texts of its parts. Anything else is its value when that is a number, a
    /// text, a `bool` or `null`, and itself otherwise: the same source can be
    /// another constant in another scope. User text is always quoted, so no two
    /// keys run together.
    fn constant_text(&self, e: ast::ExprId) -> String {
        self.constant_text_at(e, 0)
    }

    fn constant_text_at(&self, e: ast::ExprId, depth: usize) -> String {
        let src = |s: &Self| {
            let span = s.expr(e).span;
            format!(
                "src{:?}:{:?}:{:?}",
                s.unit,
                s.common_type(e),
                &s.source()[span.start..span.end]
            )
        };
        let own = |s: &Self| match s.primitive_constant(e) {
            Some(value) => format!("v{value}"),
            None => format!("at{:?}:{}", s.unit, s.expr(e).span.start),
        };
        if depth > 8 {
            return own(self);
        }
        let parts = |s: &Self, xs: &mut dyn Iterator<Item = ast::ExprId>| {
            xs.map(|x| s.constant_text_at(x, depth + 1))
                .collect::<Vec<_>>()
                .join(",")
        };
        match &self.expr(e).kind {
            ast::ExprKind::Int(span) => {
                let text = &self.source()[span.start..span.end];
                match crate::own_sdk::int_literal_value(text) {
                    Some(v) => format!("i{v}"),
                    None => src(self),
                }
            }
            ast::ExprKind::Double(span) => {
                let text: String = self.source()[span.start..span.end]
                    .chars()
                    .filter(|c| *c != '_')
                    .collect();
                match text.parse::<f64>() {
                    Ok(v) => format!("d{}", v.to_bits()),
                    Err(_) => src(self),
                }
            }
            ast::ExprKind::Bool(b) => format!("b{b}"),
            ast::ExprKind::Null => "null".to_string(),
            ast::ExprKind::String(lit) => match lit.constant_value() {
                Some(v) => format!("s{v:?}"),
                None => own(self),
            },
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                operand,
            } if matches!(
                self.expr(*operand).kind,
                ast::ExprKind::Int(_) | ast::ExprKind::Double(_)
            ) =>
            {
                format!("-{}", self.constant_text_at(*operand, depth + 1))
            }
            ast::ExprKind::Parenthesized(x) => self.constant_text_at(*x, depth + 1),
            ast::ExprKind::Identifier(_) | ast::ExprKind::Property { .. } => {
                let body = self.ctx.bodies.units.get(self.unit.0 as usize);
                match self.constant_variable(e) {
                    Some(v) => {
                        let text = self.constant_variable_text(v, depth);
                        // A generic function that the context instantiates.
                        match body.and_then(|body| body.tearoff_instantiation(e)) {
                            Some(types) => format!("inst{types:?}({text})"),
                            None => text,
                        }
                    }
                    // The same name can be another local, function or type elsewhere.
                    None => {
                        let local = body.and_then(|body| body.local_declaration(e));
                        let of = self.common_resolution(e);
                        format!("name{local:?}{of:?}{}", src(self))
                    }
                }
            }
            ast::ExprKind::InstanceCreation { arguments, .. }
            | ast::ExprKind::Call { arguments, .. } => {
                let ctor = match self.common_resolution(e) {
                    Some(dartforge_types::resolved::Resolved::Constructor(f)) => Some(*f),
                    _ => None,
                };
                let Some(ctor) = ctor else {
                    return own(self);
                };
                let mut named: Vec<(String, ast::ExprId)> = Vec::new();
                let mut positional = Vec::new();
                for a in arguments.args.iter() {
                    match a.name {
                        Some(n) => named.push((self.name(n.sym).to_string(), a.value)),
                        None => positional.push(a.value),
                    }
                }
                named.sort_by(|a, b| a.0.cmp(&b.0));
                let named: Vec<String> = named
                    .iter()
                    .map(|(n, x)| format!("{n}:{}", self.constant_text_at(*x, depth + 1)))
                    .collect();
                format!(
                    "new{ctor:?}{:?}({};{})",
                    self.common_type(e),
                    parts(self, &mut positional.into_iter()),
                    named.join(",")
                )
            }
            ast::ExprKind::List { elements, .. } | ast::ExprKind::SetOrMap { elements, .. } => {
                let mut items = Vec::new();
                for el in elements.iter() {
                    match el {
                        ast::CollectionElement::Expression(x) => items.push(*x),
                        ast::CollectionElement::MapEntry {
                            key,
                            value,
                            null_aware_key: false,
                            null_aware_value: false,
                        } => {
                            items.push(*key);
                            items.push(*value);
                        }
                        _ => return own(self),
                    }
                }
                format!(
                    "lit{:?}[{}]",
                    self.common_type(e),
                    parts(self, &mut items.into_iter())
                )
            }
            ast::ExprKind::Record {
                positional, named, ..
            } => {
                let mut fields: Vec<String> = (named.iter())
                    .map(|(n, x)| {
                        let text = self.constant_text_at(*x, depth + 1);
                        format!("{}:{text}", self.name(n.sym))
                    })
                    .collect();
                fields.sort();
                format!(
                    "rec({};{})",
                    parts(self, &mut positional.iter().copied()),
                    fields.join(",")
                )
            }
            ast::ExprKind::As { value, .. } => self.constant_text_at(*value, depth + 1),
            ast::ExprKind::TypeArguments { target, .. } => {
                format!(
                    "of{}{}",
                    src(self),
                    self.constant_text_at(*target, depth + 1)
                )
            }
            ast::ExprKind::Symbol(_) => src(self),
            _ => own(self),
        }
    }

    /// The variable that the name `e` of a constant pattern reads, unless it is a
    /// local one.
    pub(crate) fn constant_variable(
        &self,
        e: ast::ExprId,
    ) -> Option<dartforge_elements::model::VariableId> {
        use dartforge_elements::model::Element;
        match self.common_resolution(e)? {
            Resolved::Element(Element::Variable(v))
            | Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            } => Some(*v),
            Resolved::Element(Element::Function(f)) => self.ctx.program.function(*f).variable,
            _ => None,
        }
    }

    /// The key text of the constant variable `v`: its initializer's, read in
    /// the unit that declares it; a constant without one (an enum value) is
    /// the variable itself.
    fn constant_variable_text(
        &self,
        v: dartforge_elements::model::VariableId,
        depth: usize,
    ) -> String {
        if !self.ctx.program.variable(v).const_ {
            return format!("var{v:?}");
        }
        match crate::own_sdk::const_initializer(self.ctx.program, v) {
            Some((unit, init)) if unit == self.unit => self.constant_text_at(init, depth + 1),
            Some((unit, init)) => {
                FnEmitter::new(self.ctx, self.m, unit, None, true).constant_text_at(init, depth + 1)
            }
            None => format!("var{v:?}"),
        }
    }

    /// The key of the `length` that a list pattern reads: the instance getter
    /// `length` (`DynamicAccessKey`), so that `List(length: 2) && [_, _]`
    /// reads it once.
    fn list_length_key(&self, path: &str) -> String {
        format!("{path}.length")
    }

    /// Evaluates `expr` (a read of the value at `key`) at most once for
    /// `sub`, which builds the condition on the value it is given. The value
    /// is first a placeholder; how many times the condition uses it decides:
    /// none, no read (unless `must_eval`: a getter runs even for `_`); one,
    /// the read in its place; more, a temporary. A key that several places
    /// read (`PatternScope::slots`) reads into its value once, behind its
    /// flag.
    fn read_value<F>(
        &mut self,
        scope: &mut PatternScope,
        key: &str,
        expr: Js,
        must_eval: bool,
        sub: F,
    ) -> Js
    where
        F: FnOnce(&mut Self, &mut PatternScope, &Js) -> Js,
    {
        scope.next_mark += 1;
        let mark = format!("\u{1}p{}\u{1}", scope.next_mark);
        let c = sub(self, scope, &Js::prim(mark.clone()));
        let uses = c.code.matches(&mark).count();
        if uses == 0 && !must_eval {
            return c;
        }
        if let Some((flag, value)) = scope.slots.get(key).cloned() {
            let read = Js::prim(format!(
                "({flag} || ({value} = {}, {flag} = true))",
                expr.at(P_ASSIGN)
            ));
            return and(read, replace_mark(c, &mark, &value));
        }
        match uses {
            0 => and(Js::prim(format!("({}, true)", expr.at(P_ASSIGN))), c),
            1 => {
                let inline = expr.at(P_PRIMARY).into_owned();
                replace_mark(c, &mark, &inline)
            }
            _ => {
                let t = self.temp();
                let read = Js::prim(format!("({t} = {}, true)", expr.at(P_ASSIGN)));
                and(read, replace_mark(c, &mark, &t))
            }
        }
    }

    /// `test` (a call with possible effects: an operator of the value, the
    /// `==` of a constant, `containsKey`) evaluated once for all the places
    /// of `key`.
    fn shared_test(&mut self, scope: &PatternScope, key: &str, test: Js) -> Js {
        match scope.slots.get(key) {
            Some((flag, value)) => Js::new(
                format!(
                    "({flag} || ({value} = {}, {flag} = true)) && {value}",
                    test.at(P_ASSIGN)
                ),
                P_AND,
            ),
            None => test,
        }
    }

    /// The constant `e` of a pattern, or a key of a map pattern, which is compared with a
    /// value of type `matched`: it is not converted to that type.
    fn emit_pattern_constant(&mut self, e: ast::ExprId, matched: &Ty) -> (Js, Ty) {
        self.uncoerced.insert(e);
        self.emit_expr(e, Some(matched))
    }

    #[allow(clippy::too_many_arguments)]
    fn pattern_js(
        &mut self,
        scope: &mut PatternScope,
        path: &str,
        p: ast::PatternId,
        v: &Js,
        vty: &Ty,
        binds: &mut Vec<(SymbolId, Ty, String)>,
    ) -> Js {
        let pat = self.ast().pattern(p);
        let value_js = v.code.as_str();
        match &pat.kind {
            PatternKind::Wildcard { ty } => match ty {
                Some(t) => {
                    let t = self.resolve_type(*t);
                    if self.ctx.proves_subtype(vty, &t) && !vty.is_dynamic() {
                        Js::prim("true")
                    } else {
                        self.is_test(v, &t)
                    }
                }
                None => Js::prim("true"),
            },
            PatternKind::Variable { ty, name, .. } => {
                let (test, bty) = match ty {
                    Some(t) => {
                        let t = self.resolve_type(*t);
                        if self.ctx.proves_subtype(vty, &t) && !vty.is_dynamic() {
                            (None, t)
                        } else {
                            (Some(self.is_test(v, &t)), t)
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
                        let j = if self.hoist_pattern_vars && self.wildcard != Some(name.sym) {
                            let j = self.temp();
                            self.declare_js(name.sym, j.clone(), bty.clone());
                            j
                        } else {
                            self.declare(name.sym, bty.clone())
                        };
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
                    Some(t) if !crate::own_sdk::is_top(self.ctx, &t) => {
                        if self.checks.explicit_casts {
                            self.as_cast(v, &t).code
                        } else {
                            self.trusted_from(v, vty, &t).code
                        }
                    }
                    _ => value_js.to_string(),
                };
                // Inside a `try` or a local function, where a failure leaves
                // the variables observable, a pattern assignment writes them
                // only once the whole pattern has matched and its
                // conversions have passed: the value waits in a temporary.
                // Elsewhere each is written when matched, as the CFE does
                // (`hasObservableEffect`, `DelayedAssignment`).
                let write = |me: &mut Self, value: String| {
                    if me.pattern_assign {
                        me.local_write(name.sym, &jsn, &Js::new(value, P_ASSIGN))
                            .code
                    } else {
                        format!("{jsn} = {value}")
                    }
                };
                let assign = if self.pattern_assign && (self.try_depth > 0 || self.fn_depth > 0) {
                    let t = self.temp();
                    let delayed = write(self, t.clone());
                    scope.writes.push(delayed);
                    Js::prim(format!("({t} = {value}, true)"))
                } else {
                    Js::prim(format!("({}, true)", write(self, value)))
                };
                match test {
                    Some(t) => and(t, assign),
                    None => assign,
                }
            }
            PatternKind::Constant(e) => {
                // The expression of a constant pattern is a constant (`const
                // (<int>[42])` is canonical).
                let saved = std::mem::replace(&mut self.in_const, true);
                let (c, cty) = self.emit_pattern_constant(*e, vty);
                self.in_const = saved;
                let test = self.emit_equals(&c, &cty, v, vty);
                let key = constant_key(path, &self.constant_text(*e));
                self.shared_test(scope, &key, test)
            }
            PatternKind::Relational { op, value } => {
                let saved = std::mem::replace(&mut self.in_const, true);
                // `== .x` / `!= .x` (3.10): the shorthand uses the type of the matched value.
                let (c, cty) = if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
                    let matched = vty.clone();
                    self.with_shorthand_context(*value, &matched, |s| s.emit_expr(*value, None))
                } else if self.by_extension(p) {
                    // No context: the cast to the parameter, where the type is not its, is
                    // one of the program (`isImplicit`, 3.14.5 `matching_expressions.dart:827`).
                    let (c, cty) = self.emit_expr(*value, None);
                    match self.common_operand_type(*value) {
                        Some(parameter) if self.checks.explicit_casts => {
                            (self.as_cast(&c, &parameter), parameter)
                        }
                        _ => (c, cty),
                    }
                } else {
                    // The operand's context is the operator's parameter type
                    // (a generic function constant is instantiated for it).
                    let param = self.common_operand_type(*value).or_else(|| {
                        self.ctx
                            .lookup_member(
                                &vty.non_null(),
                                crate::expr::binop_name(*op),
                                false,
                                self.lib,
                            )
                            .and_then(|m| match self.ctx.member_ty(&m) {
                                Ty::Fn { pos, .. } => pos.first().cloned(),
                                _ => None,
                            })
                    });
                    self.emit_expr(*value, param.as_ref())
                };
                self.in_const = saved;
                let key = relational_key(path, *op, &self.constant_text(*value))
                    + &self.relational_member_key(p).unwrap_or_default();
                match op {
                    BinaryOp::Eq | BinaryOp::NotEq => {
                        let test = self.emit_equals(v, vty, &c, &cty);
                        let test = self.shared_test(scope, &key, test);
                        if *op == BinaryOp::Eq {
                            test
                        } else {
                            Js::new(format!("!{}", test.at(P_UNARY)), P_UNARY)
                        }
                    }
                    _ => {
                        let (test, ty) = match self.pattern_operator(p, *op, v, vty, &c) {
                            Some(test) => test,
                            None => self.emit_binop_values(*op, v.clone(), vty, c, &cty, None),
                        };
                        // The CFE writes this cast as an explicit `as bool`
                        // (`visitRelationalPattern`): `-O3` and `-O4` keep it.
                        let bool_ = self.ctx.t_bool();
                        let test = if self.checks.explicit_casts
                            && !self.ctx.proves_subtype(&ty, &bool_)
                        {
                            self.as_cast(&test, &bool_)
                        } else {
                            test
                        };
                        self.shared_test(scope, &key, test)
                    }
                }
            }
            PatternKind::Or(a, b) => {
                let ca = self.pattern_js(scope, path, *a, v, vty, binds);
                let cb = self.pattern_js(scope, path, *b, v, vty, binds);
                or(ca, cb)
            }
            PatternKind::And(a, b) => {
                let ca = self.pattern_js(scope, path, *a, v, vty, binds);
                let cb = self.pattern_js(scope, path, *b, v, vty, binds);
                and(ca, cb)
            }
            PatternKind::NullCheck(inner) => {
                let c = self.pattern_js(scope, path, *inner, v, &vty.non_null(), binds);
                and(Js::new(format!("{} != null", v.at(P_EQ)), P_EQ), c)
            }
            PatternKind::NullAssert(inner) => {
                let path = format!("{path}!");
                let c = self.pattern_js(scope, &path, *inner, v, &vty.non_null(), binds);
                and(
                    Js::prim(format!(
                        "({} != null || dart.nullCheck({value_js}))",
                        v.at(P_EQ)
                    )),
                    c,
                )
            }
            PatternKind::Cast { pattern, ty } => {
                let t = self.resolve_type(*ty);
                let path = cast_path(path, &t);
                let cast = if self.checks.explicit_casts {
                    self.as_cast(v, &t)
                } else {
                    self.trusted_from(v, vty, &t)
                };
                if cast.code == v.code {
                    return self.pattern_js(scope, &path, *pattern, &cast, &t, binds);
                }
                // The cast runs even when the subpattern is statically true
                // (`(A() || B()) as A` throws for a `B`), and only once.
                let temp = self.temp();
                let inner =
                    self.pattern_js(scope, &path, *pattern, &Js::prim(temp.clone()), &t, binds);
                and(
                    Js::prim(format!("({temp} = {}, true)", cast.at(P_ASSIGN))),
                    inner,
                )
            }
            PatternKind::Parenthesized(inner) => {
                self.pattern_js(scope, path, *inner, v, vty, binds)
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
                let is_test = if !(self.ctx.proves_subtype(vty, &list_ty) && !vty.is_dynamic()) {
                    self.is_test(v, &list_ty)
                } else {
                    Js::prim("true")
                };
                let rest = elements
                    .iter()
                    .position(|e| matches!(e, ast::ListPatternElement::Rest(_)));
                let n = elements.len();
                let len_access = self.member_access(&list_ty, "length", false);
                let get = self.member_access(&list_ty, "[]", false);
                let sublist = self.member_access(&list_ty, "sublist", false);
                let recv = v.at(P_PRIMARY).into_owned();
                let len_read = Js::prim(format!("{recv}{len_access}"));
                let len_key = self.list_length_key(path);
                // `length` is read once (when something uses it), then the
                // elements in order; an element whose pattern tests nothing
                // (`_`) is not read.
                let rest_of = self.read_value(scope, &len_key, len_read, false, |s, scope, len| {
                    let mut conds = Vec::new();
                    match rest {
                        // `[]` is `length <= 0`, as in the CFE.
                        None if n == 0 => {
                            conds.push(Js::new(format!("{} <= 0", len.at(P_REL)), P_REL))
                        }
                        None => conds.push(Js::new(format!("{} === {n}", len.at(P_EQ)), P_EQ)),
                        Some(_) if n > 1 => {
                            conds.push(Js::new(format!("{} >= {}", len.at(P_REL), n - 1), P_REL))
                        }
                        Some(_) => {}
                    }
                    for (i, el) in elements.iter().enumerate() {
                        match el {
                            ast::ListPatternElement::Pattern(q) => {
                                let idx = match rest {
                                    Some(r) if i > r => {
                                        format!("{} - {}", len.at(P_ADD), n - i)
                                    }
                                    _ => i.to_string(),
                                };
                                let key = element_key(path, i, n, rest);
                                let read = Js::prim(format!("{recv}{get}({idx})"));
                                let q = *q;
                                let elem_ty = elem_ty.clone();
                                let c = s.read_value(scope, &key, read, false, |s, scope, e| {
                                    s.pattern_js(scope, &key, q, e, &elem_ty, binds)
                                });
                                conds.push(c);
                            }
                            ast::ListPatternElement::Rest(Some(q)) => {
                                let after = n - i - 1;
                                let read = if after == 0 {
                                    Js::prim(format!("{recv}{sublist}({i})"))
                                } else {
                                    Js::prim(format!(
                                        "{recv}{sublist}({i}, {} - {after})",
                                        len.at(P_ADD)
                                    ))
                                };
                                let key = sublist_key(path, i, after);
                                let q = *q;
                                let list_ty = list_ty.clone();
                                let c = s.read_value(scope, &key, read, false, |s, scope, r| {
                                    s.pattern_js(scope, &key, q, r, &list_ty, binds)
                                });
                                conds.push(c);
                            }
                            ast::ListPatternElement::Rest(None) => {}
                        }
                    }
                    join_and(conds)
                });
                and(is_test, rest_of)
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
                    conds.push(self.is_test(v, &map_ty));
                }
                let contains = self.member_access(&map_ty, "containsKey", false);
                let get = self.member_access(&map_ty, "[]", false);
                let recv = v.at(P_PRIMARY).into_owned();
                // `null is V`: whether a `null` from `[]` may be a present
                // key's value, so that `containsKey` decides (the CFE's
                // `m[k] != null || null is V && m.containsKey(k)`).
                let null_value = if vt.is_nullable() {
                    Some(Js::prim("true"))
                } else if self.ctx.is_potentially_nullable(&vt) {
                    Some(self.is_test(&Js::prim("null"), &vt))
                } else {
                    None
                };
                for e in entries.iter() {
                    let saved = std::mem::replace(&mut self.in_const, true);
                    let (k, _) = self.emit_pattern_constant(e.key, &kt);
                    self.in_const = saved;
                    let ktext = self.constant_text(e.key);
                    let key = map_get_key(path, &ktext);
                    let contains_key = map_contains_key(path, &ktext);
                    let read = Js::prim(format!("{recv}{get}({})", k.code));
                    let (value_pattern, vt) = (e.value, vt.clone());
                    let null_value = null_value.clone();
                    // The lookup runs even when the value's pattern tests
                    // nothing.
                    let c = self.read_value(scope, &key, read, true, |s, scope, x| {
                        let not_null = Js::new(format!("{} != null", x.at(P_EQ)), P_EQ);
                        let present = match null_value {
                            Some(null_value) => {
                                let has = Js::prim(format!("{recv}{contains}({})", k.code));
                                let has = s.shared_test(scope, &contains_key, has);
                                or(not_null, and(null_value, has))
                            }
                            None => not_null,
                        };
                        let sub = s.pattern_js(scope, &key, value_pattern, x, &vt, binds);
                        and(present, sub)
                    });
                    conds.push(c);
                }
                join_and(conds)
            }
            PatternKind::Record { fields } => {
                // The pattern's shape: positional count and sorted names.
                let npos = fields
                    .iter()
                    .filter(|f| self.pattern_field_name(f).is_none())
                    .count();
                let mut names: Vec<String> = fields
                    .iter()
                    .filter_map(|f| self.pattern_field_name(f))
                    .collect();
                names.sort();
                // The field types: the value's when it is a record of this
                // shape, else `Object?` (`dynamic` for a `dynamic` value).
                let same_shape = match &vty.non_null() {
                    Ty::Record { pos, named, .. } => {
                        pos.len() == npos
                            && named.len() == names.len()
                            && named.iter().all(|(n, _)| names.contains(n))
                    }
                    _ => false,
                };
                let (pos_tys, named_tys): (Vec<Ty>, Vec<(String, Ty)>) = match &vty.non_null() {
                    Ty::Record { pos, named, .. } if same_shape => (pos.clone(), named.clone()),
                    _ => {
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
                // A record of another shape never matches: only a value
                // statically of this very shape skips the test.
                if !(same_shape && !vty.is_nullable()) {
                    conds.push(self.is_test(v, &rec_ty));
                }
                let recv = v.at(P_PRIMARY).into_owned();
                let mut pi = 0;
                for f in fields.iter() {
                    let (sub, fty) = match self.pattern_field_name(f) {
                        Some(n) => (
                            format!("{recv}{}", js::record_field_access(&n)),
                            named_tys
                                .iter()
                                .find(|(x, _)| *x == n)
                                .map(|(_, t)| t.clone())
                                .unwrap_or(Ty::Dynamic),
                        ),
                        None => {
                            pi += 1;
                            (
                                format!("{recv}.${pi}"),
                                pos_tys.get(pi - 1).cloned().unwrap_or(Ty::Dynamic),
                            )
                        }
                    };
                    // A field of a record is a plain property: read where used.
                    let sub_path = format!("{path}{}", &sub[recv.len()..]);
                    let c =
                        self.pattern_js(scope, &sub_path, f.pattern, &Js::prim(sub), &fty, binds);
                    conds.push(c);
                }
                join_and(conds)
            }
            PatternKind::Object { ty, fields } => {
                let (t, nominal) = self.object_pattern_type(p, *ty);
                // The members are seen by the type that inference completed (`Box<int>`
                // for `Box(:f)` of a `Box<int>`). The value matched already says those
                // arguments, which the test does not repeat.
                let seen = match nominal {
                    Some(_) => None,
                    None => self.common_pattern_type(p),
                };
                let seen =
                    (seen.filter(|s| matches!(s, Ty::Iface { .. }))).unwrap_or_else(|| t.clone());
                let mut conds = Vec::new();
                if !(self.ctx.proves_subtype(vty, &t) && !vty.is_dynamic()) {
                    conds.push(self.is_test(v, &t));
                }
                for f in fields.iter() {
                    let Some(n) = self.pattern_field_name(f) else {
                        continue;
                    };
                    let key = self.object_field_key(path, f.pattern, &n, nominal.as_ref());
                    let read = match self.pattern_field_member(f.pattern) {
                        Some(Resolved::ExtensionMember { extension, .. }) => {
                            self.forced_ext = Some(ExtensionAccess(
                                extension,
                                ExtensionSite::Pattern(f.pattern),
                            ));
                            self.try_extension_get(v, &t, &n)
                        }
                        resolved => resolved
                            .and_then(|r| self.resolved_ext_type_member(&r))
                            .map(|(c, m)| self.ext_type_read_on(v, nominal.clone(), c, m)),
                    };
                    let of_object = read.is_none();
                    let (g, gty) = match read {
                        Some(read) => read,
                        None => self.emit_member_get(v, &seen, &n, None),
                    };
                    let field_pattern = f.pattern;
                    // The getter runs even when its pattern tests nothing.
                    let c = self.read_value(scope, &key, g, true, |s, scope, x| {
                        // The check is of each pattern, and not of the read, which
                        // another one may have made through another type
                        // (`Box<int>(f: null) || Box<num>(f: _)`).
                        let checked = of_object.then(|| {
                            let shown = nominal.clone();
                            s.seen_value_check(x.clone(), None, shown, &seen, &n, &gty, true)
                        });
                        let Some(checked) = checked.filter(|c| c.code != x.code) else {
                            return s.pattern_js(scope, &key, field_pattern, x, &gty, binds);
                        };
                        let t = s.temp();
                        let x = Js::prim(t.clone());
                        let c = s.pattern_js(scope, &key, field_pattern, &x, &gty, binds);
                        and(Js::prim(format!("({t} = {}, true)", checked.code)), c)
                    });
                    conds.push(c);
                }
                join_and(conds)
            }
        }
    }

    /// The type of the object pattern `p`, written `ty`, and, when that is
    /// an extension type, its nominal type (the first is then the erased one).
    fn object_pattern_type(&mut self, p: ast::PatternId, ty: ast::TypeId) -> (Ty, Option<Ty>) {
        let unit = &self.ctx.bodies.units[self.unit.0 as usize];
        let object = unit.pattern_types.get(&p).copied();
        let nominal = object.and_then(|t| self.nominal_extension_type(t));
        let common = nominal.as_ref().and_then(|_| self.common_pattern_type(p));
        (common.unwrap_or_else(|| self.resolve_type(ty)), nominal)
    }

    /// The member that inference found for the object pattern field whose
    /// subpattern is `field`.
    fn pattern_field_member(&self, field: ast::PatternId) -> Option<Resolved> {
        let unit = &self.ctx.bodies.units[self.unit.0 as usize];
        unit.field_elements.get(&field).cloned()
    }

    /// The key of the read that an object pattern (of the extension type
    /// `nominal`, if it is one) makes for its field `n`, as the CFE's
    /// `createPropertyGetExpression`: an instance member, or a dynamic one, by
    /// its name alone (`DynamicAccessKey`: the same call on the same value runs
    /// the same member, whatever the type that named it); a member of an
    /// extension or extension type by the member and its type arguments
    /// (`StaticAccessKey`).
    fn object_field_key(
        &self,
        path: &str,
        field: ast::PatternId,
        n: &str,
        nominal: Option<&Ty>,
    ) -> String {
        let member = self
            .pattern_field_member(field)
            .and_then(|r| self.static_member_key(&r, field, nominal));
        format!("{path}.{n}{}", member.unwrap_or_default())
    }

    /// Whether the operator of the relational pattern `p` is that of an extension.
    fn by_extension(&self, p: ast::PatternId) -> bool {
        let unit = &self.ctx.bodies.units[self.unit.0 as usize];
        matches!(
            unit.relational_operators.get(&p),
            Some(Resolved::ExtensionMember { .. })
        )
    }

    /// What identifies the extension operator that the relational pattern `p`
    /// calls; `None` for an instance operator.
    fn relational_member_key(&self, p: ast::PatternId) -> Option<String> {
        let unit = &self.ctx.bodies.units[self.unit.0 as usize];
        let resolved = unit.relational_operators.get(&p)?;
        let matched = unit.matched_types.get(&p).copied();
        let nominal = matched.and_then(|t| self.nominal_extension_type(t));
        self.static_member_key(resolved, p, nominal.as_ref())
    }

    /// The member of an extension or extension type that the pattern `p`
    /// calls, with the type arguments it receives (the CFE's
    /// `StaticAccessKey`); `None` for an instance member. `nominal` is the
    /// extension type of the receiver.
    fn static_member_key(
        &self,
        resolved: &Resolved,
        p: ast::PatternId,
        nominal: Option<&Ty>,
    ) -> Option<String> {
        if let Resolved::ExtensionMember { member, .. } = resolved {
            let unit = &self.ctx.bodies.units[self.unit.0 as usize];
            let args = unit.extension_arguments_at(ExtensionSite::Pattern(p));
            return Some(format!("@{member:?}<{args:?}>"));
        }
        let (owner, member) = self.resolved_ext_type_member(resolved)?;
        let args = self.owner_args(nominal.cloned(), owner);
        Some(format!("@{member:?}<{args:?}>"))
    }

    /// The operator of an extension or extension type that the relational
    /// pattern `p` calls on `recv`; `None` for an instance operator.
    fn pattern_operator(
        &mut self,
        p: ast::PatternId,
        op: BinaryOp,
        recv: &Js,
        ty: &Ty,
        rhs: &Js,
    ) -> Option<(Js, Ty)> {
        let unit = &self.ctx.bodies.units[self.unit.0 as usize];
        match unit.relational_operators.get(&p)? {
            Resolved::ExtensionMember { extension, .. } => {
                self.forced_ext = Some(ExtensionAccess(*extension, ExtensionSite::Pattern(p)));
                self.binary_extension_call(recv, ty, crate::expr::binop_name(op), rhs)
            }
            r => {
                let (class, MemberRef::Function(f)) = self.resolved_ext_type_member(r)? else {
                    return None;
                };
                let nominal = unit
                    .matched_types
                    .get(&p)
                    .and_then(|t| self.nominal_extension_type(*t));
                Some(self.ext_type_operator_on(recv, nominal, class, f, std::slice::from_ref(rhs)))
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

/// The path of the matched value itself in the keys of a pattern's reads.
const ROOT: &str = "v";

/// The reads shared by the patterns that match one value
/// ([`FnEmitter::pattern_scope`]).
#[derive(Default)]
pub struct PatternScope {
    /// Key of a read that several places may make: its flag (read already)
    /// and the temporary that holds what it gave.
    slots: HashMap<String, (String, String)>,
    /// Counter of the placeholders of [`FnEmitter::read_value`].
    next_mark: u32,
    /// The writes of a pattern assignment, made after the whole pattern
    /// matched ([`FnEmitter::pattern_cond`]).
    writes: Vec<String>,
}

/// Key of the getter-free comparisons: a constant pattern (`c == v`, the
/// constant's `==`), a bare constant identifier, and a relational pattern
/// (`v op c`, the value's operator; `!=` shares the key of `==`).
fn constant_key(path: &str, constant: &str) -> String {
    format!("{path} const== {constant}")
}

fn relational_key(path: &str, op: BinaryOp, constant: &str) -> String {
    let op = if op == BinaryOp::NotEq {
        BinaryOp::Eq
    } else {
        op
    };
    format!("{path} {op:?} {constant}")
}

/// Key of a list element: `[i]` before the rest, `[-k]` (the `k`-th from
/// the end) after it.
fn element_key(path: &str, i: usize, n: usize, rest: Option<usize>) -> String {
    match rest {
        Some(r) if i > r => format!("{path}[-{}]", n - i),
        _ => format!("{path}[{i}]"),
    }
}

fn sublist_key(path: &str, start: usize, after: usize) -> String {
    format!("{path}[{start}:-{after}]")
}

fn map_get_key(path: &str, key: &str) -> String {
    format!("{path}[{key}]")
}

fn map_contains_key(path: &str, key: &str) -> String {
    format!("{path}.containsKey({key})")
}

/// The value after `as T` is a value of its own (the CFE's `AsKey`).
fn cast_path(path: &str, t: &Ty) -> String {
    format!("({path} as {t:?})")
}

/// What reading a key again could give ([`FnEmitter::pattern_scope`]), from
/// the least to the most certain.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Read {
    /// The read may run code of the program, or read what such code writes.
    Effect,
    /// Free of effects (a plain field), but code with an effect could write
    /// what it reads.
    Plain,
    /// Free of effects and of anything that could change it: a `final`
    /// plain field, the comparison of a literal with the value.
    Stable,
}

/// The places of each key of a group of patterns, and the least certain of
/// their reads ([`FnEmitter::pattern_scope`]).
#[derive(Default)]
struct ReadCounts {
    places: HashMap<String, (usize, Read)>,
    /// Some read may have an effect.
    effects: bool,
}

impl ReadCounts {
    fn add(&mut self, key: String, read: Read) {
        self.effects |= read == Read::Effect;
        let entry = self.places.entry(key).or_insert((0, read));
        entry.0 += 1;
        entry.1 = entry.1.min(read);
    }
}

fn replace_mark(c: Js, mark: &str, with: &str) -> Js {
    Js::new(c.code.replace(mark, with), c.prec)
}

/// `a && b`, dropping a `true` side (`&&` is associative: neither side needs
/// parentheses for another `&&`).
fn and(a: Js, b: Js) -> Js {
    if a.code == "true" {
        return b;
    }
    if b.code == "true" {
        return a;
    }
    Js::new(format!("{} && {}", a.at(P_AND), b.at(P_AND)), P_AND)
}

fn or(a: Js, b: Js) -> Js {
    Js::new(format!("{} || {}", a.at(P_OR), b.at(P_OR)), P_OR)
}

fn join_and(conds: Vec<Js>) -> Js {
    conds.into_iter().fold(Js::prim("true"), and)
}
