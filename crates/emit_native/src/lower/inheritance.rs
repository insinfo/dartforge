//! `super` (P4): `super.m(…)`, `super.x`, `super.x = v` and `super op e`.
//!
//! The specification (§17.21.3 "Super Invocation") looks the member up starting from
//! the superclass of the **lexically** enclosing class, without dispatch on the
//! dynamic class: the call is direct. When the lookup reaches the SDK
//! (`Object`), the members of `Object` are the runtime's: `toString()` is
//! `Instance of 'C'` and `==` is identity.

use super::fn_builder::FnBuilder;
use super::members::{Evaluated, has_body};
use super::typed_entry::{covariant_parameter, narrowed_parameters};
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{FunctionKind, VariableId};
use dartforge_frontend::ast::{self, ExprId};
use dartforge_intern::SymbolId;

/// How `super.name` is used (`super_beyond_program`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SuperAccess {
    Call,
    Read,
    Write,
}

/// What `super.name` found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuperMember {
    Function(usize),
    /// Copy `.1` (≥ 2, counted from the base of the chain) of the mixin member
    /// `.0` (`members::applications_of`): the member of that application.
    Application(usize, usize),
    Field(VariableId),
    /// Field `.0` of a mixin that some chain applies more than once, in its
    /// `.1`-th application (counted from the base): each one has its slot.
    FieldOfApplication(VariableId, usize),
    /// The lookup reached the SDK.
    Sdk,
    /// `super.toString()` or `super.index` that reaches the SDK from an enum
    /// (its own body, or a mixin applied to it): the members of the VM's
    /// `_Enum` — `Enum.value` (`EnumAll.v1`) and the index.
    Enum(dartforge_elements::model::ClassId),
    /// `super` inside a `mixin`: the target depends on the application.
    OfMixin,
}

