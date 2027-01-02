//! `dart:ffi` (NATIVO-PLANO, FFI): what the FFI transformer of the VM's
//! front end and its compiler do, here in the lowering of the program.
//!
//! * **Native types.** Each native type class that a signature can
//!   use has a [`CType`]: the primitives (`Int8`…`Double`, `Bool`), the
//!   `Pointer` and the ABI-specific integers (`Long`, `Size`, `WChar`…, of the
//!   SDK and of the program), resolved for the target through the
//!   `@AbiSpecificIntegerMapping` annotation. The table goes to the runtime
//!   (`dartforge_ffi_register_type`), which uses it in `sizeOf` and to find the
//!   trampoline of a signature through the RTI.
//! * **Trampolines.** Every native signature `NativeFunction<F>` that appears
//!   in the program (the whole type table, after inference) gets a
//!   trampoline: an entry of the uniform closure convention that checks the
//!   arity, converts the Dart arguments to the C types, calls the native
//!   function through the address kept in the closure ([`Instruction::NativeCall`],
//!   with the extension of the narrow integers that the ABI requires) and converts the
//!   return. `asFunction`/`lookupFunction` (the `dart:ffi` overlay)
//!   ask the runtime for the closure with the trampoline of the signature (the key is the
//!   same on both sides: [`signature_key`]).
//!
//! * **Compounds, variadics and `Handle`.** Structs and unions by value
//!   ([`NativeType::Composite`], with the C layout of the target), the variadic part of
//!   `VarArgs` (including with structs, by the variadic rule of the target) and
//!   `Handle` (the Dart object at the boundary) are also lowered
//!   (`corpus/native/16_ffi_structs_por_valor.dart`, `17_ffi_varargs.dart`,
//!   `18_ffi_handle.dart`).
//!
//! What is still rejected — an ABI-specific integer without a mapping for the
//! target, an empty struct by value,
//! a signature with optional, named or generic parameters — becomes a
//! runtime error with the reason, never a call with the wrong ABI.

use super::closures::{DefaultValue, EntryParam};
use super::fn_builder::FnBuilder;
use crate::context::Context;
use crate::hir::*;
use dartforge_elements::model::{ClassId, FunctionElementId, FunctionKind};
use dartforge_frontend::ast::{self, ParameterKind};
use dartforge_types::TypeId;
use dartforge_types::phase_ffi::{
    CompoundMember, LayoutAnnotation, NativeAnnotation, compound_members,
};
use dartforge_types::table::Type as T;

/// The name of the target ABI in the `Abi` enum of `dart:ffi` (the key of the
/// `@AbiSpecificIntegerMapping` annotations).
fn target_abi() -> &'static str {
    let arm = crate::target::is_aarch64();
    match crate::target::target_os() {
        crate::target::Os::Windows => {
            if arm {
                "windowsArm64"
            } else {
                "windowsX64"
            }
        }
        crate::target::Os::Linux => {
            if arm {
                "linuxArm64"
            } else {
                "linuxX64"
            }
        }
        crate::target::Os::MacOs => {
            if arm {
                "macosArm64"
            } else {
                "macosX64"
            }
        }
        // dart2wasm's choice (`kWasmAbiEnumIndex`, pkg/dart2wasm/lib/abi.dart):
        // the 32-bit mappings of `androidArm`, which match wasm32's C types.
        crate::target::Os::Wasm => "androidArm",
    }
}

/// The C type of a `dart:ffi` primitive by the class name.
fn primitive(name_str: &str) -> Option<CType> {
    Some(match name_str {
        "Int8" => CType::I8,
        "Uint8" => CType::U8,
        "Int16" => CType::I16,
        "Uint16" => CType::U16,
        "Int32" => CType::I32,
        "Uint32" => CType::U32,
        "Int64" => CType::I64,
        "Uint64" => CType::U64,
        "Float" => CType::F32,
        "Double" => CType::F64,
        "Bool" => CType::Bool,
        "Void" => CType::Void,
        "Pointer" => CType::Ptr,
        _ => return None,
    })
}

/// The native type classes of the program with the C type of each one.
pub struct NativeTypes {
    classes: std::collections::HashMap<ClassId, CType>,
    /// Classes that exist in `dart:ffi` but are not lowered by value yet
    /// (`Handle`, `VarArgs`), with the reason.
    rejected: std::collections::HashMap<ClassId, &'static str>,
    /// The subclasses of `Struct` and `Union`: by value, with the C layout.
    composites: std::collections::HashSet<ClassId>,
    /// `VarArgs` (the last parameter of a variadic function).
    varargs: Option<ClassId>,
    /// `Array` (a fixed-size C vector: an `@Array` field or variable).
    array: Option<ClassId>,
}

impl NativeTypes {
    pub fn of_program(ctx: &Context) -> Option<NativeTypes> {
        let ffi = ctx
            .program
            .libraries
            .iter()
            .position(|l| l.uri == "dart:ffi")?;
        let ffi = dartforge_elements::model::LibraryId(ffi as u32);
        let mut classes = std::collections::HashMap::new();
        let mut rejected = std::collections::HashMap::new();
        let mut composites = std::collections::HashSet::new();
        let mut varargs = None;
        let mut array = None;
        let specific_abi = ctx.sdk_class("ffi", "AbiSpecificInteger");
        let struct_ = ctx.sdk_class("ffi", "Struct");
        let union_ = ctx.sdk_class("ffi", "Union");
        for (i, c) in ctx.program.classes.iter().enumerate() {
            let id = ClassId(i as u32);
            let name_str = ctx.symbol_name(c.name);
            if c.library == ffi {
                if let Some(t) = primitive(name_str) {
                    classes.insert(id, t);
                    continue;
                }
                match name_str {
                    "Handle" => {
                        classes.insert(id, CType::Handle);
                    }
                    "VarArgs" => varargs = Some(id),
                    "Array" => array = Some(id),
                    _ => {}
                }
            }
            if c.supertype_class.is_some() && c.supertype_class == specific_abi {
                match abi_mapping(ctx, id) {
                    Some(t) => {
                        classes.insert(id, t);
                    }
                    None => {
                        rejected
                            .insert(id, "ABI-specific integer without a mapping for this target");
                    }
                }
            } else if c.supertype_class.is_some()
                && (c.supertype_class == struct_ || c.supertype_class == union_)
            {
                composites.insert(id);
            }
        }
        Some(NativeTypes {
            classes,
            rejected,
            composites,
            varargs,
            array,
        })
    }

    /// The C type of a native type (argument or return of a signature).
    fn c_type(&self, ctx: &Context, t: TypeId) -> Result<CType, String> {
        match ctx.table.get(t) {
            T::Interface { class, .. } => {
                if let Some(tc) = self.classes.get(class) {
                    return Ok(*tc);
                }
                if let Some(m) = self.rejected.get(class) {
                    return Err(format!("{m} is not supported by the native backend yet"));
                }
                Err(format!(
                    "`{}` is not a native type",
                    ctx.symbol_name(ctx.program.classes[class.0 as usize].name)
                ))
            }
            _ => Err("native type is not a `dart:ffi` class".to_string()),
        }
    }

    /// The native type of an argument or return: a primitive, or a struct/union
    /// by value (with the class, to create the returned value).
    fn native_type(
        &self,
        ctx: &Context,
        t: TypeId,
    ) -> Result<(NativeType, Option<ClassId>), String> {
        if let T::Interface { class, .. } = ctx.table.get(t)
            && self.composites.contains(class)
        {
            let layout = layout_c(ctx, *class).ok_or_else(|| {
                format!(
                    "struct `{}` sem layout",
                    ctx.symbol_name(ctx.program.classes[class.0 as usize].name)
                )
            })?;
            if layout.size == 0 {
                return Err("empty struct by value".to_string());
            }
            return Ok((NativeType::Composite(layout), Some(*class)));
        }
        Ok((NativeType::Prim(self.c_type(ctx, t)?), None))
    }

