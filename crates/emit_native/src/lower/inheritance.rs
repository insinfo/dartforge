//! `super` (P4): `super.m(…)`, `super.x`, `super.x = v` and `super op e`.
//!
//! The specification (§17.21.3 "Super Invocation") looks the member up starting from
//! the superclass of the **lexically** enclosing class, without dispatch on the
//! dynamic class: the call is direct. When the lookup reaches the SDK
//! (`Object`), the members of `Object` are the runtime's: `toString()` is
//! `Instance of 'C'` and `==` is identity. A member that the superclass does not
//! implement is that of its method that passes the use to `noSuchMethod`.

use super::fn_builder::FnBuilder;
use super::members::{Evaluated, full_linearization, has_body};
use super::sdk_source::{self, AccessKind};
use super::typed_entry::{covariant_parameter, narrowed_parameters};
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{ClassId, FunctionKind, VariableId};
use dartforge_frontend::ast::{self, ExprId, ParameterKind};
use dartforge_intern::SymbolId;
use dartforge_types::override_checks::Forwarder;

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
    /// The method of the superclass `.0` that passes the use to `noSuchMethod`.
    Forwarded(ClassId, Forwarder),
    /// The lookup reached the SDK.
    Sdk,
    /// `super.toString()` or `super.index` that reaches the SDK from an enum
    /// (its own body, or a mixin applied to it): the members of the VM's
    /// `_Enum` — `Enum.value` (`EnumAll.v1`) and the index.
    Enum(ClassId),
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
        let lin = full_linearization(self.ctx, cid);
        self.search_after(cid, &lin, 0, name, key)
    }

    /// Looks `name` up (`key`: the name or the setter's) in `lin`, the
    /// [`full_linearization`] of `class`, after position
    /// `pos`. A mixin member with a copy per application answers with the
    /// copy of the application found ([`SuperMember::Application`]).
    fn search_after(
        &self,
        class: ClassId,
        lin: &[ClassId],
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
        key.and_then(|key| self.forwarded_above(lin.get(pos + 1..)?, key))
            .map_or(SuperMember::Sdk, |(c, made)| {
                SuperMember::Forwarded(c, made)
            })
    }

    /// The class in `above`, what follows a class or an application of a mixin in its
    /// [`full_linearization`], whose method passes the member `key` to `noSuchMethod`,
    /// when nothing there implements it. A mixin and an abstract class have no such
    /// method.
    fn forwarded_above(&self, above: &[ClassId], key: SymbolId) -> Option<(ClassId, Forwarder)> {
        let ctx = self.ctx;
        let implemented = |&c: &ClassId| {
            (ctx.declared_for(c, key, self.library()))
                .is_some_and(|f| sdk_source::implemented(ctx, f.0 as usize))
        };
        if above.iter().any(implemented) {
            return None;
        }
        // The superclass has the rest as its own chain; an applied class does not.
        let (_, &class) = (above.iter().enumerate()).find(|&(i, &c)| {
            !ctx.program.class(c).modifiers.is_abstract()
                && !super::members::is_mixin(ctx, c)
                && full_linearization(ctx, c) == above[i..]
        })?;
        let made = (ctx.outline).forwarder(ctx.interner, class, key, self.library())?;
        sdk_source::has_own_no_such_method(ctx, class).then_some((class, made))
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
            let kid = ClassId(k as u32);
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
            let lin = full_linearization(self.ctx, kid);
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
                SuperMember::Forwarded(_, made)
                    if sdk_source::accessor(s.ctx, made.function.0 as usize) =>
                {
                    let v = s.use_forwarded(this, made, AccessKind::Read, &[]);
                    s.call_function_value(v, evaluated)
                }
                SuperMember::Forwarded(_, made) => {
                    if let Some((call, arguments)) = site {
                        s.arm_tuple(made.function.0 as usize, call, arguments);
                    }
                    s.use_forwarded(this, made, AccessKind::Call, evaluated)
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
                    _ => {
                        let access = AccessKind::Call;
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
                SuperMember::Forwarded(_, made)
                    if sdk_source::accessor(s.ctx, made.function.0 as usize) =>
                {
                    s.use_forwarded(this, made, AccessKind::Read, &[])
                }
                SuperMember::Forwarded(c, made) => s.forwarded_tearoff(this, c, made, span),
                // The `toString` of `Object` is not the one that `_Enum` has.
                SuperMember::Enum(_) if s.ctx.symbol_name(name) == "toString" => {
                    s.unsupported("`super.toString` of an enum as a value", span)
                }
                SuperMember::Sdk | SuperMember::Enum(_) => {
                    s.super_beyond_program(this, name, AccessKind::Read, &[], None, span)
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
                SuperMember::Forwarded(_, made) => {
                    s.use_forwarded(this, made, AccessKind::Write, &[(None, v2.clone())]);
                    v2.clone()
                }
                SuperMember::Sdk | SuperMember::Enum(_) => {
                    s.super_beyond_program(
                        this,
                        name,
                        AccessKind::Write,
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

    /// The use `access` of a member that the superclass passes to `noSuchMethod`: what
    /// its method, made from `made`, does with the arguments `evaluated`. An optional one
    /// that they omit has its default value, or is `null`.
    fn use_forwarded(
        &mut self,
        this: Operand,
        made: Forwarder,
        access: AccessKind,
        evaluated: &[Evaluated],
    ) -> Operand {
        let ctx = self.ctx;
        let fid = made.function.0 as usize;
        let this = self.coerce(this, Type::Ref);
        let zero = Operand::Constant(Constant::Int(0));
        let saved = self.forwarder.replace(made);
        let (values, names, tuple) = match access {
            AccessKind::Read => (Vec::new(), Vec::new(), zero),
            AccessKind::Write => {
                let v = self.coerce(evaluated[0].1.clone(), Type::Ref);
                self.check_forwarded_value(fid, &this, &v);
                (vec![v], Vec::new(), zero)
            }
            AccessKind::Call => {
                let given = |n: Option<SymbolId>| evaluated.iter().filter(move |e| e.0 == n);
                let mut positional = given(None);
                let (mut values, mut names) = (Vec::new(), Vec::new());
                for (i, p) in ctx.outline.functions[fid].parameters.iter().enumerate() {
                    let written = if p.kind == ParameterKind::Named {
                        let name = p.external_name.map(|n| ctx.symbol_name(n).to_string());
                        names.push(name.unwrap_or_default());
                        given(p.external_name).next()
                    } else {
                        positional.next()
                    };
                    let v = match written {
                        Some((_, v)) => v.clone(),
                        None => (self.default_value(fid, i))
                            .unwrap_or(Operand::Constant(Constant::Null)),
                    };
                    values.push(self.coerce(v, Type::Ref));
                }
                let recv = Some(this.clone());
                let tuple = if self.generic_function(fid) {
                    let tuple = self.armed_tuple.take().unwrap_or(zero);
                    self.check_method_type_arguments(
                        fid,
                        &values,
                        recv,
                        tuple.clone(),
                        None,
                        false,
                    );
                    tuple
                } else {
                    self.with_member_type_context(fid, recv, None, |b| {
                        b.check_entry_arguments(fid, &values);
                    });
                    zero
                };
                (values, names, tuple)
            }
        };
        let r = self.pass_to_no_such_method(fid, access, this, values, names, tuple, false);
        self.forwarder = saved;
        r
    }

    /// The tear-off `super.m` of a method that the superclass `class` passes to
    /// `noSuchMethod`: that of its method, also where the class of the object has
    /// another one.
    fn forwarded_tearoff(
        &mut self,
        recv: Operand,
        class: ClassId,
        made: Forwarder,
        span: Span,
    ) -> Operand {
        let ctx = self.ctx;
        let fid = made.function.0 as usize;
        // No subclass has another: it is the one that `m` is, as in the VM.
        if self.forwarded_in_subclasses(class, made) {
            return self.method_tearoff(recv, fid, span);
        }
        let f = &ctx.program.functions[fid];
        let name = ctx.symbol_name(f.name).to_string();
        let selector = sdk_source::selector_string(ctx, AccessKind::Call, &name, f.library);
        let symbol = format!(
            "{}$tears",
            sdk_source::forwarder_symbol(ctx, class, &selector)
        );
        self.note_tearoff(&symbol, fid);
        if ctx.arc_memory {
            self.arc_shared_functions.insert(symbol.clone());
        }
        if self.done_entries.insert(symbol.clone()) {
            let mut e = FnBuilder::new(ctx, self.unit_id, symbol.clone(), name, Type::Ref);
            e.forwarder = Some(made);
            let clo = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            let env = e.closure_context(clo);
            let this = e.emit(Instruction::EnvGet { env, index: 0 }, Type::Ref);
            if let Some((values, names, tuple)) = e.forwarded_arguments(fid, &this, args, desc) {
                let call = AccessKind::Call;
                let r = e.pass_to_no_such_method(fid, call, this, values, names, tuple, false);
                if !e.is_terminated() {
                    e.terminate(Terminator::Return(Some(r)));
                }
            }
            self.absorb(e);
        }
        let recv = self.coerce(recv, Type::Ref);
        let values = vec![recv.clone()];
        let env = self.emit(Instruction::AllocEnv { values }, Type::Ref);
        let code_symbol = symbol;
        let c = self.emit(Instruction::AllocClosure { code_symbol, env }, Type::Ref);
        self.define_forwarded_tearoff_rti(c.clone(), made, recv);
        c
    }

    /// Every compiled concrete subclass of `class` passes the member to `noSuchMethod`
    /// by the same method as `class`.
    fn forwarded_in_subclasses(&self, class: ClassId, made: Forwarder) -> bool {
        let ctx = self.ctx;
        let f = &ctx.program.functions[made.function.0 as usize];
        ctx.subtypes(class).iter().all(|&kid| {
            let k = ctx.program.class(kid);
            let chain = full_linearization(ctx, kid);
            let implemented = |&c: &ClassId| {
                (ctx.declared_for(c, f.name, f.library))
                    .is_some_and(|g| sdk_source::implemented(ctx, g.0 as usize))
            };
            !ctx.compiled_library(k.library)
                || k.modifiers.is_abstract()
                || super::members::is_mixin(ctx, kid)
                || !chain.contains(&class)
                || !chain.iter().any(implemented)
                    && (ctx.outline).forwarder(ctx.interner, kid, f.name, f.library) == Some(made)
        })
    }

    /// `super.name` whose target is not in the program's linearization: the
    /// implementation of an SDK superclass (`super.add` in a `ListBase`
    /// subclass), called directly.
    fn super_beyond_program(
        &mut self,
        this: Operand,
        name: SymbolId,
        access: AccessKind,
        evaluated: &[Evaluated],
        site: Option<(ExprId, &ast::Arguments)>,
        span: Span,
    ) -> Operand {
        let text = self.ctx.symbol_name(name).to_string();
        let key = match access {
            AccessKind::Write => self.ctx.interner.lookup(&format!("{text}_=")),
            _ => Some(name),
        };
        let Some(f) = key.and_then(|k| self.sdk_super_implementation(k)) else {
            return self.unsupported(&format!("`super.{text}` that nothing implements"), span);
        };
        let func = &self.ctx.program.functions[f];
        match (access, func.kind) {
            (AccessKind::Read, FunctionKind::Function) => self.super_method_tearoff(this, f, span),
            (AccessKind::Call, FunctionKind::Getter | FunctionKind::ImplicitAccessor) => {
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
        }
    }

    /// The concrete implementation of `key` in the superclass chain of the
    /// enclosing class beyond the program (the SDK classes it extends or
    /// mixes in).
    fn sdk_super_implementation(&self, key: SymbolId) -> Option<usize> {
        let cid = self.enclosing_class?;
        // An enum has no superclass in the model, and a mixin has none: what they do not
        // find is in `Object` (`index` and `toString` of an enum: [`SuperMember::Enum`]).
        let declared = self.ctx.program.classes[cid.0 as usize].supertype_class;
        let mut current = declared.or(self.ctx.core.object_class);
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
                    && sdk_source::implemented(self.ctx, f.0 as usize)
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
                SuperMember::Forwarded(_, made) => {
                    let argument = [(None, right.clone())];
                    s.use_forwarded(this, made, AccessKind::Call, &argument)
                }
                _ if equality => s.identical(this, right.clone()),
                _ => s.unsupported(&format!("`super {op_name}`"), span),
            },
        )
    }
}
