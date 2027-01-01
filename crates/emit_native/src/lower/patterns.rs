//! Patterns (P3): matching as a decision tree over the tests the
//! lowering already has (`test_type`, Dart's `==`, comparisons).
//!
//! The semantics is that of the patterns specification (`patterns-feature-
//! specification.md`, "Pattern matching"): each subpattern is tested from
//! left to right; the first one that fails branches to the failure
//! block; the variables are bound as matching proceeds; `||`
//! tries the second side only if the first fails; a constant pattern matches if
//! `constant == value` (the constant's `==`); a relational one is `value op
//! operand`; a list one checks the exact length (or the minimum, with `...`);
//! a map one reads each key and checks `containsKey` for a null value; an object
//! one tests the type and reads the getters by name. Each member of the matched
//! value is read once in the whole construct (`match_cache.rs`).
//!
//! The statements and expressions with patterns (`switch`, `if-case`, declaration and
//! assignment by pattern, `for-in` with a pattern) are at the end.

use super::fn_builder::FnBuilder;
use super::locals::Mode;
use super::match_cache::Matched;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{ClassId, Element, FunctionKind};
use dartforge_frontend::ast::{self, BinaryOp, ExprId, ExprKind, PatternId, PatternKind, StmtId};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::ExtensionSite;
use dartforge_types::resolved::{MemberRef, Resolved};
use std::collections::HashSet;

/// How a pattern binds the names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Linkage {
    /// Declaration pattern (`var (a, b) = …`, `case`): declares.
    Declare,
    /// Assignment pattern (`(a, b) = …`): writes into existing variables.
    Assign,
}