    /// The signature of a native function `F` (from `NativeFunction<F>`), with
    /// structs and unions by value.
    pub fn native_signature(&self, ctx: &Context, f: TypeId) -> Result<NativeSignature, String> {
        match ctx.table.get(f) {
            T::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                if !type_params.is_empty() || !optional.is_empty() || !named.is_empty() {
                    return Err(
                        "native signature with optional, named or generic parameters".to_string(),
                    );
                }
                let (r, ret_class) = self.native_type(ctx, *ret)?;
                let mut ps = Vec::with_capacity(positional.len());
                let mut cs = Vec::with_capacity(positional.len());
                let mut variadic_flag = None;
                for (i, p) in positional.iter().enumerate() {
                    // `VarArgs<(T1, T2…)>` or `VarArgs<T>`, only at the end: the
                    // types of the variadic part.
                    let variadic_set = match ctx.table.get(*p) {
                        T::Interface { class, args, .. } if Some(*class) == self.varargs => {
                            if i + 1 != positional.len() {
                                return Err("VarArgs outside the last parameter".to_string());
                            }
                            variadic_flag = Some(i);
                            match args.first().map(|a| ctx.table.get(*a)) {
                                Some(T::Record {
                                    positional, named, ..
                                }) if named.is_empty() => positional.to_vec(),
                                Some(_) => args.to_vec(),
                                None => return Err("VarArgs without a type argument".to_string()),
                            }
                        }
                        _ => vec![*p],
                    };
                    for v in variadic_set {
                        match self.native_type(ctx, v)? {
                            (NativeType::Prim(CType::Void), _) => {
                                return Err("`Void` native parameter".to_string());
                            }
                            (t, c) => {
                                ps.push(t);
                                cs.push(c);
                            }
                        }
                    }
                }
                Ok(NativeSignature {
                    ret: r,
                    ret_class,
                    params: ps,
                    class_params: cs,
                    variadic_flag,
                })
            }
            _ => Err("NativeFunction without a function type".to_string()),
        }
    }

    /// The signatures `F` of every concrete `NativeFunction<F>` of the program.
    fn program_signatures(&self, ctx: &Context) -> Vec<TypeId> {
        // Not only the concrete `NativeFunction<F>`: `lookupFunction<NS, DS>`
        // and `asFunction` instantiate `NativeFunction<NS>` inside the generic
        // body, and the concrete signature only appears as a type
        // argument of the call. Every function type made only of native types is
        // a candidate signature (the Dart types — `int`, `void` — are never
        // native classes, so a Dart signature does not get in by
        // mistake, and an extra entry only costs a trampoline).
        let mut seen_set = std::collections::HashSet::new();
        let mut exit = Vec::new();
        for i in 0..ctx.table.len() {
            let f = TypeId(i as u32);
            if matches!(ctx.table.get(f), T::Function { .. })
                && !contains_type_parameter(ctx, f)
                && self.native_signature(ctx, f).is_ok()
                && seen_set.insert(f)
            {
                exit.push(f);
            }
        }
        exit
    }

    /// The table (RTI id of the class, letter of the C type) that the runtime receives.
    pub fn rti_table(&self, ctx: &Context) -> Vec<(i64, char)> {
        let mut v: Vec<(i64, char)> = self
            .classes
            .iter()
            .map(|(c, t)| (ctx.id_rti(*c), t.letter()))
            .collect();
        // `VarArgs`: the mark of the variadic part in the key.
        v.extend(self.varargs.map(|c| (ctx.id_rti(c), '*')));
        v.sort_unstable();
        v
    }
}

/// Whether the type mentions a type parameter (it is not a concrete signature).
pub(super) fn contains_type_parameter(ctx: &Context, t: TypeId) -> bool {
    match ctx.table.get(t) {
        T::TypeParameter { .. } => true,
        T::Interface { args, .. } => args.iter().any(|a| contains_type_parameter(ctx, *a)),
        T::Function {
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            contains_type_parameter(ctx, *ret)
                || positional
                    .iter()
                    .chain(optional.iter())
                    .any(|a| contains_type_parameter(ctx, *a))
                || named
                    .iter()
                    .any(|(_, a, _)| contains_type_parameter(ctx, *a))
        }
        _ => false,
    }
}

/// The C type that `@AbiSpecificIntegerMapping({Abi.x: Int32(), …})` gives the
/// class on the target.
fn abi_mapping(ctx: &Context, c: ClassId) -> Option<CType> {
    let class = &ctx.program.classes[c.0 as usize];
    let decl = class.decl?;
    let of_sdk = ctx.program.library(class.library).is_sdk;
    let unit = ctx.program.unit(decl.unit);
    let a = &unit.ast;
    let target = target_abi();
    let native = |name: &str| {
        primitive(name).filter(|t| {
            !matches!(
                t,
                CType::Void | CType::Ptr | CType::F32 | CType::F64 | CType::Bool
            )
        })
    };
    for an in a.decls[decl.decl.0 as usize].metadata.iter() {
        // By the value, however it is written (`ffi.Int32()`, a constant).
        if let Some(value) = ctx.ffi_annotations.get(&(decl.unit, an.span.start))
            && !value.mapping.is_empty()
        {
            let (_, class) = value.mapping.iter().find(|(abi, _)| {
                ctx.symbol_name(ctx.program.variables[abi.0 as usize].name) == target
            })?;
            return native(ctx.symbol_name(ctx.program.classes[class.0 as usize].name));
        }
        // The annotations of `dart:ffi` itself have no value here: it is a module
        // apart, and all of them have this form.
        if !of_sdk
            || an.name.last().map(|n| ctx.interner.resolve(n.sym))
                != Some("AbiSpecificIntegerMapping")
        {
            continue;
        }
        let arg = an.arguments.as_ref()?.args.first()?;
        let ast::ExprKind::SetOrMap { elements, .. } = &a.exprs[arg.value.0 as usize].kind else {
            return None;
        };
        for e in elements.iter() {
            let ast::CollectionElement::MapEntry { key, value, .. } = e else {
                continue;
            };
            let map_key = match &a.exprs[key.0 as usize].kind {
                ast::ExprKind::Property { name, .. } => ctx.interner.resolve(name.sym),
                _ => continue,
            };
            if map_key != target {
                continue;
            }
            let cls = match &a.exprs[value.0 as usize].kind {
                ast::ExprKind::Call { target, .. } => match &a.exprs[target.0 as usize].kind {
                    ast::ExprKind::Identifier(n) => ctx.interner.resolve(n.sym),
                    _ => return None,
                },
                ast::ExprKind::InstanceCreation { ty, .. } => match &a.types[ty.0 as usize].kind {
                    ast::TypeKind::Named { name, .. } => ctx.interner.resolve(name.last()?.sym),
                    _ => return None,
                },
                _ => return None,
            };
            return native(cls);
        }
    }
    None
}

/// The key in a symbol name, without ambiguity: `.` (end of `S<rti>.`)
/// becomes `$p` and `*` (start of the variadics) becomes `$v`.
fn escape_key(map_key: &str) -> String {
    map_key.replace('.', "$p").replace('*', "$v")
}

/// A native signature: return (with the class of a struct returned
/// by value) and parameters.
pub struct NativeSignature {
    pub ret: NativeType,
    pub ret_class: Option<ClassId>,
    pub params: Vec<NativeType>,
    pub class_params: Vec<Option<ClassId>>,
    /// Variadic function: how many parameters are fixed.
    pub variadic_flag: Option<usize>,
}

/// The key of a signature: the letter of the return, `_` and those of the parameters
/// (`i_ip` = `Int32 Function(Int32, Pointer)`); a struct by value is
/// `S<RTI id of the class>.`. The runtime computes the same key from the RTI.
pub fn signature_key(ctx: &Context, a: &NativeSignature) -> String {
    let letter = |t: &NativeType, class: Option<ClassId>, s: &mut String| match (t, class) {
        (NativeType::Prim(tc), _) => s.push(tc.letter()),
        (NativeType::Composite(_), Some(c)) => s.push_str(&format!("S{}.", ctx.id_rti(c))),
        (NativeType::Composite(_), None) => s.push('?'),
    };
    let mut s = String::with_capacity(a.params.len() + 2);
    letter(&a.ret, a.ret_class, &mut s);
    s.push('_');
    for (i, (p, c)) in a.params.iter().zip(&a.class_params).enumerate() {
        if a.variadic_flag == Some(i) {
            s.push('*');
        }
        letter(p, *c, &mut s);
    }
    if a.variadic_flag == Some(a.params.len()) {
        s.push('*');
    }
    s
}

