//! The objects that the code of an earlier generation makes.
//!
//! The size of an object and the fields of its mixins are of the class as the program has
//! it now, and so is the constructor that fills them. In a session that gets edits the
//! creation is therefore a function of the class, which each generation defines again, and
//! not a part of the code around `C(…)`.
//!
//! The code then calls its constructor, whose last body stays where it was when the
//! constructor leaves the program or does not serve the call any more. That body writes
//! the fields that the class had, so the function makes no object for it: the creation
//! throws a `NoSuchMethodError`.

use super::fn_builder::FnBuilder;
use super::reload_functions;
use crate::context::Context;
use crate::hir::*;
use dartforge_elements::model::{ClassId, ClassKind, FunctionKind};
use std::collections::HashMap;

/// The function that makes the objects of `cid`, before the constructor: it takes the type
/// of the object, or 0 for a class without type parameters, and the constructor
/// (`reload_functions::symbol_number` of its entry). `None` where no edit can change the class, and for the values of
/// an enum, which only their own getters make.
///
/// Also an abstract class has one: the code of an earlier generation makes objects of it
/// if it was not abstract then.
pub(super) fn maker(ctx: &Context, cid: ClassId) -> Option<String> {
    let class = ctx.program.class(cid);
    (ctx.open_text
        && !ctx.program.library(class.library).is_sdk
        && class.decl.is_some()
        && ctx.library_in_module(class.library)
        && !super::members::is_mixin(ctx, cid)
        && !super::enums::is_enum(ctx, cid)
        && !ctx.is_extension_type(cid))
    .then(|| {
        format!(
            "df.{}.{}$new",
            crate::context::escape_str(&ctx.library_name(class.library)),
            crate::context::escape_str(ctx.symbol_name(class.name))
        )
    })
}

/// The class whose constructor makes the objects of `cid`: a named mixin application
/// forwards those of its superclass (`FnBuilder::forwarded_constructor`).
fn constructed(ctx: &Context, cid: ClassId) -> ClassId {
    let mut c = cid;
    loop {
        let class = ctx.program.class(c);
        if class.kind != ClassKind::MixinApplication || !class.constructors.is_empty() {
            return c;
        }
        let Some(above) = class.supertype_class else {
            return c;
        };
        c = above;
    }
}

/// A function of [`maker`] without its start, which looks for the constructor.
pub(super) struct Maker<'a, 'c> {
    b: FnBuilder<'a, 'c>,
    /// The class that declares the constructors, and the name of the one that it makes.
    of: ClassId,
    name: String,
    constructor: ValueId,
    /// The block that makes the object.
    make: BlockId,
}

/// The functions of [`maker`], for [`finish`].
pub(super) fn lower<'a, 'c>(ctx: &'c Context<'a>) -> Vec<Maker<'a, 'c>> {
    let mut makers = Vec::new();
    if !ctx.open_text {
        return makers;
    }
    for i in 0..ctx.program.classes.len() {
        let cid = ClassId(i as u32);
        let Some(symbol) = maker(ctx, cid) else {
            continue;
        };
        let Some(unit) = super::sdk_source::unit_of(ctx, cid) else {
            continue;
        };
        let name = ctx.symbol_name(ctx.program.class(cid).name).to_string();
        let mut b = FnBuilder::new(ctx, unit, symbol.clone(), name.clone(), Type::Ref);
        let rti = Operand::Val(b.add_param_rti("rti".to_string()));
        let constructor = b.add_param("constructor".to_string(), Type::I64);
        if ctx.arc_memory {
            b.dart_scalar_parameters
                .entry(symbol.clone())
                .or_default()
                .insert(constructor);
            b.dart_ref_returns.insert(symbol);
        }
        let of = constructed(ctx, cid);
        let start = b.current_block;
        let make = b.new_block();
        b.set_block(make);
        b.make_object(cid, of, rti);
        b.set_block(start);
        makers.push(Maker {
            b,
            of,
            name,
            constructor,
            make,
        });
    }
    makers
}

/// Completes `makers`, when the entries of the constructors are known.
pub(super) fn finish(ctx: &Context, module: &mut Module, makers: Vec<Maker>) {
    if makers.is_empty() {
        return;
    }
    let mut constructors: HashMap<ClassId, Vec<usize>> = HashMap::new();
    for (fid, f) in ctx.program.functions.iter().enumerate() {
        let constructor = matches!(
            f.kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        );
        if let Some(class) = f.class.filter(|_| constructor && !f.factory) {
            constructors.entry(class).or_default().push(fid);
        }
    }
    let shapes = reload_functions::function_shapes(ctx);
    for maker in makers {
        let Maker {
            mut b,
            of,
            name,
            constructor,
            make,
        } = maker;
        let known = constructors.get(&of).map_or(&[][..], Vec::as_slice);
        let symbols = (known.iter()).flat_map(|f| {
            let shapes = shapes.get(f).map_or(&[][..], Vec::as_slice);
            reload_functions::constructor_symbols(ctx, *f, shapes)
        });
        for symbol in symbols {
            let key = reload_functions::symbol_number(&symbol);
            let next = b.new_block();
            let cond = b.emit(
                Instruction::ICmp(ICmpOp::Eq, Operand::Val(constructor), key),
                Type::I1,
            );
            b.terminate(Terminator::CondBranch {
                cond,
                then_block: make,
                else_block: next,
            });
            b.set_block(next);
        }
        let none = b.throw_nsm(&name);
        b.terminate(Terminator::Return(Some(none)));
        b.finish(module);
    }
}

impl FnBuilder<'_, '_> {
    /// Returns an object of `cid` for a constructor of the class `of`.
    fn make_object(&mut self, cid: ClassId, of: ClassId, rti: Operand) {
        let obj = self.new_object(cid);
        if self.generic_class(cid) {
            let (typed, made) = (self.new_block(), self.new_block());
            let zero = Operand::Constant(Constant::Int(0));
            let cond = self.emit(Instruction::ICmp(ICmpOp::Ne, rti.clone(), zero), Type::I1);
            self.terminate(Terminator::CondBranch {
                cond,
                then_block: typed,
                else_block: made,
            });
            self.set_block(typed);
            self.define_rti(obj.clone(), rti);
            self.terminate(Terminator::Branch(made));
            self.set_block(made);
        }
        if of != cid {
            self.initialize_application_mixins(obj.clone(), cid, of);
        }
        if !self.is_terminated() {
            self.terminate(Terminator::Return(Some(obj)));
        }
    }
}