/// A `switch` statement driven by the index of an enum value
/// (`FnBuilder::enum_switch_plan`): the `(index, case)` pairs, the position of
/// the `default` clause, and whether the value may be null.
struct EnumSwitchPlan {
    cases: Vec<(i64, usize)>,
    default_case: Option<usize>,
    nullable: bool,
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Continues ahead if `cond` (an `i1`), otherwise branches to `failure`.
    fn require(&mut self, cond: Operand, failure: BlockId) {
        let cond = self.to_bool(cond);
        let ok = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond,
            then_block: ok,
            else_block: failure,
        });
        self.set_block(ok);
    }

    /// Binds the name of a variable pattern to the value.
    fn link_default(
        &mut self,
        name_str: ast::Name,
        val_ref: Operand,
        linkage: Linkage,
        linked: &mut HashSet<SymbolId>,
        span: Span,
    ) {
        if linkage == Linkage::Assign {
            // As in the CFE (`hasObservableEffect`): where the program can see
            // the variables after a failure, they keep their values until the
            // whole pattern has matched; elsewhere each is written when matched.
            match self.match_cache.as_mut() {
                Some(matching) if self.in_try_or_local_function => {
                    matching.writes.push((name_str, val_ref));
                }
                _ => self.write_variable(name_str, val_ref, name_str.span),
            }
            return;
        }
        if linked.contains(&name_str.sym) {
            self.write_variable(name_str, val_ref, span);
            return;
        }
        let ty = self.local_repr_of(name_str.span.start);
        self.declare_variable(name_str.sym, name_str.span.start, ty, val_ref);
        linked.insert(name_str.sym);
    }

    /// Writes a variable that already exists.
    fn write_variable(&mut self, name_str: ast::Name, val_ref: Operand, span: Span) {
        if self.store_local(name_str.sym, val_ref.clone()).is_none() {
            // Assignment by pattern to a name that is not a local: through the
            // lexical scope (field, global).
            match self.resolve_by_name(name_str.sym) {
                Some(dartforge_types::resolved::Resolved::Element(Element::Variable(vid))) => {
                    self.store_global(vid, val_ref, span);
                }
                Some(dartforge_types::resolved::Resolved::Member {
                    member: dartforge_types::resolved::MemberRef::Variable(vid),
                    ..
                }) if !super::is_global(self.ctx, vid) => {
                    if let Some(this) = self.this_param.clone() {
                        self.store_field(this, vid, val_ref, span);
                    }
                }
                _ => {
                    let n = self.ctx.symbol_name(name_str.sym).to_string();
                    self.unsupported(&format!("pattern assignment to `{n}`"), span);
                }
            }
        }
    }

    /// The member of an extension of the program or of an extension type that
    /// inference resolved for a pattern.
    fn pattern_static_member(&self, resolved: Option<&Resolved>) -> Option<MemberRef> {
        match resolved {
            Some(Resolved::ExtensionMember { member, .. })
                if super::user_function(self.ctx, member.0 as usize) =>
            {
                Some(MemberRef::Function(*member))
            }
            _ => self.resolved_member_te(resolved),
        }
    }

    /// `a == b` of a constant pattern (`a` is the constant) or of `== b` (`a` is
    /// the matched value), with `a` of static type `of`. The `==` of a `String`
    /// belongs to the SDK: identity, length, hash and then the code units.
    fn constant_equality(
        &mut self,
        a: Operand,
        of: Option<dartforge_types::TypeId>,
        b: Operand,
        span: Span,
    ) -> Operand {
        let reference = |s: &Self, v: &Operand| s.operand_type(v) == Type::Ref;
        if of == Some(self.ctx.core.string) && reference(self, &a) && reference(self, &b) {
            return self.string_equality(a, b);
        }
        self.operate(BinaryOp::Eq, a, b, false, span)
    }

    /// The value that pattern `p` compares with the number `other`, out of its box
    /// when an earlier pattern made it an `int` or a `double`: in
    /// `case int v && > 5` over an `Object`, the value of `> 5` is an `int`.
    fn promoted_number(&mut self, p: PatternId, value: Operand, other: &Operand) -> Operand {
        if self.operand_type(&value) != Type::Ref
            || !Self::is_numeric_scalar(self.operand_type(other))
        {
            return value;
        }
        let of = self.matched_type(p);
        if of == Some(self.ctx.core.int) {
            self.coerce(value, Type::I64)
        } else if of == Some(self.ctx.core.double) {
            self.coerce(value, Type::F64)
        } else {
            value
        }
    }

    /// Matching a value against `p` runs no code of the program, and neither
    /// does a read of the variables it binds, which go into `inner` (the
    /// variables whose scope is open, as in `statement_without_calls`).
    ///
    /// A constant pattern calls the `==` of the constant, whatever the value is:
    /// that of the SDK, for a constant of the core library and for an enum. A
    /// relational pattern calls the operator of the value, which then has to be
    /// an `int`, a `double`, a `bool` or a `String`, and not the one of an extension. An
    /// object pattern calls its getters.
    pub(super) fn pattern_without_calls(
        &self,
        ast: &ast::Ast,
        p: PatternId,
        inner: &mut Vec<SymbolId>,
    ) -> bool {
        // The `==` of these belongs to the SDK.
        let plain = |t: Option<dartforge_types::TypeId>| {
            let c = &self.ctx.core;
            self.core_value(t) || t == Some(c.null)
        };
        let constant = |e: ExprId| {
            super::members::literal_pattern(ast, e)
                || matches!(ast.expr(e).kind, ExprKind::Property { .. })
                    && (plain(self.ctx.get_type(self.unit_id, e))
                        || super::enums::certified_enum_constant(self.ctx, self.unit_id, e)
                            .is_some_and(|(c, _)| {
                                super::enums::enum_identity_operator(self.ctx, c)
                            }))
        };
        match &ast.pattern(p).kind {
            PatternKind::Wildcard { ty: _ } => true,
            // A bare name is a constant. One that the body declares is not
            // known yet.
            PatternKind::Variable {
                ty: None,
                name,
                var_: false,
                final_: false,
            } if self.ctx.symbol_name(name.sym) != "_" => {
                !inner.contains(&name.sym) && plain(self.named_constant(name.sym).map(|(_, t)| t))
            }
            PatternKind::Variable {
                ty: _,
                name,
                var_: _,
                final_: _,
            } => {
                inner.push(name.sym);
                self.core_value(self.ctx.local_type(self.unit_id, name.span.start))
            }
            PatternKind::Constant(e) => constant(*e),
            PatternKind::Relational { op: _, value } => {
                let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
                self.pattern_static_member(unit.relational_operators.get(&p))
                    .is_none()
                    && self.core_value(self.matched_type(p))
                    && (constant(*value)
                        || matches!(&ast.expr(*value).kind, ExprKind::Identifier(n)
                            if !inner.contains(&n.sym)
                                && plain(self.named_constant(n.sym).map(|(_, t)| t))))
            }
            PatternKind::Or(a, b) | PatternKind::And(a, b) => {
                self.pattern_without_calls(ast, *a, inner)
                    && self.pattern_without_calls(ast, *b, inner)
            }
            PatternKind::Parenthesized(x) | PatternKind::NullCheck(x) => {
                self.pattern_without_calls(ast, *x, inner)
            }
            PatternKind::Object { ty: _, fields } => fields.is_empty(),
            PatternKind::NullAssert(_)
            | PatternKind::Cast { .. }
            | PatternKind::List { .. }
            | PatternKind::Map { .. }
            | PatternKind::Record { .. } => false,
        }
    }

    /// The program class named by an annotated type, if it is one.
    fn type_class(&self, ty: &ast::TypeAnnotation) -> Option<ClassId> {
        let ast::TypeKind::Named { name, .. } = &ty.kind else {
            return None;
        };
        let last_one = name.last()?;
        // The parameter hides a class of its name (N193).
        if name.len() == 1 && self.type_variable_recipe(last_one.sym).is_some() {
            return None;
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        let binding = match &name[..] {
            [p, t] => self.ctx.program.lookup_prefixed(lib, p.sym, t.sym),
            _ => self.ctx.program.lookup(lib, last_one.sym),
        };
        match binding?.getter {
            Some(Element::Class(c)) => Some(c),
            _ => None,
        }
    }

    /// Reads member `name` of `value` for an object pattern: through the class
    /// of the pattern when it belongs to the program, otherwise through dynamic dispatch.
    fn read_pattern_member(
        &mut self,
        val_ref: Operand,
        class: Option<ClassId>,
        name_str: SymbolId,
        origin: ExprId,
        span: Span,
    ) -> Operand {
        let text = self.ctx.symbol_name(name_str).to_string();
        if let Some(c) = class
            && self
                .ctx
                .compiled_library(self.ctx.program.classes[c.0 as usize].library)
            && !self.ctx.is_extension_type(c)
        {
            // `index`/`name` of an enum.
            if let Some(op) = self.enum_access(c, &text, None, val_ref.clone()) {
                return op;
            }
            for k in crate::lower::members::linearization(self.ctx, c) {
                let cl = &self.ctx.program.classes[k.0 as usize];
                if !self.ctx.compiled_library(cl.library) {
                    break;
                }
                if let Some(f) = self.ctx.declared_for(k, name_str, self.library()) {
                    let fid = f.0 as usize;
                    if let Some(vid) = self.ctx.program.functions[fid].variable {
                        return self.read_field_with_late(val_ref, vid, span);
                    }
                    if self.ctx.program.functions[fid].kind == FunctionKind::Getter {
                        return self.call_member(val_ref, fid, &[], span);
                    }
                    return self.method_tearoff(val_ref, fid, span);
                }
                if let Some(v) = self.ctx.field_for(k, name_str, self.library()) {
                    return self.read_field_with_late(val_ref, v, span);
                }
            }
        }
        // A field of a record (`R3<int, String, bool>(:var $1, :var $5)`): by
        // the record's shape, the other values through the selector.
        let positional = dartforge_frontend::ast::record_position(&text).is_some();
        if class.is_none() && (positional || !self.shapes_with_field(&text).is_empty()) {
            let v = val_ref.clone();
            let name = text.clone();
            let mut rest = |s: &mut Self| s.property_by_selector(v.clone(), &name, origin, span);
            if let Some(r) = self.read_record_field(val_ref.clone(), &text, &mut rest) {
                return self.coerce(r, Type::Ref);
            }
        }
        let r = self.property_by_selector(val_ref, &text, origin, span);
        self.coerce(r, Type::Ref)
    }

    /// Matches an operand and its source expression against pattern `p`; on failure
    /// branches to `failure`. The expression supplies SDK member resolution by name.
    pub(crate) fn match_pattern(
        &mut self,
        ast: &ast::Ast,
        p: PatternId,
        value: Matched,
        failure: BlockId,
        linkage: Linkage,
        linked: &mut HashSet<SymbolId>,
    ) {
        let Matched {
            value: val_ref,
            origin,
            key,
        } = value.clone();
        let pat = ast.pattern(p);
        let span = pat.span;
        // `<int>[…]`/`<K, V>{…}`: the value must be a `List<int>`/`Map<K, V>`
        // (RTI); after that, the matching of the elements is the usual one.
        if let PatternKind::List { type_args, .. } | PatternKind::Map { type_args, .. } = &pat.kind
            && !type_args.is_empty()
        {
            let class = match &pat.kind {
                PatternKind::List { .. } => self.ctx.core.list_class,
                _ => self.ctx.core.map_class,
            };
            let mut r = super::rti::Recipe {
                text: String::new(),
                variables: false,
            };
            let mut ok = class.is_some();
            if let Some(c) = class {
                r.text.push_str(&format!("C{}<", self.ctx.id_rti(c)));
                for (i, a) in type_args.iter().enumerate() {
                    if i > 0 {
                        r.text.push(',');
                    }
                    match self.annotation_recipe(ast.ty(*a)) {
                        Some(x) => {
                            r.text.push_str(&x.text);
                            r.variables |= x.variables;
                        }
                        None => ok = false,
                    }
                }
                r.text.push('>');
            }
            if !ok {
                self.unsupported("collection pattern with an unresolved type argument", span);
                return;
            }
            let t = self.recipe_rti(&r);
            let v = self.coerce(val_ref.clone(), Type::Ref);
            let e = self.test_rti(v, t);
            self.require(e, failure);
        }
        match &pat.kind {
            PatternKind::Wildcard { ty } => {
                if let Some(t) = ty {
                    let ok = self.test_type(ast.ty(*t), val_ref);
                    self.require(ok, failure);
                }
            }
            PatternKind::Variable {
                ty: None,
                name,
                var_: false,
                final_: false,
            } if self.refutable_pattern
                && linkage == Linkage::Declare
                && self.ctx.symbol_name(name.sym) != "_" =>
            {
                // In a matching pattern, a bare name is a constant
                // pattern (patterns specification, "Constant patterns"):
                // it matches if `constant == value`.
                let c = match self.read_local_by_name(name.sym) {
                    Some(v) => v,
                    None => match self.read_unresolved_name(name.sym, span) {
                        Some(v) => v,
                        None => {
                            let n = self.ctx.symbol_name(name.sym).to_string();
                            self.unsupported(&format!("constant pattern `{n}`"), span)
                        }
                    },
                };
                let (constant, of) = self.named_constant(name.sym).unzip();
                let step = self.comparison_step(BinaryOp::Eq, |_| constant, of, true);
                let key = self.match_path(key, step);
                let ok = self.read_once(key, |b| b.constant_equality(c, of, val_ref, span));
                self.require(ok, failure);
            }
            PatternKind::Variable { ty, name, .. } => {
                if let Some(t) = ty {
                    let ok = self.test_type(ast.ty(*t), val_ref.clone());
                    self.require(ok, failure);
                }
                if linkage == Linkage::Assign {
                    self.downcast_assigned(p, &val_ref);
                }
                self.link_default(*name, val_ref, linkage, linked, span);
            }
            PatternKind::Constant(e) => {
                // `const (e)`: a parenthesized constant expression (the
                // parser reads it as a one-field record; without the trailing comma
                // it is just `e`).
                let e = match &ast.expr(*e).kind {
                    ExprKind::Record {
                        positional, named, ..
                    } if positional.len() == 1 && named.is_empty() => {
                        let s = ast.expr(*e).span;
                        let text = &self.source()[s.start..s.end];
                        if text
                            .trim_end()
                            .trim_end_matches(')')
                            .trim_end()
                            .ends_with(',')
                        {
                            e
                        } else {
                            &positional[0]
                        }
                    }
                    _ => e,
                };
                // The expression of a constant pattern is a constant (`const
                // (<int>[42])` and `const C(42)` are canonical).
                let c = self.lower_in_const_context(ast, *e);
                let ok = match self.enum_constant_pattern_identity(*e, c.clone(), val_ref.clone()) {
                    Some(ok) => ok,
                    None => {
                        let of = self.ctx.get_type(self.unit_id, *e);
                        let step =
                            self.comparison_step(BinaryOp::Eq, |b| b.value_key(ast, *e), of, true);
                        let key = self.match_path(key, step);
                        self.read_once(key, |b| {
                            let val_ref = b.promoted_number(p, val_ref, &c);
                            b.constant_equality(c, of, val_ref, span)
                        })
                    }
                };
                self.require(ok, failure);
            }
            PatternKind::Relational { op, value: operand } => {
                let c = self.lower_expr(ast, *operand);
                // `!=` negates the `==` that another pattern may have evaluated.
                let negated = *op == BinaryOp::NotEq;
                let op = if negated { BinaryOp::Eq } else { *op };
                let of = self.matched_type(p);
                let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
                // The operator of an extension or an extension type: another
                // read for each list of type arguments of its owner.
                let member = match self.pattern_static_member(unit.relational_operators.get(&p)) {
                    Some(MemberRef::Function(f)) => Some(f.0 as usize),
                    _ => None,
                };
                let site = ExtensionSite::Pattern(p);
                let step = match member {
                    Some(fid) => self.value_key(ast, *operand).map(|constant| {
                        format!("{} {constant}", self.static_member_step(fid, of, site))
                    }),
                    None => self.comparison_step(op, |b| b.value_key(ast, *operand), of, false),
                };
                let key = self.match_path(key, step);
                let ok = self.read_once(key, |b| {
                    if let Some(fid) = member {
                        b.implicit_argument_cast(*operand, &c);
                        b.extension_access = Some(site);
                        let args = [(None, c)];
                        let ok = b.call_extension(val_ref, fid, &args, of, None, span);
                        b.extension_access = None;
                        if b.operand_type(&ok) != Type::I1 {
                            b.downcast_dynamic(&ok, b.ctx.core.bool_);
                        }
                        return b.to_bool(ok);
                    }
                    let val_ref = b.promoted_number(p, val_ref, &c);
                    // Two numbers as scalars are compared in place, without a box.
                    let scalars = [&val_ref, &c]
                        .into_iter()
                        .all(|v| Self::is_numeric_scalar(b.operand_type(v)));
                    if op == BinaryOp::Eq {
                        return b.constant_equality(val_ref, of, c, span);
                    }
                    if scalars {
                        return b.operate(op, val_ref, c, false, span);
                    }
                    // The operator of the matched value, which may be
                    // `dynamic` (`dynamic_invocation.rs`).
                    b.note_dynamic_invocation("relational pattern");
                    let v = b.coerce(val_ref, Type::Ref);
                    let c = b.coerce(c, Type::Ref);
                    let ok = b.operate_dynamic(op, v, c, span);
                    b.to_bool(ok)
                });
                if negated {
                    let equal = self.to_bool(ok);
                    let different = self.new_block();
                    self.terminate(Terminator::CondBranch {
                        cond: equal,
                        then_block: failure,
                        else_block: different,
                    });
                    self.set_block(different);
                } else {
                    self.require(ok, failure);
                }
            }
            PatternKind::Or(a, b) => {
                let try_b = self.new_block();
                let end = self.new_block();
                self.match_pattern(ast, *a, value.clone(), try_b, linkage, linked);
                self.terminate(Terminator::Branch(end));
                self.set_block(try_b);
                self.match_pattern(ast, *b, value, failure, linkage, linked);
                self.terminate(Terminator::Branch(end));
                self.set_block(end);
            }
            PatternKind::And(a, b) => {
                self.match_pattern(ast, *a, value.clone(), failure, linkage, linked);
                self.match_pattern(ast, *b, value, failure, linkage, linked);
            }
            PatternKind::Parenthesized(x) => {
                self.match_pattern(ast, *x, value, failure, linkage, linked)
            }
            PatternKind::NullCheck(x) => {
                if self.operand_type(&val_ref) == Type::Ref {
                    let nn = self.emit(
                        Instruction::ICmp(
                            ICmpOp::Ne,
                            val_ref.clone(),
                            Operand::Constant(Constant::Int(0)),
                        ),
                        Type::I1,
                    );
                    self.require(nn, failure);
                }
                self.match_pattern(ast, *x, value, failure, linkage, linked);
            }
            PatternKind::NullAssert(x) => {
                if self.operand_type(&val_ref) == Type::Ref {
                    let null = self.emit(
                        Instruction::ICmp(
                            ICmpOp::Eq,
                            val_ref.clone(),
                            Operand::Constant(Constant::Int(0)),
                        ),
                        Type::I1,
                    );
                    let b_error = self.new_block();
                    let b_ok = self.new_block();
                    self.terminate(Terminator::CondBranch {
                        cond: null,
                        then_block: b_error,
                        else_block: b_ok,
                    });
                    self.set_block(b_error);
                    let e = self.new_runtime_error("dartforge_null_check_error_new", Vec::new());
                    self.emit_throw_op(e);
                    self.set_block(b_ok);
                }
                let key = self.match_path(key, Some("!".to_string()));
                let value = Matched {
                    value: val_ref,
                    origin,
                    key,
                };
                self.match_pattern(ast, *x, value, failure, linkage, linked);
            }
            PatternKind::Cast { pattern, ty } => {
                let v = self.coerce(val_ref.clone(), Type::Ref);
                self.check_type_or_throw(ast.ty(*ty), v, super::rti::CastContext::How);
                let step = self.annotation_recipe(ast.ty(*ty));
                let key = self.match_path(key, step.map(|r| format!("as {}", r.text)));
                let value = Matched {
                    value: val_ref,
                    origin,
                    key,
                };
                self.match_pattern(ast, *pattern, value, failure, linkage, linked);
            }
            // Lists and maps are the classes of the SDK source: through the members
            // (`length`, `[]`, `containsKey`…) of the dynamic class.
            PatternKind::List { elements, .. } => {
                self.match_source_list(ast, elements, value, failure, linkage, linked);
            }
            PatternKind::Map { entries, .. } => {
                // The type of the values says whether a null one counts.
                let nullable = match self.pattern_type(p).map(|t| self.ctx.table.get(t)) {
                    Some(dartforge_types::table::Type::Interface { args, .. }) => {
                        args.get(1).is_none_or(|&v| self.may_be_null(v))
                    }
                    _ => true,
                };
                self.match_source_map(ast, entries, nullable, value, failure, linkage, linked);
            }
            PatternKind::Record { fields }
                if fields
                    .iter()
                    .any(|f| f.name.is_some() || self.implicit_name(ast, f).is_some()) =>
            {
                // A shape with a named field (`records.rs`): the class of the
                // value must be that of the pattern's shape.
                let mut npos = 0usize;
                let mut names = Vec::new();
                let mut field_list = Vec::new();
                for f in fields.iter() {
                    match f.name.map(|n| n.sym).or_else(|| self.implicit_name(ast, f)) {
                        Some(s) => {
                            let n = self.ctx.symbol_name(s).to_string();
                            names.push(n.clone());
                            field_list.push((Some(n), f.pattern, f.name.is_none()));
                        }
                        None => {
                            npos += 1;
                            field_list.push((None, f.pattern, false));
                        }
                    }
                }
                let mut sorted = names.clone();
                sorted.sort();
                let Some(id) = self.ctx.shape_id(npos, &sorted) else {
                    self.unsupported("record pattern with an unknown shape", span);
                    return;
                };
                let v = self.coerce(val_ref, Type::Ref);
                let cls = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_value_class".to_string(),
                        args: vec![(v.clone(), Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
                let ok = self.emit(
                    Instruction::ICmp(
                        ICmpOp::Eq,
                        cls,
                        Operand::Constant(Constant::Int(i64::from(id))),
                    ),
                    Type::I1,
                );
                self.require(ok, failure);
                let mut k_pos = 0usize;
                for (name_str, sp, implicit) in field_list {
                    let idx = match name_str {
                        None => {
                            k_pos += 1;
                            k_pos - 1
                        }
                        Some(n) => npos + sorted.iter().position(|x| *x == n).expect("nome"),
                    };
                    if !Self::pattern_reads(ast, sp) {
                        continue;
                    }
                    let x = self.shape_field(v.clone(), idx);
                    let name = sorted.get(idx.wrapping_sub(npos));
                    let step = name.map_or_else(|| format!(".${}", idx + 1), |n| format!(".{n}"));
                    let key = self.match_path(key, Some(step));
                    let x = Matched {
                        value: x,
                        origin,
                        key,
                    };
                    // `:x` declares `x` even in a matching pattern.
                    let saved = self.refutable_pattern;
                    if implicit {
                        self.refutable_pattern = false;
                    }
                    self.match_pattern(ast, sp, x, failure, linkage, linked);
                    self.refutable_pattern = saved;
                }
            }
            PatternKind::Record { fields } => {
                let v = self.coerce(val_ref, Type::Ref);
                let cls = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_value_class".to_string(),
                        args: vec![(v.clone(), Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
                // Positional-only record: the `_Record` class (fixed cid,
                // `REFS`); a record with names is of another class (that of its shape).
                let record_cid = i64::from(dartforge_runtime::layout::cid::RECORD);
                let is_rec = self.emit(
                    Instruction::ICmp(
                        ICmpOp::Eq,
                        cls,
                        Operand::Constant(Constant::Int(record_cid)),
                    ),
                    Type::I1,
                );
                self.require(is_rec, failure);
                let n = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_native_DartForge_record_numFields".to_string(),
                        args: vec![(v.clone(), Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
                let ok = self.emit(
                    Instruction::ICmp(
                        ICmpOp::Eq,
                        n,
                        Operand::Constant(Constant::Int(fields.len() as i64)),
                    ),
                    Type::I1,
                );
                self.require(ok, failure);
                for (i, f) in fields.iter().enumerate() {
                    if !Self::pattern_reads(ast, f.pattern) {
                        continue;
                    }
                    let x = self.emit(
                        Instruction::CallRuntime {
                            name: "dartforge_native_DartForge_record_fieldAt".to_string(),
                            args: vec![
                                (v.clone(), Type::Ref),
                                (Operand::Constant(Constant::Int(i as i64)), Type::I64),
                            ],
                            ret_ty: Type::Ref,
                        },
                        Type::Ref,
                    );
                    let key = self.match_path(key, Some(format!(".${}", i + 1)));
                    let x = Matched {
                        value: x,
                        origin,
                        key,
                    };
                    self.match_pattern(ast, f.pattern, x, failure, linkage, linked);
                }
            }
            PatternKind::Object { ty, fields } => {
                let t = ast.ty(*ty);
                let v = self.coerce(val_ref, Type::Ref);
                let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
                let receiver = unit.pattern_types.get(&p).copied();
                let ok = if let Some(ty) = receiver.filter(|t| {
                    matches!(
                        self.ctx.table.get(*t),
                        dartforge_types::table::Type::ExtensionType { .. }
                    )
                }) {
                    let rti = self.type_rti(ty);
                    self.test_rti(v.clone(), rti)
                } else {
                    self.test_type(t, v.clone())
                };
                self.require(ok, failure);
                let class = self.type_class(t);
                for f in fields.iter() {
                    let name_str = match f.name {
                        Some(n) => Some(n.sym),
                        None => self.implicit_name(ast, f),
                    };
                    let Some(name_str) = name_str else {
                        self.unsupported("object pattern field without a name", f.span);
                        continue;
                    };
                    let resolved = unit.field_elements.get(&f.pattern);
                    let member = self.pattern_static_member(resolved);
                    let extension = matches!(resolved, Some(Resolved::ExtensionMember { .. }));
                    let site = ExtensionSite::Pattern(f.pattern);
                    // The path of an instance member is its name; that of a static
                    // one (of an extension or an extension type) is the member with
                    // its type arguments.
                    let step = match member {
                        Some(MemberRef::Function(m)) => {
                            self.static_member_step(m.0 as usize, receiver, site)
                        }
                        _ => format!(".{}", self.ctx.symbol_name(name_str)),
                    };
                    let key = self.match_path(key, Some(step));
                    let x = self.read_once(key, |b| match member {
                        Some(MemberRef::Function(m)) if extension => {
                            b.extension_access = Some(site);
                            let r = b.read_extension(v.clone(), m.0 as usize, receiver, f.span);
                            b.extension_access = None;
                            b.coerce(r, Type::Ref)
                        }
                        Some(member) => b.read_member_te(v.clone(), member, receiver, f.span),
                        None => b.read_pattern_member(v.clone(), class, name_str, origin, f.span),
                    });
                    let x = Matched {
                        value: x,
                        origin,
                        key,
                    };
                    // `:x` declares `x` even in a matching pattern.
                    let saved = self.refutable_pattern;
                    if f.name.is_none() {
                        self.refutable_pattern = false;
                    }
                    self.match_pattern(ast, f.pattern, x, failure, linkage, linked);
                    self.refutable_pattern = saved;
                }
            }
        }
    }

    /// The type of the value that pattern `p` matches (`UnitBodyTypes::matched_types`).
    fn matched_type(&self, p: PatternId) -> Option<dartforge_types::TypeId> {
        let types = self.ctx.bodies.units.get(self.unit_id.0 as usize)?;
        types.matched_types.get(&p).copied()
    }

    /// The type that inference gave to pattern `p` (`UnitBodyTypes::pattern_types`).
    fn pattern_type(&self, p: PatternId) -> Option<dartforge_types::TypeId> {
        let types = self.ctx.bodies.units.get(self.unit_id.0 as usize)?;
        types.pattern_types.get(&p).copied()
    }

    /// A value of type `t` may be null (a type variable may stand for a nullable
    /// type).
    fn may_be_null(&self, t: dartforge_types::TypeId) -> bool {
        use dartforge_types::table::Type as T;
        match self.ctx.table.get(t) {
            T::Interface { nullable, .. }
            | T::ExtensionType { nullable, .. }
            | T::Function { nullable, .. }
            | T::Record { nullable, .. } => *nullable,
            T::Never => false,
            _ => true,
        }
    }

    /// The name of a `:x` field (that of the variable pattern inside it).
    fn implicit_name(&self, ast: &ast::Ast, f: &ast::PatternField) -> Option<SymbolId> {
        let mut p = f.pattern;
        loop {
            match &ast.pattern(p).kind {
                PatternKind::Variable { name, .. } => {
                    // `:x` has an empty field name in the text: the `name` of the
                    // field is `None` only in that case when the pattern is a variable
                    // and the text starts with `:`.
                    let source = self.source();
                    let ini = f.span.start;
                    return source[ini..]
                        .trim_start()
                        .starts_with(':')
                        .then_some(name.sym);
                }
                PatternKind::NullCheck(x)
                | PatternKind::NullAssert(x)
                | PatternKind::Cast { pattern: x, .. } => {
                    p = *x;
                }
                _ => return None,
            }
        }
    }

    // ------------------------------------------------------------------
    // Constructs with patterns

    /// `switch` as a statement: cases in order, `when`, an empty body that falls into the
    /// next one (several `case`s labeling the same body), `default`, `break`
    /// and `continue label` to the label of a `case`.
    pub fn lower_switch_statement(
        &mut self,
        ast: &ast::Ast,
        value: ExprId,
        cases: &[ast::SwitchCase],
    ) {
        let v = self.lower_expr(ast, value);
        let exit = self.new_block();
        let external_labels = std::mem::take(&mut self.pending_labels);
        for &l in &external_labels {
            self.labeled_break_targets.insert(l, exit);
        }
        // The body block of each case (that of the empty cases is the one of the next
        // non-empty case: they share the body).
        let mut bodies: Vec<BlockId> = cases.iter().map(|_| self.new_block()).collect();
        for i in (0..cases.len()).rev() {
            if cases[i].body.is_empty() && i + 1 < cases.len() {
                bodies[i] = bodies[i + 1];
            }
        }
        // A body labeled by several cases has variables of its own, apart from
        // those of each case's pattern (a closure in a guard keeps the case's).
        let shared: Vec<bool> = bodies
            .iter()
            .map(|b| bodies.iter().filter(|x| *x == b).count() > 1)
            .collect();
        // `continue label` to the label of a case goes to its body.
        let mut case_labels = Vec::new();
        for (i, c) in cases.iter().enumerate() {
            for l in c.labels.iter() {
                self.labeled_continue_targets.insert(l.sym, bodies[i]);
                case_labels.push(l.sym);
            }
        }
        self.break_targets.push(exit);
        // Tests, in order; the variables of each case live in its scope.
        let mut case_scopes = Vec::with_capacity(cases.len());
        let mut successes = Vec::with_capacity(cases.len());
        if let Some(plan) = self.enum_switch_plan(ast, value, cases) {
            // The `switch` over an enum with constant cases: the index of the
            // value selects the body (`Terminator::Switch`), instead of one
            // identity test per case, each one reading the constant.
            let v = self.coerce(v, Type::Ref);
            let default_target = plan.default_case.map_or(exit, |i| bodies[i]);
            if plan.nullable {
                // `null` matches no constant: the `default`, or the exit.
                let is_null = self.emit(
                    Instruction::ICmp(ICmpOp::Eq, v.clone(), Operand::Constant(Constant::Int(0))),
                    Type::I1,
                );
                let b_value = self.new_block();
                self.terminate(Terminator::CondBranch {
                    cond: is_null,
                    then_block: default_target,
                    else_block: b_value,
                });
                self.set_block(b_value);
            }
            let index = self.emit(
                Instruction::GetField {
                    object: v,
                    index: 0,
                },
                Type::I64,
            );
            let switch_cases = plan.cases.iter().map(|&(k, i)| (k, bodies[i])).collect();
            self.terminate(Terminator::Switch {
                val: index,
                default: default_target,
                cases: switch_cases,
            });
            for _ in cases {
                self.open_scope();
                successes.push(None);
                case_scopes.push(self.take_scope());
            }
        } else {
            let (v, outer) = self.open_match(v, value);
            for c in cases.iter() {
                let next_item = self.new_block();
                self.open_scope();
                let mut linked = HashSet::new();
                if let Some(p) = c.pattern {
                    let saved = std::mem::replace(&mut self.refutable_pattern, true);
                    self.match_pattern(ast, p, v.clone(), next_item, Linkage::Declare, &mut linked);
                    self.refutable_pattern = saved;
                }
                if let Some(g) = c.guard {
                    let ok = self.lower_expr(ast, g);
                    self.require(ok, next_item);
                }
                let body_i = bodies[case_scopes.len()];
                let k = case_scopes.len();
                let passing = if (c.body.is_empty() && k + 1 < cases.len()) || shared[k] {
                    Some(self.new_block())
                } else {
                    None
                };
                self.terminate(Terminator::Branch(passing.unwrap_or(body_i)));
                successes.push(passing);
                case_scopes.push(self.take_scope());
                self.set_block(next_item);
            }
            self.close_match(outer);
            // No case matched: leaves.
            self.terminate(Terminator::Branch(exit));
        }
        // `case A(:final x): case B(:final x): body` has a single `x`
        // observable in the body. Each test above created its own local; before
        // jumping to the body, the previous case copies its values into the
        // locals of the last case that labels it. Without that, the body reads an
        // uninitialized `alloca` when the first pattern matches.
        for i in 0..cases.len() {
            let Some(passing) = successes[i] else {
                continue;
            };
            if !cases[i].body.is_empty() {
                // The last case of a shared body: the body's captured
                // variables get new cells with the case's values.
                self.set_block(passing);
                let mut names: Vec<_> = case_scopes[i].keys().copied().collect();
                names.sort_by_key(|&sym| self.ctx.symbol_name(sym).to_string());
                for name_str in names {
                    let local = case_scopes[i][&name_str].clone();
                    if let Mode::Cell(ptr) = &local.mode {
                        let value = self.read_local(&local);
                        let cell = self.emit(Instruction::AllocCell { value }, Type::Ref);
                        self.emit(
                            Instruction::Store {
                                ptr: ptr.clone(),
                                val: cell,
                            },
                            Type::Void,
                        );
                    }
                }
                self.terminate(Terminator::Branch(bodies[i]));
                continue;
            }
            let Some(j) =
                (i + 1..cases.len()).find(|&j| bodies[j] == bodies[i] && !cases[j].body.is_empty())
            else {
                self.set_block(passing);
                self.terminate(Terminator::Branch(bodies[i]));
                continue;
            };
            self.set_block(passing);
            let mut names: Vec<_> = case_scopes[i].keys().copied().collect();
            names.sort_by_key(|&sym| self.ctx.symbol_name(sym).to_string());
            for name_str in names {
                let Some(dest) = case_scopes[j].get(&name_str) else {
                    continue;
                };
                let val_ref = self.read_local(&case_scopes[i][&name_str]);
                let val_ref = self.coerce(val_ref, dest.ty);
                match &dest.mode {
                    Mode::Memory(ptr) => {
                        self.emit(
                            Instruction::Store {
                                ptr: ptr.clone(),
                                val: val_ref,
                            },
                            Type::Void,
                        );
                    }
                    Mode::Cell(ptr) => {
                        // The last case did not run its declarator on this
                        // path: create the cell that the captured body uses.
                        let cell = self.emit(Instruction::AllocCell { value: val_ref }, Type::Ref);
                        self.emit(
                            Instruction::Store {
                                ptr: ptr.clone(),
                                val: cell,
                            },
                            Type::Void,
                        );
                    }
                    Mode::Value(_) | Mode::Environment { .. } => {
                        unreachable!("variable declared by case")
                    }
                }
            }
            self.terminate(Terminator::Branch(bodies[i]));
        }
        // The bodies. The scope of a shared body is that of the last case
        // that labels it; the previous cases wrote into these same locals.
        let mut done_set = HashSet::new();
        for (i, c) in cases.iter().enumerate() {
            if c.body.is_empty() || !done_set.insert(bodies[i]) {
                continue;
            }
            self.set_block(bodies[i]);
            self.restore_scope(case_scopes[i].clone());
            // The statements have their own scope inside that of the pattern
            // variables (`case var x: var x = 1;` is not a collision).
            self.open_scope();
            for &s in c.body.iter() {
                self.lower_stmt(ast, s);
            }
            self.close_scope();
            self.close_scope();
            // Dart 3: a non-empty case does not fall into the next one.
            self.terminate(Terminator::Branch(exit));
        }
        // An empty case without a following case (the last one): its body is empty.
        for (i, c) in cases.iter().enumerate() {
            if c.body.is_empty() && !done_set.contains(&bodies[i]) {
                done_set.insert(bodies[i]);
                self.set_block(bodies[i]);
                self.terminate(Terminator::Branch(exit));
            }
        }
        self.break_targets.pop();
        for l in case_labels {
            self.labeled_continue_targets.remove(&l);
        }
        for l in external_labels {
            self.labeled_break_targets.remove(&l);
        }
        self.set_block(exit);
    }

    /// The shape of a `switch` statement that the index of an enum value can
    /// drive ([`EnumSwitchPlan`]): the value is statically a certified enum
    /// (`enums::enum_identity_operator`: its `==` is identity) and every case
    /// is a direct constant of that same enum, without a guard — except a
    /// `default`, which must be the last clause so that its position in the
    /// sequential matching does not matter. A repeated constant keeps its
    /// first case, as the sequential tests would. Under ARC, and with
    /// `DARTFORGE_NO_ENUM_PATTERN_IDENTITY=1`, the general path.
    fn enum_switch_plan(
        &mut self,
        ast: &ast::Ast,
        value: ExprId,
        cases: &[ast::SwitchCase],
    ) -> Option<EnumSwitchPlan> {
        if cases.is_empty() || self.ctx.arc_memory || !self.ctx.enum_pattern_identity_enabled {
            return None;
        }
        let dartforge_types::table::Type::Interface {
            class, nullable, ..
        } = self.ctx.table.get(self.ctx.get_type(self.unit_id, value)?)
        else {
            return None;
        };
        let (class, nullable) = (*class, *nullable);
        if !super::enums::enum_identity_operator(self.ctx, class) {
            return None;
        }
        let mut plan = EnumSwitchPlan {
            cases: Vec::with_capacity(cases.len()),
            default_case: None,
            nullable,
        };
        for (i, c) in cases.iter().enumerate() {
            if c.guard.is_some() {
                return None;
            }
            let Some(p) = c.pattern else {
                if i + 1 != cases.len() {
                    return None;
                }
                plan.default_case = Some(i);
                continue;
            };
            let PatternKind::Constant(e) = &ast.pattern(p).kind else {
                return None;
            };
            // The parenthesized constant (`const (e)`) is read as a record by
            // the parser: the general path knows that spelling.
            if matches!(ast.expr(*e).kind, ExprKind::Record { .. }) {
                return None;
            }
            let (constant_class, index) =
                super::enums::certified_enum_constant(self.ctx, self.unit_id, *e)?;
            if constant_class != class {
                return None;
            }
            let index = i64::try_from(index).ok()?;
            if !plan.cases.iter().any(|(k, _)| *k == index) {
                plan.cases.push((index, i));
            }
        }
        Some(plan)
    }

    /// `switch` as an expression: the first case that matches gives the value; none
    /// matching is a run-time error (exhaustiveness belongs to the
    /// front end; here the unreachable path throws `StateError`).
    pub fn lower_switch_expression(
        &mut self,
        ast: &ast::Ast,
        expr_id: ExprId,
        value: ExprId,
        cases: &[ast::SwitchExprCase],
    ) -> Operand {
        let v = self.lower_expr(ast, value);
        let ty = self.expression_repr(expr_id).unwrap_or(Type::Ref);
        let join = self.new_block();
        let mut entries = Vec::new();
        let (v, outer) = self.open_match(v, value);
        for c in cases.iter() {
            let next_item = self.new_block();
            self.open_scope();
            let mut linked = HashSet::new();
            let saved = std::mem::replace(&mut self.refutable_pattern, true);
            self.match_pattern(
                ast,
                c.pattern,
                v.clone(),
                next_item,
                Linkage::Declare,
                &mut linked,
            );
            self.refutable_pattern = saved;
            if let Some(g) = c.guard {
                let ok = self.lower_expr(ast, g);
                self.require(ok, next_item);
            }
            let r = self.lower_expr(ast, c.body);
            if !self.is_terminated() {
                let r = if matches!(self.operand_type(&r), Type::Void) {
                    Operand::Constant(Constant::Null)
                } else {
                    self.coerce(r, ty)
                };
                if !self.is_terminated() {
                    entries.push((self.current_block, r));
                    self.terminate(Terminator::Branch(join));
                }
            }
            self.close_scope();
            self.set_block(next_item);
        }
        self.close_match(outer);
        let msg = self.emit(
            Instruction::Const(Constant::String(
                "switch sem caso correspondente".to_string(),
            )),
            Type::Ref,
        );
        let e = self.new_runtime_error("dartforge_state_error_new", vec![(msg, Type::Ref)]);
        self.emit_throw_op(e);
        self.terminate(Terminator::Unreachable);
        self.set_block(join);
        if entries.is_empty() {
            return Self::zero_value(ty);
        }
        self.emit(
            Instruction::Phi {
                incoming: entries,
                ty,
            },
            ty,
        )
    }

    /// `if (e case p when g) S else T`.
    pub fn lower_if_case(
        &mut self,
        ast: &ast::Ast,
        condition: ExprId,
        pattern: PatternId,
        guard: Option<ExprId>,
        then: StmtId,
        else_: Option<StmtId>,
    ) {
        let v = self.lower_expr(ast, condition);
        let b_else = self.new_block();
        let end = self.new_block();
        self.open_scope();
        let mut linked = HashSet::new();
        let (v, outer) = self.open_match(v, condition);
        let saved = std::mem::replace(&mut self.refutable_pattern, true);
        self.match_pattern(ast, pattern, v, b_else, Linkage::Declare, &mut linked);
        self.refutable_pattern = saved;
        if let Some(g) = guard {
            let ok = self.lower_expr(ast, g);
            self.require(ok, b_else);
        }
        self.close_match(outer);
        self.lower_body(ast, then);
        self.close_scope();
        self.terminate(Terminator::Branch(end));
        self.set_block(b_else);
        if let Some(e) = else_ {
            self.lower_body(ast, e);
        }
        self.terminate(Terminator::Branch(end));
        self.set_block(end);
    }

    /// The value that the variable `p` of an assignment pattern receives, when
    /// what it matches is `dynamic`: the implicit downcast to the declared type
    /// of the variable. (A declared variable with a written type tests it.)
    fn downcast_assigned(&mut self, p: PatternId, value: &Operand) {
        let Some(types) = self.ctx.bodies.units.get(self.unit_id.0 as usize) else {
            return;
        };
        if types.matched_types.get(&p) == Some(&self.ctx.core.dynamic_)
            && let Some(&t) = types.pattern_types.get(&p)
        {
            self.downcast_dynamic(value, t);
        }
    }

    /// An irrefutable pattern (declaration, assignment, `for-in`): failure is
    /// a run-time error (only `as` and `!` may fail, and those
    /// throw by themselves; a refutable pattern here is rejected by the front end).
    pub fn match_irrefutable(
        &mut self,
        ast: &ast::Ast,
        p: PatternId,
        val_ref: Operand,
        linkage: Linkage,
        origin: ExprId,
    ) {
        // A `dynamic` initializer: converted to the type the pattern asks for
        // before anything matches (`UnitBodyTypes::pattern_coercions`).
        let coercion = self
            .ctx
            .bodies
            .units
            .get(self.unit_id.0 as usize)
            .and_then(|u| u.pattern_coercions.get(&p).copied());
        if let Some(t) = coercion {
            self.downcast_dynamic(&val_ref, t);
        }
        let failure = self.new_block();
        let mut linked = HashSet::new();
        let (value, outer) = self.open_match(val_ref, origin);
        let saved = std::mem::replace(&mut self.refutable_pattern, false);
        self.match_pattern(ast, p, value, failure, linkage, &mut linked);
        self.refutable_pattern = saved;
        let writes = self
            .match_cache
            .as_mut()
            .map(|m| std::mem::take(&mut m.writes));
        for (name, value) in writes.unwrap_or_default() {
            self.write_variable(name, value, name.span);
        }
        self.close_match(outer);
        let follows = self.current_block;
        self.set_block(failure);
        let msg = self.emit(
            Instruction::Const(Constant::String("Pattern matching error".to_string())),
            Type::Ref,
        );
        let e = self.new_runtime_error("dartforge_state_error_new", vec![(msg, Type::Ref)]);
        self.emit_throw_op(e);
        self.terminate(Terminator::Unreachable);
        self.set_block(follows);
    }
}