/// Generates the trampolines of the signatures of the program and the tables that the
/// runtime receives when preparing the isolate.
pub fn lower_ffi(ctx: &Context, module: &mut Module) {
    let Some(types) = NativeTypes::of_program(ctx) else {
        return;
    };
    module.ffi_types = types.rti_table(ctx);
    if let Some(comp) = composites(ctx) {
        let idx = |v: dartforge_elements::model::VariableId, c: ClassId| {
            super::members::layout(ctx, c)
                .iter()
                .position(|&x| x == v)
                .map_or(-1, |i| (i + super::enums::layout_base(ctx, c)) as i64)
        };
        let mut v: Vec<FfiComposite> = comp
            .classes
            .iter()
            .filter_map(|(c, l)| {
                Some(FfiComposite {
                    rti: ctx.id_rti(*c),
                    class: i64::from(ctx.class_id_of(*c)?),
                    fields: (super::members::layout(ctx, *c).len()
                        + super::enums::layout_base(ctx, *c)) as i64,
                    base_index: idx(comp.base, *c),
                    offset_index: idx(comp.offset, *c),
                    size: l.size as i64,
                    alignment: l.alignment as i64,
                })
            })
            .collect();
        v.sort_by_key(|x| x.rti);
        module.ffi_composites = v;
    }
    let mut done = std::collections::HashSet::new();
    for f in types.program_signatures(ctx) {
        // A signature that is not lowered stays without a trampoline: the runtime rejects
        // the call with the signature.
        let Ok(signature) = types.native_signature(ctx, f) else {
            continue;
        };
        let map_key = signature_key(ctx, &signature);
        if !done.insert(map_key.clone()) {
            continue;
        }
        let symbol = format!("df.ffi.{}$ent", escape_key(&map_key));
        let unit = dartforge_elements::model::UnitId(0);
        let mut b = FnBuilder::new(
            ctx,
            unit,
            symbol.clone(),
            format!("ffi {map_key}"),
            Type::Ref,
        );
        b.trampoline_body(&signature);
        module.functions.push(b.func);
        module.functions.extend(b.extra_functions);
        module
            .dart_scalar_parameters
            .extend(b.dart_scalar_parameters);
        module.dart_rti_parameters.extend(b.dart_rti_parameters);
        module
            .dart_vector_parameters
            .extend(b.dart_vector_parameters);
        module.arc_uniform_returns.extend(b.arc_uniform_returns);
        module.dart_ref_returns.extend(b.dart_ref_returns);
        module.arc_rti_caches.extend(b.arc_rti_caches);
        module.dart_scalar_globals.extend(b.dart_scalar_globals);
        module.arc_shared_functions.extend(b.arc_shared_functions);
        module
            .arc_direct_local_functions
            .extend(b.arc_direct_local_functions);
        module.globals.extend(b.extra_globals);
        module.ffi_trampolines.push((map_key.clone(), symbol));
        // The callback of the same signature (`Pointer.fromFunction`,
        // `NativeCallable`): the HIR body; the C entry comes out in the emitter. A
        // callback is never variadic.
        if signature.variadic_flag.is_some() {
            continue;
        }
        let body = format!("df.ffi.{}$cb", escape_key(&map_key));
        let mut b = FnBuilder::new(
            ctx,
            unit,
            body.clone(),
            format!("ffi callback {map_key}"),
            signature.ret.hir_type(),
        );
        b.callback_body(ctx, &signature);
        module.functions.push(b.func);
        module.functions.extend(b.extra_functions);
        module
            .dart_scalar_parameters
            .extend(b.dart_scalar_parameters);
        module.dart_rti_parameters.extend(b.dart_rti_parameters);
        module
            .dart_vector_parameters
            .extend(b.dart_vector_parameters);
        module.arc_uniform_returns.extend(b.arc_uniform_returns);
        module.dart_ref_returns.extend(b.dart_ref_returns);
        module.arc_rti_caches.extend(b.arc_rti_caches);
        module.dart_scalar_globals.extend(b.dart_scalar_globals);
        module.arc_shared_functions.extend(b.arc_shared_functions);
        module
            .arc_direct_local_functions
            .extend(b.arc_direct_local_functions);
        module.globals.extend(b.extra_globals);
        module.ffi_callbacks.push(FfiCallback {
            key: map_key,
            body,
            ret: signature.ret.clone(),
            params: signature.params.clone(),
        });
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// What the VM's front end rewrites in the static calls of `dart:ffi`
    /// (`Pointer.fromFunction`, the `NativeCallable.isolateLocal` and
    /// `.listener` factories, `Struct.create`/`Union.create`): the helper of the
    /// overlay that implements them, with the same parameters, and how the
    /// type arguments and the site reach it.
    pub fn redirected_ffi_call(&self, fid: usize) -> Option<(usize, Redirection)> {
        if super::sync_native_callable::is_creation(self.ctx, fid) {
            return Some((
                self.top_level_function("dart:ffi", "_dartforgeCallableSync")?,
                Redirection::DirectOnly,
            ));
        }
        let f = &self.ctx.program.functions[fid];
        let c = f.class?;
        if self.ctx.program.library(f.library).uri != "dart:ffi" {
            return None;
        }
        let cls = self
            .ctx
            .symbol_name(self.ctx.program.classes[c.0 as usize].name);
        let name_str = self.ctx.symbol_name(f.name);
        let (helper, shape) = match (cls, name_str, f.factory) {
            ("Pointer", "fromFunction", false) if f.static_ => {
                ("_dartforgeFromFunction", Redirection::WithSite)
            }
            ("NativeCallable", "isolateLocal", true) => {
                ("_dartforgeCallableLocal", Redirection::ClassTuple)
            }
            ("NativeCallable", "listener", true) => {
                ("_dartforgeCallableListener", Redirection::ClassTuple)
            }
            // Dart 3.14, not implemented: the helper throws, with the name.
            ("NativeCallable", "isolateGroupBound", true) => {
                ("_dartforgeCallableGroupBound", Redirection::ClassTuple)
            }
            ("Struct" | "Union", "create", false) if f.static_ => {
                ("_dartforgeCompoundCreated", Redirection::DirectOnly)
            }
            _ => return None,
        };
        Some((self.top_level_function("dart:ffi", helper)?, shape))
    }

    /// The body of a native callback: `(context, arguments)` in the
    /// Dart representation (a pointer arrives as an address) → the closure of the
    /// callback through the uniform convention → the return in the Dart representation
    /// (a `Pointer` comes back as an address). An exception of the closure stays
    /// pending: the C entry returns the exceptional return
    /// (`ffi_callbacks.rs`).
    fn callback_body(&mut self, ctx: &Context, a: &NativeSignature) {
        let context = Operand::Val(self.add_param("ctx".to_string(), Type::I64));
        let values: Vec<Operand> = a
            .params
            .iter()
            .enumerate()
            .map(|(i, t)| Operand::Val(self.add_param(format!("a{i}"), t.hir_type())))
            .collect();
        // A struct returned by value: the C entry's result buffer, which the body fills
        // while the struct is still alive (under the real ARC its cell can die and be
        // reused as the body returns).
        let result_buffer = matches!(a.ret, NativeType::Composite(_))
            .then(|| Operand::Val(self.add_param("rt".to_string(), Type::Ptr)));
        // Under ARC, the context and the arguments arrive from the C entry already in
        // scalar representation (addresses, handles and numbers): Trivial.
        if self.ctx.arc_memory {
            let scalars: std::collections::HashSet<ValueId> = self
                .func
                .params
                .iter()
                .filter(|(_, _, t)| {
                    matches!(t, Type::I64 | Type::F64 | Type::I1 | Type::I8 | Type::Ptr)
                })
                .map(|(v, _, _)| *v)
                .collect();
            self.dart_scalar_parameters
                .entry(self.func.symbol.clone())
                .or_default()
                .extend(scalars);
        }
        let clo = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_ffi_callback_closure".to_string(),
                args: vec![(context.clone(), Type::I64)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
        let mut evaluated = Vec::with_capacity(a.params.len());
        for (i, ((v, t), cls)) in values
            .into_iter()
            .zip(a.params.iter())
            .zip(&a.class_params)
            .enumerate()
        {
            let x = match (t, cls) {
                (NativeType::Prim(CType::Handle), _) => self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_handle_object".to_string(),
                        args: vec![(v, Type::I64)],
                        ret_ty: Type::Ref,
                    },
                    Type::Ref,
                ),
                // The `Pointer` comes from the Dart helper, which may throw.
                (NativeType::Prim(CType::Ptr), _) => self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_callback_pointer".to_string(),
                        args: vec![
                            (context.clone(), Type::I64),
                            (Operand::Constant(Constant::Int(i as i64)), Type::I64),
                            (v, Type::I64),
                        ],
                        ret_ty: Type::Ref,
                    },
                    Type::Ref,
                ),
                // A struct by value: a copy over Dart heap memory
                // (the VM also copies it into a `TypedData`).
                (NativeType::Composite(_), Some(c)) => self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_compound_copy".to_string(),
                        args: vec![
                            (Operand::Constant(Constant::Int(ctx.id_rti(*c))), Type::I64),
                            (v, Type::I64),
                        ],
                        ret_ty: Type::Ref,
                    },
                    Type::Ref,
                ),
                _ => self.coerce(v, Type::Ref),
            };
            evaluated.push((None, x));
        }
        // The callback of a `NativeCallable`, whose type its signature fixes.
        self.checked_value_calls = true;
        let r = self.call_function_value(clo, &evaluated);
        if self.is_terminated() {
            return;
        }
        let result = match &a.ret {
            NativeType::Prim(CType::Void) => None,
            NativeType::Prim(CType::Handle) => {
                let r = self.coerce(r, Type::Ref);
                Some(self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_handle_new".to_string(),
                        args: vec![(r, Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                ))
            }
            NativeType::Prim(CType::Ptr) => {
                let r = self.coerce(r, Type::Ref);
                Some(self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_pointer_address".to_string(),
                        args: vec![(r, Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                ))
            }
            // The bytes of the returned struct, copied into the C entry's buffer while
            // the body still holds the struct (its bytes can die with it as the body
            // returns); the C entry reads the buffer, not the result.
            NativeType::Composite(layout) => {
                let r = self.coerce(r, Type::Ref);
                let buffer = result_buffer.expect("the result buffer of a struct return");
                self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_compound_write".to_string(),
                        args: vec![
                            (buffer, Type::Ptr),
                            (r, Type::Ref),
                            (
                                Operand::Constant(Constant::Int(layout.size as i64)),
                                Type::I64,
                            ),
                        ],
                        ret_ty: Type::Void,
                    },
                    Type::Void,
                );
                Some(Operand::Constant(Constant::Int(0)))
            }
            NativeType::Prim(tc) => Some(self.coerce(r, tc.hir_type())),
        };
        if !self.is_terminated() {
            self.terminate(Terminator::Return(result));
        }
    }

    /// The body of a trampoline: `(closure, args, desc)` of the uniform
    /// convention → the native call → the return as `Ref`. A struct by
    /// value goes as the address of its bytes; one returned by value is
    /// created before (over a new `Uint8List`, like the VM) and the call writes
    /// into it.
    fn trampoline_body(&mut self, a: &NativeSignature) {
        let clo = Operand::Val(self.add_param("closure".to_string(), Type::Ref));
        let args = Operand::Val(self.add_param_vector(DartEntryVector::Arguments));
        let desc = Operand::Val(self.add_param_vector(DartEntryVector::Descriptor));
        self.declare_arc_uniform_return();
        let infos: Vec<EntryParam> = a
            .params
            .iter()
            .map(|_| EntryParam {
                name: None,
                kind: ParameterKind::Required,
                required: true,
                pattern: DefaultValue::Absent,
            })
            .collect();
        let Some(values) = self.unpack_closure(&infos, args, desc, 0) else {
            return;
        };
        let target = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_ffi_closure_address".to_string(),
                args: vec![(clo.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let result = self.signature_native_call(target, &values, a, Some(clo));
        self.terminate(Terminator::Return(Some(result)));
    }
}

/// The flattened C layout of a struct or union of the program.
pub fn layout_c(ctx: &Context, c: ClassId) -> Option<LayoutC> {
    let comp = composites(ctx)?;
    let l = comp.classes.get(&c)?;
    let mut leaves = Vec::new();
    for (offset, field) in l.fields.values() {
        flatten(ctx, field, *offset, &mut leaves)?;
    }
    leaves.sort_by_key(|(o, _)| *o);
    Some(LayoutC {
        size: l.size,
        alignment: l.alignment,
        leaves,
    })
}

/// The primitive leaves of a field at `base`.
fn flatten(
    ctx: &Context,
    t: &FieldType,
    base: usize,
    leaves: &mut Vec<(usize, CType)>,
) -> Option<()> {
    match t {
        FieldType::Prim(tc) => leaves.push((base, *tc)),
        FieldType::Composite(c) => {
            let inside = layout_c(ctx, *c)?;
            leaves.extend(inside.leaves.iter().map(|(o, tc)| (base + o, *tc)));
        }
        FieldType::Array { elem, dims, .. } => {
            let step = size_of(ctx, elem);
            for i in 0..dims.iter().product::<usize>() {
                flatten(ctx, elem, base + i * step, leaves)?;
            }
        }
    }
    Some(())
}

// ─── Structs and unions (`Struct`, `Union`, `@Array`, `@Packed`) ───────────
//
// What the FFI transformer of the VM's front end does with a subclass of
// `Struct`/`Union`: the layout of the `external` fields in the target ABI (C: each
// field at the next multiple of its alignment; the struct with the size
// rounded to the largest alignment; `@Packed(n)` limits the alignments; in the
// union everything starts at 0), and each access to one of those fields becomes a load or
// store at `_typedDataBase` + `_offsetInBytes` + the field offset
// (`FnBuilder::read_ffi_field`). The runtime receives the size and the alignment
// of each compound (`sizeOf<S>()`, `Pointer<S>.ref`, `[i]`), per class.

/// How a redirected call ([`FnBuilder::redirected_ffi_call`])
/// passes to the helper what the VM's front end would resolve at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redirection {
    /// The same arguments and the same type tuple.
    DirectOnly,
    /// The tuple of a factory of a generic class (the last argument) becomes
    /// that of the generic helper.
    ClassTuple,
    /// One more argument: the call site (`fromFunction`, one trampoline
    /// per site).
    WithSite,
}