/// What `super.name` found for one class that applies the mixin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuperTarget {
    pub member: SuperMember,
    /// The parameters that may take less than those of the member that the `on` types
    /// have, which are checked before the call ([`narrowed_parameters`]).
    pub narrowed: Vec<usize>,
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Looks `name` (or the setter `name=`) up starting from the superclass of the
    /// enclosing class.
    pub fn super_member(&self, name: SymbolId, setter: bool) -> SuperMember {
        let Some(cid) = self.enclosing_class else {
            return SuperMember::Sdk;
        };
        let text = self.ctx.symbol_name(name).to_string();
        let key = if setter {
            self.ctx.interner.lookup(&format!("{text}_="))
        } else {
            Some(name)
        };
        // The superclass of `C` in the linearization is what comes after it (the
        // applied mixins and then the superclass); in a `mixin` the `super`
        // depends on the class that applies it (`SuperMember::OfMixin`), as
        // in a `mixin class` some class applies.
        if super::members::fields_positioned_by_application(self.ctx, cid) {
            return SuperMember::OfMixin;
        }
        let lin = super::members::full_linearization(self.ctx, cid);
        self.search_after(cid, &lin, 0, name, key)
    }

    /// Looks `name` up (`key`: the name or the setter's) in `lin`, the
    /// [`super::members::full_linearization`] of `class`, after position
    /// `pos`. A mixin member with a copy per application answers with the
    /// copy of the application found ([`SuperMember::Application`]).
    fn search_after(
        &self,
        class: dartforge_elements::model::ClassId,
        lin: &[dartforge_elements::model::ClassId],
        pos: usize,
        name: SymbolId,
        key: Option<SymbolId>,
    ) -> SuperMember {
        let field = |p: usize, v: VariableId| {
            if super::members::repeated_mixins(self.ctx).contains_key(&lin[p]) {
                SuperMember::FieldOfApplication(v, super::members::application_at(lin, p))
            } else {
                SuperMember::Field(v)
            }
        };
        let setter = key != Some(name);
        for (p, &c) in lin.iter().enumerate().skip(pos + 1) {
            if let Some(f) = key.and_then(|k| self.ctx.declared_for(c, k, self.library())) {
                let f = f.0 as usize;
                if let Some(v) = self.ctx.program.functions[f].variable {
                    if self.ctx.program.functions[f].abstract_ {
                        continue;
                    }
                    return field(p, v);
                }
                if has_body(self.ctx, f) {
                    let application = super::members::application_found(self.ctx, f, lin, p);
                    return if application > 1 {
                        SuperMember::Application(f, application)
                    } else {
                        SuperMember::Function(f)
                    };
                }
            }
            // A field without a setter (`final`) does not stop the lookup of
            // one: `super.x = v` reaches the setter above it.
            if let Some(v) = self.ctx.field_for(c, name, self.library())
                && !(setter && self.ctx.program.variables[v.0 as usize].setter.is_none())
            {
                return field(p, v);
            }
        }
        if key == Some(name)
            && matches!(self.ctx.symbol_name(name), "toString" | "index")
            && super::enums::is_enum(self.ctx, class)
        {
            return SuperMember::Enum(class);
        }
        SuperMember::Sdk
    }

    /// `super.name` inside a `mixin` M: the target is what comes after M in the
    /// linearization of the **dynamic** class of `this` (specification §12.3:
    /// each application of M has its own superclass). The mixin code is
    /// compiled once, so the target is chosen by the class (the same
    /// mechanism as mixin fields): one target per concrete class that
    /// applies M.
    pub(super) fn mixin_super_targets(
        &self,
        name: SymbolId,
        setter: bool,
    ) -> Vec<(i64, SuperTarget)> {
        let Some(mixin) = self.enclosing_class else {
            return Vec::new();
        };
        let text = self.ctx.symbol_name(name).to_string();
        let key = if setter {
            self.ctx.interner.lookup(&format!("{text}_="))
        } else {
            Some(name)
        };
        let mut exit = Vec::new();
        for (k, class) in self.ctx.program.classes.iter().enumerate() {
            let kid = dartforge_elements::model::ClassId(k as u32);
            // The classes of the source SDK also apply mixins with `super`
            // (`_ConstMap` with `_ImmutableLinkedHashMapMixin`).
            if !self.ctx.compiled_library(class.library)
                || class.modifiers.is_abstract()
                || super::members::is_mixin(self.ctx, kid)
            {
                continue;
            }
            let Some(id) = self.ctx.class_id_of(kid) else {
                continue;
            };
            // The application this body is (a copy per application, counted
            // from the base): its `super` is what follows it in the chain.
            let lin = super::members::full_linearization(self.ctx, kid);
            let Some(pos) =
                super::members::position_of_application(&lin, mixin, self.mixin_application)
            else {
                continue;
            };
            let member = self.search_after(kid, &lin, pos, name, key);
            let called = match member {
                SuperMember::Function(f) | SuperMember::Application(f, _) => Some(f),
                SuperMember::Field(v) | SuperMember::FieldOfApplication(v, _) if setter => {
                    self.implicit_setter(v)
                }
                _ => None,
            };
            let narrowed = called.map_or_else(Vec::new, |f| {
                narrowed_parameters(self.ctx, mixin, &lin[pos + 1..], f)
            });
            exit.push((i64::from(id), SuperTarget { member, narrowed }));
        }
        exit
    }

    fn this_for_super(&mut self, span: Span) -> Option<Operand> {
        let t = self.this_param.clone();
        if t.is_none() {
            self.unsupported("`super` outside an instance member", span);
        }
        t
    }

    /// Performs `use_site` with the target of `super.name` and its narrowed parameters:
    /// directly, or — inside a mixin — by the dynamic class of `this` (`switch`), with the
    /// `Ref` result at a join.
    fn with_super_target(
        &mut self,
        this: Operand,
        name: SymbolId,
        setter: bool,
        span: Span,
        use_site: &mut dyn FnMut(&mut Self, SuperMember, &[usize], Operand) -> Operand,
    ) -> Operand {
        // The copy of an application is the member itself for the use site,
        // with the direct call and the tear-off reaching that copy
        // (`application_of`, `target_symbol`).
        let mut use_site = |s: &mut Self, target: &SuperTarget, this: Operand| match target.member {
            SuperMember::Application(f, application) => {
                let saved = s.application_of.replace((f, application));
                let r = use_site(s, SuperMember::Function(f), &target.narrowed, this);
                s.application_of = saved;
                r
            }
            SuperMember::FieldOfApplication(v, application) => {
                let mixin = s.ctx.program.variables[v.0 as usize].class;
                let saved = s.field_application;
                s.field_application = mixin.map(|m| (m, application));
                let r = use_site(s, SuperMember::Field(v), &target.narrowed, this);
                s.field_application = saved;
                r
            }
            member => use_site(s, member, &target.narrowed, this),
        };
        let member = self.super_member(name, setter);
        if member != SuperMember::OfMixin {
            // The member that the inference resolved: the static types are enough.
            let narrowed = Vec::new();
            return use_site(self, &SuperTarget { member, narrowed }, this);
        }
        let targets = self.mixin_super_targets(name, setter);
        if targets.is_empty() {
            return self.unsupported("`super` inside a mixin without a class applying it", span);
        }
        let this = self.coerce(this, Type::Ref);
        let cls = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(this.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let mut distinct: Vec<&SuperTarget> = Vec::new();
        for (_, a) in &targets {
            if !distinct.contains(&a) {
                distinct.push(a);
            }
        }
        let blocks: Vec<(&SuperTarget, BlockId)> =
            distinct.iter().map(|&a| (a, self.new_block())).collect();
        let block_of = |a: &SuperTarget| {
            blocks
                .iter()
                .find(|(x, _)| *x == a)
                .map(|(_, b)| *b)
                .expect("block")
        };
        let join = self.new_block();
        self.terminate(Terminator::Switch {
            val: cls,
            default: blocks[0].1,
            cases: targets.iter().map(|(id, a)| (*id, block_of(a))).collect(),
        });
        let mut entries = Vec::new();
        for (a, b) in blocks.clone() {
            self.set_block(b);
            let r = use_site(self, a, this.clone());
            let r = if matches!(self.operand_type(&r), Type::Void | Type::Ptr) {
                Operand::Constant(Constant::Null)
            } else {
                self.coerce(r, Type::Ref)
            };
            if !self.is_terminated() {
                entries.push((self.current_block, r));
                self.terminate(Terminator::Branch(join));
            }
        }
        self.set_block(join);
        if entries.is_empty() {
            return Operand::Constant(Constant::Null);
        }
        self.emit(
            Instruction::Phi {
                incoming: entries,
                ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// `super.name(args)`. `site` is the call, whose type arguments the method gets: an
    /// operator has none.
    pub fn call_super_method(
        &mut self,
        name: SymbolId,
        evaluated: &[Evaluated],
        site: Option<(ExprId, &ast::Arguments)>,
        span: Span,
    ) -> Operand {
        let Some(this) = self.this_for_super(span) else {
            return Operand::Constant(Constant::Null);
        };
        self.with_super_target(this, name, false, span, &mut |s, target, narrowed, this| {
            match target {
                SuperMember::Function(f) => {
                    if s.ctx.program.functions[f].kind == FunctionKind::Getter {
                        let v = s.call_direct(f, Some(this), Vec::new());
                        return s.call_function_value(v, evaluated);
                    }
                    if let Some((call, arguments)) = site {
                        s.arm_tuple(f, call, arguments);
                    }
                    s.check_target_parameters(f, &this, evaluated, &|i| narrowed.contains(&i));
                    let args = s.match_args(f, evaluated);
                    s.call_direct(f, Some(this), args)
                }
                SuperMember::Field(v) => {
                    let x = s.read_field_with_late_direct(this, v, span);
                    s.call_function_value(x, evaluated)
                }
                SuperMember::OfMixin
                | SuperMember::Application(..)
                | SuperMember::FieldOfApplication(..) => {
                    s.unsupported("`super` inside a mixin", span)
                }
                SuperMember::Enum(c) if s.ctx.symbol_name(name) == "toString" => {
                    s.enum_value_text(c, this)
                }
                SuperMember::Sdk | SuperMember::Enum(_) => match s.ctx.symbol_name(name) {
                    "toString" => s.emit(
                        Instruction::CallRuntime {
                            name: "dartforge_to_string_handle".to_string(),
                            args: vec![(this, Type::Ref)],
                            ret_ty: Type::Ref,
                        },
                        Type::Ref,
                    ),
                    "noSuchMethod" => s.throw_nsm("noSuchMethod"),
                    _ => {
                        let access = SuperAccess::Call;
                        s.super_beyond_program(this, name, access, evaluated, site, span)
                    }
                },
            }
        })
    }

    /// `super.name` lido.
    pub fn read_super(&mut self, name: SymbolId, span: Span) -> Operand {
        let Some(this) = self.this_for_super(span) else {
            return Operand::Constant(Constant::Null);
        };
        self.with_super_target(
            this,
            name,
            false,
            span,
            &mut |s, target, _, this| match target {
                SuperMember::Function(f) => {
                    if s.ctx.program.functions[f].kind == FunctionKind::Getter {
                        s.call_direct(f, Some(this), Vec::new())
                    } else {
                        // Tear-off of `super.m`: binds to the superclass method.
                        s.super_method_tearoff(this, f, span)
                    }
                }
                SuperMember::Field(v) => s.read_field_with_late_direct(this, v, span),
                SuperMember::OfMixin
                | SuperMember::Application(..)
                | SuperMember::FieldOfApplication(..) => {
                    s.unsupported("`super` inside a mixin", span)
                }
                SuperMember::Enum(c) if s.ctx.symbol_name(name) == "index" => {
                    let this = s.coerce(this, Type::Ref);
                    s.enum_member(c, "index", this).expect("enum")
                }
                SuperMember::Sdk | SuperMember::Enum(_) => {
                    s.super_beyond_program(this, name, SuperAccess::Read, &[], None, span)
                }
            },
        )
    }

    /// `super.name = v`.
    pub fn store_super(&mut self, name: SymbolId, value: Operand, span: Span) -> Operand {
        let Some(this) = self.this_for_super(span) else {
            return Operand::Constant(Constant::Null);
        };
        let v2 = value.clone();
        self.with_super_target(
            this,
            name,
            true,
            span,
            &mut |s, target, narrowed, this| match target {
                SuperMember::Function(f) => {
                    let written = [(None, v2.clone())];
                    s.check_target_parameters(f, &this, &written, &|i| narrowed.contains(&i));
                    let args = s.match_args(f, &written);
                    s.call_direct(f, Some(this), args);
                    v2.clone()
                }
                SuperMember::Field(v) => {
                    if let Some(setter) = s.implicit_setter(v) {
                        let written = [(None, v2.clone())];
                        s.check_target_parameters(setter, &this, &written, &|i| {
                            narrowed.contains(&i)
                        });
                    }
                    if !s.is_terminated() {
                        s.store_field(this, v, v2.clone(), span);
                    }
                    v2.clone()
                }
                SuperMember::OfMixin
                | SuperMember::Application(..)
                | SuperMember::FieldOfApplication(..) => {
                    s.unsupported("`super` inside a mixin", span)
                }
                SuperMember::Sdk | SuperMember::Enum(_) => {
                    s.super_beyond_program(
                        this,
                        name,
                        SuperAccess::Write,
                        &[(None, v2.clone())],
                        None,
                        span,
                    );
                    v2.clone()
                }
            },
        );
        value
    }

    /// `super.name` whose target is not in the program's linearization: the
    /// implementation of an SDK superclass (`super.add` in a `ListBase`
    /// subclass), called directly; or, when the superclass only declares the
    /// member abstractly, its `noSuchMethod` forwarder — the receiver's
    /// `noSuchMethod` with the `Invocation`, as the VM's forwarder does.
    fn super_beyond_program(
        &mut self,
        this: Operand,
        name: SymbolId,
        access: SuperAccess,
        evaluated: &[Evaluated],
        site: Option<(ExprId, &ast::Arguments)>,
        span: Span,
    ) -> Operand {
        let text = self.ctx.symbol_name(name).to_string();
        let key = match access {
            SuperAccess::Write => self.ctx.interner.lookup(&format!("{text}_=")),
            _ => Some(name),
        };
        if let Some(f) = key.and_then(|k| self.sdk_super_implementation(k)) {
            let func = &self.ctx.program.functions[f];
            return match (access, func.kind) {
                (SuperAccess::Read, FunctionKind::Function) => self.method_tearoff(this, f, span),
                (SuperAccess::Call, FunctionKind::Getter | FunctionKind::ImplicitAccessor) => {
                    let v = self.call_direct(f, Some(this), Vec::new());
                    self.call_function_value(v, evaluated)
                }
                _ => {
                    let args = self.match_args(f, evaluated);
                    if let Some((call, arguments)) = site {
                        self.arm_tuple(f, call, arguments);
                    }
                    self.call_direct(f, Some(this), args)
                }
            };
        }
        let positional: Vec<Operand> = evaluated
            .iter()
            .filter(|(n, _)| n.is_none())
            .map(|(_, v)| v.clone())
            .collect();
        let named: Vec<(SymbolId, Operand)> = evaluated
            .iter()
            .filter_map(|(n, v)| n.map(|n| (n, v.clone())))
            .collect();
        let mut fields: Vec<Operand> = positional
            .iter()
            .chain(named.iter().map(|(_, v)| v))
            .map(|v| self.coerce(v.clone(), Type::Ref))
            .collect();
        for (n, _) in &named {
            let s = self.ctx.symbol_name(*n).to_string();
            fields.push(self.emit(Instruction::Const(Constant::String(s)), Type::Ref));
        }
        let env = self.emit(Instruction::AllocEnv { values: fields }, Type::Ref);
        let name_op = self.emit(Instruction::Const(Constant::String(text)), Type::Ref);
        let this = self.coerce(this, Type::Ref);
        let code = match access {
            SuperAccess::Call => 0,
            SuperAccess::Read => 1,
            SuperAccess::Write => 2,
        };
        self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_forward_nsm".to_string(),
                args: vec![
                    (this, Type::Ref),
                    (Operand::Constant(Constant::Int(code)), Type::I64),
                    (name_op, Type::Ref),
                    (env, Type::Ref),
                    (
                        Operand::Constant(Constant::Int(positional.len() as i64)),
                        Type::I64,
                    ),
                    (
                        Operand::Constant(Constant::Int(named.len() as i64)),
                        Type::I64,
                    ),
                    (Operand::Constant(Constant::Int(0)), Type::I64),
                ],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// The concrete implementation of `key` in the superclass chain of the
    /// enclosing class beyond the program (the SDK classes it extends or
    /// mixes in).
    fn sdk_super_implementation(&self, key: SymbolId) -> Option<usize> {
        let cid = self.enclosing_class?;
        let mut current = self.ctx.program.classes[cid.0 as usize].supertype_class;
        let mut seen = 0;
        while let Some(c) = current {
            seen += 1;
            if seen > 64 {
                return None;
            }
            let class = &self.ctx.program.classes[c.0 as usize];
            let mixins: Vec<_> = class.mixin_classes.iter().rev().copied().collect();
            for k in std::iter::once(c).chain(mixins) {
                if let Some(f) = self.ctx.declared_for(k, key, self.library())
                    && super::sdk_source::implemented(self.ctx, f.0 as usize)
                {
                    return Some(f.0 as usize);
                }
            }
            current = class.supertype_class;
        }
        None
    }

    /// `super op e` (`super == o`, `super + x`).
    pub fn super_operator(&mut self, op_name_str: &str, right: Operand, span: Span) -> Operand {
        let Some(this) = self.this_for_super(span) else {
            return Operand::Constant(Constant::Null);
        };
        let Some(sym) = self.ctx.interner.lookup(op_name_str) else {
            return self.unsupported(&format!("`super {op_name_str}`"), span);
        };
        let equality = op_name_str == "==";
        let op_name = op_name_str.to_string();
        let ctx = self.ctx;
        self.with_super_target(
            this,
            sym,
            false,
            span,
            &mut |s, target, narrowed, this| match target {
                SuperMember::Function(f) => {
                    // A covariant parameter (`operator ==(covariant num
                    // other)`) checks the argument, as the member's entry does.
                    let value = s.coerce(right.clone(), Type::Ref);
                    s.with_member_type_context(f, Some(this.clone()), None, |b| {
                        b.check_entry_arguments_with(f, std::slice::from_ref(&value), true);
                    });
                    let argument = [(None, right.clone())];
                    s.check_target_parameters(f, &this, &argument, &|i| {
                        narrowed.contains(&i) && !covariant_parameter(ctx, f, i)
                    });
                    let args = s.match_args(f, &argument);
                    s.call_direct(f, Some(this), args)
                }
                _ if equality => s.identical(this, right.clone()),
                _ => s.unsupported(&format!("`super {op_name}`"), span),
            },
        )
    }
}