/// The type of a compound field.
#[derive(Debug, Clone)]
pub enum FieldType {
    Prim(CType),
    Composite(ClassId),
    /// `@Array(d0, d1…)` of `elem` elements (the innermost type). With
    /// `variable`, the first dimension only counts for the size of the struct:
    /// an index of it is not checked.
    Array {
        elem: Box<FieldType>,
        dims: Vec<usize>,
        variable: bool,
    },
}

/// The layout of a struct or union.
#[derive(Debug, Clone)]
pub struct Composite {
    pub size: usize,
    pub alignment: usize,
    /// Offset and type of each field, by its getter: the implicit one of an
    /// `external` variable or a written `external` one.
    pub fields: std::collections::HashMap<FunctionElementId, (usize, FieldType)>,
    /// The getter of each written `external` setter.
    pub setters: std::collections::HashMap<FunctionElementId, FunctionElementId>,
}

/// The compounds of the program and the `_Compound` fields that the accesses use.
pub struct Composites {
    pub classes: std::collections::HashMap<ClassId, Composite>,
    pub base: dartforge_elements::model::VariableId,
    pub offset: dartforge_elements::model::VariableId,
}

/// The compounds of the program (computed once per context).
pub fn composites<'c>(ctx: &'c Context) -> Option<&'c Composites> {
    ctx.ffi_composites
        .get_or_init(|| compute_composites(ctx))
        .as_ref()
}

fn compute_composites(ctx: &Context) -> Option<Composites> {
    let types = NativeTypes::of_program(ctx)?;
    let compound = ctx.sdk_class("ffi", "_Compound")?;
    let field = |name_str: &str| {
        ctx.program.classes[compound.0 as usize]
            .fields
            .iter()
            .copied()
            .find(|v| ctx.symbol_name(ctx.program.variables[v.0 as usize].name) == name_str)
    };
    let (base, offset) = (field("_typedDataBase")?, field("_offsetInBytes")?);
    let struct_ = ctx.sdk_class("ffi", "Struct");
    let union_ = ctx.sdk_class("ffi", "Union");
    let mut calc = Computation {
        ctx,
        types: &types,
        struct_,
        union_,
        done_set: Default::default(),
        ongoing: Default::default(),
    };
    for i in 0..ctx.program.classes.len() {
        let c = ClassId(i as u32);
        if calc.is_composite(c) {
            calc.layout(c);
        }
    }
    Some(Composites {
        classes: calc
            .done_set
            .into_iter()
            .filter_map(|(c, l)| Some((c, l?)))
            .collect(),
        base,
        offset,
    })
}

struct Computation<'a, 'c> {
    ctx: &'a Context<'c>,
    types: &'a NativeTypes,
    struct_: Option<ClassId>,
    union_: Option<ClassId>,
    done_set: std::collections::HashMap<ClassId, Option<Composite>>,
    ongoing: std::collections::HashSet<ClassId>,
}

impl Computation<'_, '_> {
    fn is_composite(&self, c: ClassId) -> bool {
        let s = self.ctx.program.classes[c.0 as usize].supertype_class;
        s.is_some() && (s == self.struct_ || s == self.union_)
    }

    fn is_union(&self, c: ClassId) -> bool {
        self.union_.is_some()
            && self.ctx.program.classes[c.0 as usize].supertype_class == self.union_
    }

    /// `(size, alignment)` of a field type.
    fn measure(&mut self, t: &FieldType) -> Option<(usize, usize)> {
        match t {
            FieldType::Prim(tc) => Some((tc.c_size(), tc.c_size())),
            FieldType::Composite(c) => self.layout(*c).map(|l| (l.size, l.alignment)),
            FieldType::Array { elem, dims, .. } => {
                let (t, a) = self.measure(elem)?;
                Some((t * dims.iter().product::<usize>(), a))
            }
        }
    }

    fn layout(&mut self, c: ClassId) -> Option<Composite> {
        if let Some(l) = self.done_set.get(&c) {
            return l.clone();
        }
        if !self.ongoing.insert(c) {
            // A compound that contains itself by value: rejected.
            return None;
        }
        let r = self.compute(c);
        self.ongoing.remove(&c);
        self.done_set.insert(c, r.clone());
        r
    }

    fn compute(&mut self, c: ClassId) -> Option<Composite> {
        let ctx = self.ctx;
        let union_ = self.is_union(c);
        let packed = (!union_).then(|| packing(ctx, c)).flatten();
        let mut offset = 0usize;
        let mut largest_alignment = 1usize;
        let mut max_size = 0usize;
        let mut fields = std::collections::HashMap::new();
        let mut setters = std::collections::HashMap::new();
        for member in compound_members(ctx.program, c) {
            let typ = self.field_type(c, &member)?;
            let (t, mut a) = self.measure(&typ)?;
            if let Some(p) = packed {
                a = a.min(p.max(1) as usize);
            }
            let a = a.max(1);
            largest_alignment = largest_alignment.max(a);
            let off = if union_ { 0 } else { offset.div_ceil(a) * a };
            fields.insert(member.getter, (off, typ));
            setters.extend(member.setter.map(|s| (s, member.getter)));
            offset = off + t;
            max_size = max_size.max(t);
        }
        let raw = if union_ { max_size } else { offset };
        let size = raw.div_ceil(largest_alignment) * largest_alignment;
        Some(Composite {
            size,
            alignment: largest_alignment,
            fields,
            setters,
        })
    }

    /// The native type of a field: by the annotation (`@Int32()`, `@Long()`,
    /// `@Array(…)`) or by the declared type (`Pointer<…>`, another struct).
    fn field_type(&mut self, c: ClassId, member: &CompoundMember) -> Option<FieldType> {
        let ctx = self.ctx;
        let declared = match member.variable {
            Some(v) => super::members::variable_type(ctx, v),
            None => {
                ctx.outline
                    .functions
                    .get(member.getter.0 as usize)?
                    .return_type
            }
        };
        let unit = ctx.program.classes[c.0 as usize].decl?.unit;
        let u = ctx.program.unit(unit);
        for an in u.ast.member(member.node).metadata.iter() {
            // The value of the annotation, however it is written: an alias
            // (`typedef DWORD = Uint32;` and `@DWORD()`, the Win32 structures of
            // package:prometheus_client), a prefix (`@ffi.Int32()`), a
            // constant (`@size`). By the text, the field had no type, the struct no
            // layout and `.ref` threw "struct or union not registered"
            // (docs/NATIVO-PROJETOS-REAIS.md, C13).
            let Some(value) = ctx.ffi_annotations.get(&(unit, an.span.start)) else {
                continue;
            };
            if Some(value.class) == self.types.array {
                let (dims, variable) = array_size(value)?;
                let elem = self.array_element(declared)?;
                return Some(FieldType::Array {
                    elem: Box::new(elem),
                    dims,
                    variable,
                });
            }
            if let Some(tc) = self.types.classes.get(&value.class) {
                return Some(FieldType::Prim(*tc));
            }
        }
        match ctx.table.get(declared) {
            T::Interface { class, .. } if self.types.classes.get(class) == Some(&CType::Ptr) => {
                Some(FieldType::Prim(CType::Ptr))
            }
            T::Interface { class, .. } if self.is_composite(*class) => {
                Some(FieldType::Composite(*class))
            }
            _ => None,
        }
    }

    /// The innermost type of `Array<Array<…<E>>>`.
    fn array_element(&mut self, t: TypeId) -> Option<FieldType> {
        let T::Interface { class, args, .. } = self.ctx.table.get(t) else {
            return None;
        };
        if Some(*class) == self.types.array {
            return self.array_element(*args.first()?);
        }
        if let Some(tc) = self.types.classes.get(class) {
            return Some(FieldType::Prim(*tc));
        }
        if self.is_composite(*class) {
            return Some(FieldType::Composite(*class));
        }
        None
    }
}

/// The dimensions of an `@Array`, and whether the first one is variable. Only
/// after a first dimension of 0 can one be negative (`layout_annotations`): it
/// keeps its bits, and the size is 0.
fn array_size(value: &LayoutAnnotation) -> Option<(Vec<usize>, bool)> {
    let (dims, variable) = value.dimensions.as_ref()?;
    Some((dims.iter().map(|d| *d as usize).collect(), *variable))
}

/// The largest alignment of the fields of `c` (`@Packed(1)`).
fn packing(ctx: &Context, c: ClassId) -> Option<i64> {
    let decl = ctx.program.classes[c.0 as usize].decl?;
    let u = ctx.program.unit(decl.unit);
    let metadata = &u.ast.decls[decl.decl.0 as usize].metadata;
    metadata.iter().find_map(|an| {
        ctx.ffi_annotations
            .get(&(decl.unit, an.span.start))?
            .packing
    })
}

/// The innermost element of `Array<Array<…<E>>>` with `n` levels (the
/// dimensions of the annotation): a primitive native type, a pointer or a compound.
fn native_array_element(
    ctx: &Context,
    types: &NativeTypes,
    t: TypeId,
    n: usize,
) -> Option<FieldType> {
    let T::Interface { class, args, .. } = ctx.table.get(t) else {
        return None;
    };
    if n > 0 {
        if Some(*class) != types.array {
            return None;
        }
        return native_array_element(ctx, types, *args.first()?, n - 1);
    }
    if let Some(tc) = types.classes.get(class) {
        return (*tc != CType::Void).then_some(FieldType::Prim(*tc));
    }
    types
        .composites
        .contains(class)
        .then_some(FieldType::Composite(*class))
}

impl CType {
    /// The suffix of the load/store natives (`DartForge_ffi_load_i32`).
    fn memory_suffix(self) -> &'static str {
        match self {
            CType::I8 => "i8",
            CType::U8 | CType::Bool => "u8",
            CType::I16 => "i16",
            CType::U16 => "u16",
            CType::I32 => "i32",
            CType::U32 => "u32",
            CType::I64 | CType::Ptr | CType::Handle => "i64",
            CType::U64 => "u64",
            CType::F32 => "f32",
            CType::F64 => "f64",
            CType::Void => "i64",
        }
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The `external` field of a struct/union: `(base, offset, ty)`
    /// of the access — `_typedDataBase` of the object and `_offsetInBytes` + the
    /// offset of the field in the layout.
    fn ffi_field_address(
        &mut self,
        obj: Operand,
        vid: dartforge_elements::model::VariableId,
    ) -> Option<(Operand, Operand, FieldType)> {
        let v = &self.ctx.program.variables[vid.0 as usize];
        if !v.external || v.static_ {
            return None;
        }
        self.ffi_member_address(obj, v.class?, v.getter?)
    }

    /// [`FnBuilder::ffi_field_address`] of the field of `class` with `getter`.
    fn ffi_member_address(
        &mut self,
        obj: Operand,
        class: ClassId,
        getter: FunctionElementId,
    ) -> Option<(Operand, Operand, FieldType)> {
        let comp = composites(self.ctx)?;
        let (off, typ) = comp.classes.get(&class)?.fields.get(&getter)?.clone();
        let (vbase, vdesl) = (comp.base, comp.offset);
        let span = dartforge_diagnostics::Span { start: 0, end: 0 };
        let base = self.read_field(obj.clone(), vbase, span);
        let d0 = self.read_field(obj, vdesl, span);
        let d0 = self.coerce(d0, Type::I64);
        let d = self.emit(
            Instruction::Add(d0, Operand::Constant(Constant::Int(off as i64))),
            Type::I64,
        );
        Some((base, d, typ))
    }

    /// The body of a written `external` getter or setter that is a field of a
    /// struct/union (`None`: it is not one).
    pub fn ffi_field_accessor(
        &mut self,
        fid: usize,
        obj: Option<&Operand>,
        args: &[Operand],
    ) -> Option<Operand> {
        let class = self.ctx.program.functions[fid].class?;
        let f = FunctionElementId(fid as u32);
        let setter = composites(self.ctx)?
            .classes
            .get(&class)?
            .setters
            .get(&f)
            .copied();
        let (base, d, typ) = self.ffi_member_address(obj?.clone(), class, setter.unwrap_or(f))?;
        if setter.is_some() {
            self.store_ffi_memory(base, d, typ, args.first()?.clone());
            return Some(Operand::Constant(Constant::Null));
        }
        let value = self.read_ffi_memory(base, d, typ);
        Some(self.coerce(value, self.return_repr(fid)))
    }

    /// Read of an `external` field of a struct/union (`None`: it is not one).
    pub fn read_ffi_field(
        &mut self,
        obj: Operand,
        vid: dartforge_elements::model::VariableId,
    ) -> Option<Operand> {
        let (base, d, typ) = self.ffi_field_address(obj, vid)?;
        Some(self.read_ffi_memory(base, d, typ))
    }

    /// The Dart value of type `ty` at `base` + `d` (a `Pointer` or
    /// `TypedData` base): a struct field or an `@Native` variable.
    fn read_ffi_memory(&mut self, base: Operand, d: Operand, typ: FieldType) -> Operand {
        match typ {
            FieldType::Prim(tc) => {
                let ret = if matches!(tc, CType::F32 | CType::F64) {
                    Type::F64
                } else {
                    Type::I64
                };
                // The load checks the base (a pending `RangeError`/`ArgumentError`).
                let v = self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: format!("dartforge_native_DartForge_ffi_load_{}", tc.memory_suffix()),
                        args: vec![(base, Type::Ref), (d, Type::I64)],
                        ret_ty: ret,
                    },
                    ret,
                );
                match tc {
                    CType::Bool => self.emit(
                        Instruction::ICmp(ICmpOp::Ne, v, Operand::Constant(Constant::Int(0))),
                        Type::I1,
                    ),
                    CType::Ptr => self.emit_call_with_check(
                        Instruction::CallRuntime {
                            name: "dartforge_ffi_pointer_new".to_string(),
                            args: vec![(v, Type::I64)],
                            ret_ty: Type::Ref,
                        },
                        Type::Ref,
                    ),
                    _ => v,
                }
            }
            FieldType::Composite(c) => self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_ffi_compound".to_string(),
                    args: vec![
                        (
                            Operand::Constant(Constant::Int(self.ctx.id_rti(c))),
                            Type::I64,
                        ),
                        (base, Type::Ref),
                        (d, Type::I64),
                    ],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            ),
            FieldType::Array {
                dims,
                elem,
                variable,
            } => {
                // `Array._(base, offset, first dimension, the rest)`; a variable
                // first dimension other than 0 goes as its complement.
                let first = dims[0] as i64;
                let first = if variable && first != 0 {
                    !first
                } else {
                    first
                };
                let mut table = Vec::new();
                for &n in &dims[1..] {
                    table.push(b'i');
                    table.extend_from_slice(&(n as i64).to_le_bytes());
                }
                let words: Vec<i64> = table
                    .chunks(8)
                    .map(|c| {
                        let mut w = [0u8; 8];
                        w[..c.len()].copy_from_slice(c);
                        i64::from_le_bytes(w)
                    })
                    .collect();
                let data = self.emit(Instruction::ConstArray(words), Type::Ptr);
                let rest = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_list_from_table".to_string(),
                        args: vec![
                            (data, Type::Ptr),
                            (
                                Operand::Constant(Constant::Int(table.len() as i64)),
                                Type::I64,
                            ),
                        ],
                        ret_ty: Type::Ref,
                    },
                    Type::Ref,
                );
                let Some(f) = self.top_level_function("dart:ffi", "_dartforgeArray") else {
                    return self.unsupported(
                        "dart:ffi without `_dartforgeArray`",
                        dartforge_diagnostics::Span { start: 0, end: 0 },
                    );
                };
                let bytes = size_of(self.ctx, &elem) as i64;
                let args = vec![
                    (None, base),
                    (None, d),
                    (None, Operand::Constant(Constant::Int(first))),
                    (None, rest),
                    (None, Operand::Constant(Constant::Int(bytes))),
                ];
                let args = self.match_args(f, &args);
                self.call_direct(f, None, args)
            }
        }
    }

    /// Write of an `external` field of a struct/union (`false`: it is not one).
    pub fn store_ffi_field(
        &mut self,
        obj: Operand,
        vid: dartforge_elements::model::VariableId,
        val: Operand,
    ) -> bool {
        let Some((base, d, typ)) = self.ffi_field_address(obj, vid) else {
            return false;
        };
        self.store_ffi_memory(base, d, typ, val);
        true
    }

    /// Writes the Dart value `val` of type `ty` at `base` + `d`.
    fn store_ffi_memory(&mut self, base: Operand, d: Operand, typ: FieldType, val: Operand) {
        match typ {
            FieldType::Prim(tc) => {
                let (v, ty) = match tc {
                    CType::F32 | CType::F64 => (self.coerce(val, Type::F64), Type::F64),
                    CType::Bool => {
                        let b = self.coerce(val, Type::I1);
                        (
                            self.emit(
                                Instruction::ZExt {
                                    op: b,
                                    from: Type::I1,
                                    to: Type::I64,
                                },
                                Type::I64,
                            ),
                            Type::I64,
                        )
                    }
                    CType::Ptr => {
                        let p = self.coerce(val, Type::Ref);
                        (
                            self.emit_call_with_check(
                                Instruction::CallRuntime {
                                    name: "dartforge_ffi_pointer_address".to_string(),
                                    args: vec![(p, Type::Ref)],
                                    ret_ty: Type::I64,
                                },
                                Type::I64,
                            ),
                            Type::I64,
                        )
                    }
                    _ => (self.coerce(val, Type::I64), Type::I64),
                };
                // The store checks the base, like the load.
                self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: format!(
                            "dartforge_native_DartForge_ffi_store_{}",
                            tc.memory_suffix()
                        ),
                        args: vec![(base, Type::Ref), (d, Type::I64), (v, ty)],
                        ret_ty: Type::Void,
                    },
                    Type::Void,
                );
            }
            FieldType::Composite(_) | FieldType::Array { .. } => {
                // By value: copies the bytes of the assigned compound.
                let size = size_of(self.ctx, &typ);
                let Some(comp) = composites(self.ctx) else {
                    return;
                };
                let (vbase, vdesl) = (comp.base, comp.offset);
                let span = dartforge_diagnostics::Span { start: 0, end: 0 };
                let val = self.coerce(val, Type::Ref);
                let ob = self.read_field(val.clone(), vbase, span);
                let od = self.read_field(val, vdesl, span);
                let od = self.coerce(od, Type::I64);
                self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_native_DartForge_ffi_copy".to_string(),
                        args: vec![
                            (base, Type::Ref),
                            (d, Type::I64),
                            (ob, Type::Ref),
                            (od, Type::I64),
                            (Operand::Constant(Constant::Int(size as i64)), Type::I64),
                        ],
                        ret_ty: Type::Void,
                    },
                    Type::Void,
                );
            }
        }
    }

    /// The address (i64) of the native symbol `symbol` in the process.
    fn symbol_address(&mut self, symbol: &[u8]) -> Operand {
        let words: Vec<i64> = symbol
            .chunks(8)
            .map(|c| {
                let mut w = [0u8; 8];
                w[..c.len()].copy_from_slice(c);
                i64::from_le_bytes(w)
            })
            .collect();
        let name_str = self.emit(Instruction::ConstArray(words), Type::Ptr);
        self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_ffi_native_symbol".to_string(),
                args: vec![
                    (name_str, Type::Ptr),
                    (
                        Operand::Constant(Constant::Int(symbol.len() as i64)),
                        Type::I64,
                    ),
                ],
                ret_ty: Type::I64,
            },
            Type::I64,
        )
    }

    /// The annotations of an `external` variable that has a `@Native`, and their unit.
    fn native_variable(
        &self,
        vid: dartforge_elements::model::VariableId,
    ) -> Option<(
        dartforge_elements::model::UnitId,
        &'c [ast::Annotation],
        &'c NativeAnnotation,
    )> {
        use dartforge_elements::model::VariableRef;
        let v = &self.ctx.program.variables[vid.0 as usize];
        if !v.external {
            return None;
        }
        let (unit, metadata) = match v.node {
            VariableRef::TopLevel { unit, decl, .. } => {
                let ast = &self.ctx.program.unit(unit).ast;
                (unit, &ast.decls[decl.0 as usize].metadata[..])
            }
            VariableRef::Field { unit, member, .. } => {
                let ast = &self.ctx.program.unit(unit).ast;
                (unit, &ast.members[member.0 as usize].metadata[..])
            }
            _ => return None,
        };
        let native = native_annotation(self.ctx, unit, metadata)?;
        Some((unit, metadata, native))
    }

    /// The symbol of the data of the variable `vid`, when it has a `@Native`. One that
    /// calls a function has no address.
    fn native_variable_symbol(
        &self,
        vid: dartforge_elements::model::VariableId,
    ) -> Option<Vec<u8>> {
        let (_, _, native) = self.native_variable(vid)?;
        if matches!(self.ctx.table.get(native.native_type), T::Function { .. }) {
            return None;
        }
        let name = self.ctx.program.variables[vid.0 as usize].name;
        Some(native_symbol(self.ctx, native, name))
    }

    /// The symbol and the type of the data that the `external` variable, getter or
    /// setter `name` stands for, by its `@Native<T>()`.
    fn native_data(
        &self,
        unit: dartforge_elements::model::UnitId,
        metadata: &[ast::Annotation],
        name: dartforge_intern::SymbolId,
    ) -> Option<Result<(Vec<u8>, FieldType), String>> {
        let native = native_annotation(self.ctx, unit, metadata)?;
        let native_type = native.native_type;
        let Some(types) = NativeTypes::of_program(self.ctx) else {
            return Some(Err("@Native without dart:ffi".to_string()));
        };
        let symbol = native_symbol(self.ctx, native, name);
        // `@Array(d0, d1…)` on the variable: the data is the C vector, with the
        // elements of the native type (`Array<Array<…<E>>>`), like an `@Array`
        // field of a struct.
        let array = matches!(self.ctx.table.get(native_type), T::Interface { class, .. }
            if types.array == Some(*class));
        if array
            && let Some(size) = metadata
                .iter()
                .filter_map(|an| self.ctx.ffi_annotations.get(&(unit, an.span.start)))
                .find(|value| types.array == Some(value.class))
        {
            let Some((dims, variable)) = array_size(size).filter(|(dims, _)| !dims.is_empty())
            else {
                return Some(Err(
                    "@Array of an @Native variable without constant dimensions".to_string(),
                ));
            };
            let Some(elem) = native_array_element(self.ctx, &types, native_type, dims.len()) else {
                return Some(Err(
                    "@Native of `Array` with an element that is not a native type".to_string(),
                ));
            };
            return Some(Ok((
                symbol,
                FieldType::Array {
                    elem: Box::new(elem),
                    dims,
                    variable,
                },
            )));
        }
        let typ = match types.native_type(self.ctx, native_type) {
            Ok((NativeType::Prim(CType::Void), _)) => {
                return Some(Err("`Void` @Native variable".to_string()));
            }
            Ok((NativeType::Prim(tc), _)) => FieldType::Prim(tc),
            Ok((NativeType::Composite(_), Some(c))) => FieldType::Composite(c),
            Ok(_) => return Some(Err("type of an @Native variable".to_string())),
            Err(m) => return Some(Err(m)),
        };
        Some(Ok((symbol, typ)))
    }

    /// The base (a `Pointer` to the symbol) of an `@Native` variable.
    fn native_variable_base(&mut self, symbol: &[u8]) -> Operand {
        let e = self.symbol_address(symbol);
        self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_ffi_pointer_new".to_string(),
                args: vec![(e, Type::I64)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// Read of an `@Native` variable (`None`: it is not one).
    pub fn read_native_variable(
        &mut self,
        vid: dartforge_elements::model::VariableId,
        span: dartforge_diagnostics::Span,
    ) -> Option<Operand> {
        let (unit, metadata, native) = self.native_variable(vid)?;
        let name = self.ctx.program.variables[vid.0 as usize].name;
        // With the type of a function it is a getter that calls it.
        if matches!(self.ctx.table.get(native.native_type), T::Function { .. }) {
            let v = self.call_native_function(native, name, &[], &[], span);
            return Some(self.native_getter_result(vid, v));
        }
        let (symbol, typ) = match self.native_data(unit, metadata, name)? {
            Ok(x) => x,
            Err(m) => return Some(self.unsupported(&m, span)),
        };
        let base = self.native_variable_base(&symbol);
        Some(self.read_ffi_memory(base, Operand::Constant(Constant::Int(0)), typ))
    }

    /// Read of an `external` variable of an instance, an extension or an extension type
    /// with `@Native`: the native function takes `this` (`None`: it has no `@Native`).
    pub fn call_native_getter(
        &mut self,
        vid: dartforge_elements::model::VariableId,
        this: &Operand,
        span: dartforge_diagnostics::Span,
    ) -> Option<Operand> {
        let (_, _, native) = self.native_variable(vid)?;
        let variable = self.ctx.program.variable(vid);
        let fields = (variable.getter).map(|f| self.native_field_arguments(f.0 as usize, true));
        let this = std::slice::from_ref(this);
        let fields = fields.unwrap_or_default();
        let v = self.call_native_function(native, variable.name, this, &fields, span);
        Some(self.native_getter_result(vid, v))
    }

    /// The result `v` of the native function that the getter of `vid` calls, as a value of
    /// the type of the variable.
    fn native_getter_result(
        &mut self,
        vid: dartforge_elements::model::VariableId,
        v: Operand,
    ) -> Operand {
        let declared = super::members::variable_type(self.ctx, vid);
        match self.ctx.to_hir_type(declared) {
            Type::Void => Operand::Constant(Constant::Null),
            t => self.coerce(v, t),
        }
    }

    /// Write of an `@Native` variable (`false`: it is not one, or it is a getter that
    /// calls a function; every variable has the code that writes it, the final ones too).
    pub fn store_native_variable(
        &mut self,
        vid: dartforge_elements::model::VariableId,
        val: Operand,
        span: dartforge_diagnostics::Span,
    ) -> bool {
        let Some((unit, metadata, native)) = self.native_variable(vid) else {
            return false;
        };
        if matches!(self.ctx.table.get(native.native_type), T::Function { .. }) {
            return false;
        }
        let name = self.ctx.program.variables[vid.0 as usize].name;
        let Some(r) = self.native_data(unit, metadata, name) else {
            return false;
        };
        let (symbol, typ) = match r {
            Ok(x) => x,
            Err(m) => {
                self.unsupported(&m, span);
                return true;
            }
        };
        let base = self.native_variable_base(&symbol);
        self.store_ffi_memory(base, Operand::Constant(Constant::Int(0)), typ, val);
        true
    }

    /// `Native.addressOf<T>(x)` (what the VM's front end rewrites): the
    /// `Pointer` to the symbol of the cited `@Native` function or variable.
    pub fn native_address(
        &mut self,
        ast: &ast::Ast,
        arg: ast::ExprId,
        span: dartforge_diagnostics::Span,
    ) -> Operand {
        use dartforge_elements::model::Element;
        use dartforge_types::resolved::{MemberRef, Resolved};
        // The argument can have parentheses: it is still the element.
        let mut arg = arg;
        while let ast::ExprKind::Parenthesized(inner) = &ast.expr(arg).kind {
            arg = *inner;
        }
        let resolved = match self.ctx.get_resolved(self.unit_id, arg).cloned() {
            None => match &ast.expr(arg).kind {
                ast::ExprKind::Identifier(n) => self.resolve_by_name(n.sym),
                _ => None,
            },
            resolved => resolved,
        };
        // A static method or field of a class, of an extension type or of an
        // extension has a native address like a top-level one.
        let el = match resolved {
            Some(Resolved::Element(e)) => Some(e),
            Some(Resolved::Member {
                member: MemberRef::Function(f),
                ..
            })
            | Some(Resolved::ExtensionMember { member: f, .. }) => Some(Element::Function(f)),
            Some(Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            }) => Some(Element::Variable(v)),
            _ => None,
        };
        let symbol = match el {
            Some(Element::Function(f)) => {
                let fid = f.0 as usize;
                match self.ctx.program.functions[fid].variable {
                    Some(vid) => self.native_variable_symbol(vid),
                    None => function_metadata(self.ctx, fid).and_then(|(unit, meta)| {
                        let native = native_annotation(self.ctx, unit, meta)?;
                        let function = &self.ctx.program.functions[fid];
                        let calls = function.kind == FunctionKind::Getter
                            && matches!(self.ctx.table.get(native.native_type), T::Function { .. });
                        (!calls).then(|| native_symbol(self.ctx, native, function.name))
                    }),
                }
            }
            Some(Element::Variable(vid)) => self.native_variable_symbol(vid),
            _ => None,
        };
        let Some(symbol) = symbol else {
            return self.language_error(
                "Argument to 'Native.addressOf' must be annotated with @Native.",
                span,
            );
        };
        self.native_variable_base(&symbol)
    }
}

/// The value of the `@Native` annotation among `metadata`, of unit `unit`,
/// however it is written (`@ffi.Native<…>()`, a constant).
fn native_annotation<'c>(
    ctx: &'c Context,
    unit: dartforge_elements::model::UnitId,
    metadata: &[ast::Annotation],
) -> Option<&'c NativeAnnotation> {
    metadata.iter().find_map(|an| {
        let value = ctx.ffi_annotations.get(&(unit, an.span.start))?;
        value.native.as_ref()
    })
}

/// The symbol of an `@Native` annotation on the declaration `name`.
fn native_symbol(
    ctx: &Context,
    native: &NativeAnnotation,
    name: dartforge_intern::SymbolId,
) -> Vec<u8> {
    let symbol = native.symbol.as_deref();
    symbol
        .unwrap_or_else(|| ctx.symbol_name(name))
        .as_bytes()
        .to_vec()
}

/// The size in bytes of a field type (compounds already computed).
fn size_of(ctx: &Context, t: &FieldType) -> usize {
    match t {
        FieldType::Prim(tc) => tc.c_size(),
        FieldType::Composite(c) => composites(ctx)
            .and_then(|x| x.classes.get(c))
            .map_or(0, |l| l.size),
        FieldType::Array { elem, dims, .. } => size_of(ctx, elem) * dims.iter().product::<usize>(),
    }
}

// ─── `@Native` ───────────────────────────────────────────────────────────
//
// `@Native<NF>(symbol: 's', isLeaf: …) external R f(…)`: the body is the call
// to the native function `s` (the function name, without `symbol:`), with the signature
// `NF`. The VM resolves the symbol in the *asset* of the library and, without it, in the
// process and in the executable; here the resolution is in the process
// (`dartforge_ffi_native_symbol`, with a cache), where the libc and what the
// program loaded are (`DynamicLibrary.open` with `RTLD_GLOBAL` is not
// needed: the process includes the libraries linked to the executable).

/// The annotations of the declaration of a function.
fn function_metadata<'p>(
    ctx: &'p Context,
    fid: usize,
) -> Option<(dartforge_elements::model::UnitId, &'p [ast::Annotation])> {
    use dartforge_elements::model::FunctionRef;
    let f = &ctx.program.functions[fid];
    let FunctionRef::Function { unit, function } = f.node else {
        return None;
    };
    let a = &ctx.program.unit(unit).ast;
    let meta = a
        .members
        .iter()
        .find(|m| matches!(m.kind, ast::MemberKind::Method(id) if id == function))
        .map(|m| &*m.metadata)
        .or_else(|| {
            a.decls
                .iter()
                .find(|d| matches!(d.kind, ast::DeclKind::Function(id) if id == function))
                .map(|d| &*d.metadata)
        })?;
    Some((unit, meta))
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The body of an `external` with `@Native` (`None`: it does not have the annotation).
    /// `this` is the first argument of the native function of an instance method
    /// (`_transformInstanceMethod` of the VM's FFI transformer) or of an extension.
    pub fn call_annotated_native(
        &mut self,
        fid: usize,
        this: Option<&Operand>,
        args: &[Operand],
        span: dartforge_diagnostics::Span,
    ) -> Option<Operand> {
        let (unit, meta) = function_metadata(self.ctx, fid)?;
        let native = native_annotation(self.ctx, unit, meta)?;
        let function = &self.ctx.program.functions[fid];
        let name = function.name;
        let accessor = matches!(function.kind, FunctionKind::Getter | FunctionKind::Setter);
        if accessor && !matches!(self.ctx.table.get(native.native_type), T::Function { .. }) {
            return Some(self.native_accessor(fid, unit, meta, args, span));
        }
        // The parameters with a name are not part of the native call.
        let parameters = self.ctx.outline.functions[fid].parameters.iter();
        let named = parameters.filter(|p| p.kind == ParameterKind::Named);
        let args = &args[..args.len().saturating_sub(named.count())];
        let with_this: Vec<Operand>;
        let args = match this {
            Some(this) => {
                with_this = std::iter::once(this).chain(args).cloned().collect();
                &with_this[..]
            }
            None => args,
        };
        let fields = self.native_field_arguments(fid, this.is_some());
        let dart_ret = self.return_repr(fid);
        let r = self.call_native_function(native, name, args, &fields, span);
        Some(if dart_ret == Type::Void {
            Operand::Constant(Constant::Null)
        } else {
            self.coerce(r, dart_ret)
        })
    }

    /// The call of the native function of the declaration `name` with `args`; those of
    /// `fields` ([`Self::native_field_arguments`]) give their native field where the
    /// function takes a pointer. The front end has already compared its signature with the
    /// declaration (`dartforge_types::phase_ffi`).
    fn call_native_function(
        &mut self,
        native: &NativeAnnotation,
        name: dartforge_intern::SymbolId,
        args: &[Operand],
        fields: &[bool],
        span: dartforge_diagnostics::Span,
    ) -> Operand {
        let Some(types) = NativeTypes::of_program(self.ctx) else {
            return self.unsupported("@Native without dart:ffi", span);
        };
        let signature = match types.native_signature(self.ctx, native.native_type) {
            Ok(x) => x,
            Err(m) => return self.unsupported(&m, span),
        };
        if args.len() != signature.params.len() {
            return self.unsupported(
                "@Native with an arity different from the native signature",
                span,
            );
        }
        // The arguments were all evaluated. An object without a value in its native field
        // ends the call here: the symbol is not looked up.
        let wrappers: Vec<Operand> = (args.iter().zip(fields).zip(&signature.params))
            .filter(|((_, field), t)| **field && matches!(t, NativeType::Prim(CType::Ptr)))
            .map(|((v, _), _)| v.clone())
            .collect();
        for object in &wrappers {
            self.require_native_field(object);
        }
        let symbol = native_symbol(self.ctx, native, name);
        let target = self.symbol_address(&symbol);
        let r = self.signature_native_call(target, args, &signature, None);
        // The field may point to what the object owns: it lives until the function returns.
        for object in wrappers {
            self.fence_value(object);
        }
        r
    }

    /// Of each argument of the `@Native` function `fid`, whether it is an object with a
    /// native field by its declared type: `NativeFieldWrapperClass1` or a class below it.
    /// With `this` the first one is the object of a method, that of an extension, or the
    /// representation that a variable of an extension type is on.
    fn native_field_arguments(&self, fid: usize, this: bool) -> Vec<bool> {
        let function = &self.ctx.program.functions[fid];
        let wrapper = |t: TypeId| match self.ctx.table.get(t) {
            T::Interface { class, .. } => self.has_native_field(*class),
            _ => false,
        };
        let representation = (function.variable.and(function.class))
            .and_then(|c| self.ctx.program.class(c).representation);
        let object = this.then(|| match (function.extension, representation) {
            (Some(e), _) => wrapper(self.ctx.outline.extensions[e.0 as usize].on),
            (_, Some(v)) => wrapper(super::members::variable_type(self.ctx, v)),
            _ => function.class.is_some_and(|c| self.has_native_field(c)),
        });
        let parameters = self.ctx.outline.functions[fid].parameters.iter();
        (object.into_iter())
            .chain(parameters.map(|p| wrapper(p.ty)))
            .collect()
    }

    /// `c` is `NativeFieldWrapperClass1` of `dart:nativewrappers` or a class below it.
    fn has_native_field(&self, c: ClassId) -> bool {
        let name = "NativeFieldWrapperClass1";
        super::unsendable::extends(self.ctx, c, "dart:nativewrappers", name)
    }

    /// Throws the `NoSuchMethodError` of the official compilers where `object` has no value
    /// in its native field: a class of the program, whose field nothing writes. That of an
    /// object of `dart:io` (a `SecurityContext`, a zlib filter) has the pointer.
    fn require_native_field(&mut self, object: &Operand) {
        let none = self.new_block();
        let given = self.new_block();
        let present = self.new_block();
        let is_null = self.is_null_value(object);
        self.terminate(Terminator::CondBranch {
            cond: is_null,
            then_block: none,
            else_block: given,
        });
        self.set_block(given);
        let object = self.coerce(object.clone(), Type::Ref);
        let field = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_ffi_pointer_address".to_string(),
                args: vec![(object, Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let empty = self.emit(
            Instruction::ICmp(ICmpOp::Eq, field, Operand::Constant(Constant::Int(0))),
            Type::I1,
        );
        self.terminate(Terminator::CondBranch {
            cond: empty,
            then_block: none,
            else_block: present,
        });
        self.set_block(none);
        let null = Operand::Constant(Constant::Null);
        let access = super::sdk_source::AccessKind::Call;
        self.call_by_name(null, access, "_getNativeField", &[]);
        self.terminate(Terminator::Branch(present));
        self.set_block(present);
    }

    /// The getter or setter `fid` of native data (`@Native<Int32>() external int
    /// get errors;`), which reads or writes it like an `external` variable.
    fn native_accessor(
        &mut self,
        fid: usize,
        unit: dartforge_elements::model::UnitId,
        meta: &[ast::Annotation],
        args: &[Operand],
        span: dartforge_diagnostics::Span,
    ) -> Operand {
        let name = self.ctx.program.functions[fid].name;
        let (symbol, typ) = match self.native_data(unit, meta, name) {
            Some(Ok(x)) => x,
            Some(Err(m)) => return self.unsupported(&m, span),
            None => return self.unsupported("@Native accessor without the annotation", span),
        };
        let base = self.native_variable_base(&symbol);
        let start = Operand::Constant(Constant::Int(0));
        match args.last() {
            Some(value) => {
                self.store_ffi_memory(base, start, typ, value.clone());
                Operand::Constant(Constant::Null)
            }
            None => {
                let value = self.read_ffi_memory(base, start, typ);
                self.coerce(value, self.return_repr(fid))
            }
        }
    }

    /// The native call of `target` with the Dart values `args` through the
    /// signature: pointers and structs by their addresses, the return back
    /// as a Dart value (`Pointer`, a new struct over `Uint8List`, a primitive)
    /// — what the `asFunction` trampoline and the body of an `@Native` do.
    /// `closure`: the trampoline's, for the type of the returned `Pointer`.
    fn signature_native_call(
        &mut self,
        target: Operand,
        args: &[Operand],
        a: &NativeSignature,
        closure: Option<Operand>,
    ) -> Operand {
        let address = |b: &mut Self, name: &str, v: Operand| {
            let v = b.coerce(v, Type::Ref);
            b.emit_call_with_check(
                Instruction::CallRuntime {
                    name: name.to_string(),
                    args: vec![(v, Type::Ref)],
                    ret_ty: Type::I64,
                },
                Type::I64,
            )
        };
        // `Handle`: the cells of the passed objects live in a scope opened
        // only around the call (the VM's local handles). The conversions
        // that may throw come before opening it, and the return is converted
        // after closing it: no exceptional exit leaves cells
        // behind. Creating a cell does not throw, so the observable order of the
        // conversions of the other arguments is kept.
        let with_handles = std::iter::once(&a.ret)
            .chain(a.params.iter())
            .any(|t| matches!(t, NativeType::Prim(CType::Handle)));
        let mut natives = Vec::with_capacity(a.params.len());
        for (v, t) in args.iter().cloned().zip(a.params.iter()) {
            let x = match t {
                NativeType::Prim(CType::Handle) => self.coerce(v, Type::Ref),
                NativeType::Prim(CType::Ptr) => address(self, "dartforge_ffi_pointer_address", v),
                NativeType::Composite(_) => address(self, "dartforge_ffi_compound_address", v),
                NativeType::Prim(tc) => self.coerce(v, tc.hir_type()),
            };
            natives.push((x, t.clone()));
        }
        let returned_struct = match (&a.ret, a.ret_class) {
            (NativeType::Composite(_), Some(c)) => {
                let new = self.emit_call_with_check(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_compound_new".to_string(),
                        args: vec![(
                            Operand::Constant(Constant::Int(self.ctx.id_rti(c))),
                            Type::I64,
                        )],
                        ret_ty: Type::Ref,
                    },
                    Type::Ref,
                );
                let dest = address(self, "dartforge_ffi_compound_address", new.clone());
                Some((new, dest))
            }
            (NativeType::Composite(_), None) => unreachable!("returned struct without a class"),
            _ => None,
        };
        let scope = with_handles.then(|| {
            self.emit(
                Instruction::CallRuntime {
                    name: "dartforge_ffi_handles_open".to_string(),
                    args: Vec::new(),
                    ret_ty: Type::I64,
                },
                Type::I64,
            )
        });
        for (x, t) in &mut natives {
            if matches!(t, NativeType::Prim(CType::Handle)) {
                let obj = std::mem::replace(x, Operand::Constant(Constant::Null));
                *x = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_handle_new".to_string(),
                        args: vec![(obj, Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
            }
        }
        // After the call: the handles are released, and what the native code called
        // may have left the isolate (`Isolate.exit` in a callback), which runs
        // nothing more of the caller.
        let close = |b: &mut Self| {
            if let Some(e) = scope.clone() {
                b.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_ffi_handles_close".to_string(),
                        args: vec![(e, Type::I64)],
                        ret_ty: Type::Void,
                    },
                    Type::Void,
                );
            }
            b.check_exception();
        };
        if let Some((new, dest)) = returned_struct {
            self.emit(
                Instruction::CompositeNativeCall {
                    target,
                    args: natives,
                    ret: a.ret.clone(),
                    dest: Some(dest),
                    variadic_flag: a.variadic_flag,
                },
                Type::Void,
            );
            close(self);
            return new;
        }
        let NativeType::Prim(ret) = a.ret else {
            unreachable!("compound return handled above")
        };
        let r = if a.variadic_flag.is_none()
            && natives
                .iter()
                .all(|(_, t)| matches!(t, NativeType::Prim(_)))
        {
            let prims = natives
                .into_iter()
                .map(|(x, t)| match t {
                    NativeType::Prim(tc) => (x, tc),
                    NativeType::Composite(_) => unreachable!(),
                })
                .collect();
            self.emit(
                Instruction::NativeCall {
                    target,
                    args: prims,
                    ret,
                },
                ret.hir_type(),
            )
        } else {
            self.emit(
                Instruction::CompositeNativeCall {
                    target,
                    args: natives,
                    ret: a.ret.clone(),
                    dest: None,
                    variadic_flag: a.variadic_flag,
                },
                ret.hir_type(),
            )
        };
        // The object of a returned `Handle` is read before the scope releases
        // the cells, in the same call that closes it.
        if ret == CType::Handle {
            let e = scope.expect("Handle return opens the scope");
            return self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_ffi_handles_close_with_object".to_string(),
                    args: vec![(e, Type::I64), (r, Type::I64)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            );
        }
        close(self);
        let trampoline = closure.is_some();
        match (ret, closure) {
            (CType::Void, _) => Operand::Constant(Constant::Null),
            (CType::Ptr, Some(clo)) => self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_ffi_return_pointer".to_string(),
                    args: vec![(r, Type::I64), (clo, Type::Ref)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            ),
            (CType::Ptr, None) => self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_ffi_pointer_new".to_string(),
                    args: vec![(r, Type::I64)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            ),
            // The trampoline returns `Ref`; an `@Native`, the raw value
            // (the caller coerces it to the Dart return, without a box).
            _ if trampoline => self.coerce(r, Type::Ref),
            _ => r,
        }
    }
}
