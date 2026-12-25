//! `ByteData` inline: `getInt8` … `setFloat64` with the byte order written in
//! the call (`Endian.little`, `Endian.big`, `Endian.host` or nothing, which is
//! `big`), and `lengthInBytes`.
//!
//! No class outside the SDK extends or implements `ByteData`: the value is a
//! `_ByteDataView` or its unmodifiable subclass, whose length in bytes and
//! address are where those of a typed list are (`typed_items.rs`), invariant
//! while the view lives. An access is the test `0 <= offset` and `offset + size
//! <= length`, and the load or the write, unaligned. When the test fails, and on
//! a write to an unmodifiable view (whose length reads as 0), the member of the
//! SDK runs and throws the error of the VM.
//!
//! Without this, each access went through the dispatch by class and a call into
//! the SDK, which read the byte order through a lazy static: nine times the time
//! of the Dart AOT in a loop of `getInt32`.
//!
//! Every target is little-endian. On WebAssembly a `ByteData` may be dart2wasm's
//! JavaScript-backed one, and the dispatch stays.

use super::fn_builder::FnBuilder;
use super::members::Evaluated;
use super::sdk_source::AccessKind;
use super::typed_items::Indexable;
use crate::hir::*;
use dartforge_frontend::ast::{Ast, ExprId, ExprKind};
use dartforge_types::resolved::Resolved;
use dartforge_types::table::Type as T;

fn int(n: i64) -> Operand {
    Operand::Constant(Constant::Int(n))
}

/// The C type of the element in the name of an accessor, after `get` or `set`.
fn element(name: &str) -> Option<CType> {
    Some(match name {
        "Int8" => CType::I8,
        "Uint8" => CType::U8,
        "Int16" => CType::I16,
        "Uint16" => CType::U16,
        "Int32" => CType::I32,
        "Uint32" => CType::U32,
        "Int64" => CType::I64,
        "Uint64" => CType::U64,
        "Float32" => CType::F32,
        "Float64" => CType::F64,
        _ => return None,
    })
}

/// The integer with the bytes of `t`, without sign.
fn unsigned(t: CType) -> CType {
    match t.c_size() {
        1 => CType::U8,
        2 => CType::U16,
        4 => CType::U32,
        _ => CType::I64,
    }
}

impl FnBuilder<'_, '_> {
    /// The name of the class of `dart:typed_data` that is the static type,
    /// non-nullable, of `e`.
    fn typed_data_class(&self, e: ExprId) -> Option<&str> {
        let T::Interface {
            class,
            nullable: false,
            ..
        } = self.ctx.table.get(self.ctx.get_type(self.unit_id, e)?)
        else {
            return None;
        };
        let class = self.ctx.program.classes.get(class.0 as usize)?;
        (self.ctx.program.library(class.library).uri == "dart:typed_data")
            .then(|| self.ctx.symbol_name(class.name))
    }

    /// Whether `e` is `Endian.little` (or `host`) or `Endian.big`, read from the
    /// class: `None` for any other expression.
    fn swaps_bytes(&self, ast: &Ast, e: ExprId) -> Option<bool> {
        let ExprKind::Property { name, .. } = &ast.expr(e).kind else {
            return None;
        };
        let Some(Resolved::Member { class, .. }) = self.ctx.get_resolved(self.unit_id, e) else {
            return None;
        };
        let class = self.ctx.program.classes.get(class.0 as usize)?;
        if self.ctx.symbol_name(class.name) != "Endian"
            || self.ctx.program.library(class.library).uri != "dart:typed_data"
        {
            return None;
        }
        match self.ctx.symbol_name(name.sym) {
            "little" | "host" => Some(false),
            "big" => Some(true),
            _ => None,
        }
    }

    /// `d.getX(offset[, order])` or `d.setX(offset, value[, order])` of a
    /// `ByteData`, or `None` (the usual call).
    pub(super) fn byte_data_access(&mut self, ast: &Ast, e: ExprId) -> Option<Operand> {
        let ExprKind::Call { target, arguments } = &ast.expr(e).kind else {
            return None;
        };
        let ExprKind::Property {
            target: view,
            name,
            null_aware: false,
        } = &ast.expr(*target).kind
        else {
            return None;
        };
        let member = self.ctx.symbol_name(name.sym);
        let (writes, ty) = match member.strip_prefix("get") {
            Some(t) => (false, element(t)?),
            None => (true, element(member.strip_prefix("set")?)?),
        };
        let member = member.to_string();
        let values = 1 + usize::from(writes);
        let args: Vec<ExprId> = arguments.args.iter().map(|a| a.value).collect();
        let orders = values + usize::from(ty.c_size() > 1);
        if crate::target::is_wasm()
            || !(values..=orders).contains(&args.len())
            || arguments.args.iter().any(|a| a.name.is_some())
            || !arguments.type_args.is_empty()
            || self.typed_data_class(*view) != Some("ByteData")
        {
            return None;
        }
        let order = args.get(values).copied();
        let swaps = match order {
            Some(o) => self.swaps_bytes(ast, o)?,
            None => ty.c_size() > 1,
        };
        let repr = ty.hir_type();
        let class_of = |x: ExprId| match self.ctx.table.get(self.ctx.get_type(self.unit_id, x)?) {
            T::Interface {
                class,
                nullable: false,
                ..
            } => Some(*class),
            _ => None,
        };
        let core = &self.ctx.core;
        let value_class = if repr == Type::F64 {
            core.double_class
        } else {
            core.int_class
        };
        if core.int_class.is_none()
            || class_of(args[0]) != core.int_class
            || writes && class_of(args[1]) != value_class
        {
            return None;
        }

        // The order of Dart: the view, then the arguments. That of the bytes is
        // a constant, read only when the SDK needs it.
        let mut read = Vec::with_capacity(3);
        let expressions = [(*view, Type::Ref), (args[0], Type::I64)];
        let value = writes.then(|| (args[1], repr));
        for (k, (x, t)) in expressions.into_iter().chain(value).enumerate() {
            let v = if k == 0 {
                self.lower_target(ast, x)
            } else {
                self.lower_expr(ast, x)
            };
            if self.is_terminated() {
                return Some(Operand::Constant(Constant::Null));
            }
            read.push(self.coerce(v, t));
        }
        let view = read[0].clone();
        let offset = read[1].clone();

        let length = if writes {
            let unmodifiable = dartforge_runtime::layout::cid::UNMODIFIABLE_BYTE_DATA_VIEW;
            let args = vec![
                (view.clone(), Type::Ref),
                (int(i64::from(unmodifiable)), Type::I64),
            ];
            self.typed_helper("df.typed_len_writable", args, Type::I64)
        } else {
            self.typed_helper("df.typed_len", vec![(view.clone(), Type::Ref)], Type::I64)
        };
        let fits = self.new_block();
        let fast = self.new_block();
        let slow = self.new_block();
        let join = self.new_block();
        let inside = Instruction::ICmp(ICmpOp::Ult, offset.clone(), length.clone());
        let inside = self.emit(inside, Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: inside,
            then_block: fits,
            else_block: slow,
        });
        self.set_block(fits);
        // `offset` is below the length: the sum does not overflow.
        let size = int(ty.c_size() as i64);
        let end = self.emit(Instruction::Add(offset.clone(), size), Type::I64);
        let whole = self.emit(Instruction::ICmp(ICmpOp::Sle, end, length), Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: whole,
            then_block: fast,
            else_block: slow,
        });

        self.set_block(fast);
        let data = self.typed_helper("df.typed_data", vec![(view.clone(), Type::Ref)], Type::I64);
        let address = self.emit(Instruction::Add(data, offset.clone()), Type::I64);
        let loaded = match read.get(2) {
            Some(value) => {
                let (ty, value) = if swaps {
                    (unsigned(ty), self.to_swapped_bytes(value.clone(), ty))
                } else {
                    (ty, value.clone())
                };
                let write = Instruction::NativeWrite {
                    address,
                    index: int(0),
                    ty,
                    value,
                };
                self.emit(write, Type::Void);
                None
            }
            None => {
                let stored = if swaps { unsigned(ty) } else { ty };
                let load = Instruction::NativeLoad {
                    address,
                    index: int(0),
                    ty: stored,
                };
                let v = self.emit(load, stored.hir_type());
                Some(if swaps {
                    self.of_swapped_bytes(v, ty)
                } else {
                    v
                })
            }
        };
        let fast_end = self.current_block;
        self.terminate(Terminator::Branch(join));

        self.set_block(slow);
        let mut evaluated: Vec<Evaluated> = read[1..].iter().map(|v| (None, v.clone())).collect();
        if let Some(o) = order {
            evaluated.push((None, self.lower_expr(ast, o)));
        }
        let thrown = self.call_by_name(view, AccessKind::Call, &member, &evaluated);
        let returned = (!self.is_terminated()).then(|| {
            let v = match loaded {
                Some(_) => self.coerce(thrown, repr),
                None => thrown,
            };
            let end = self.current_block;
            self.terminate(Terminator::Branch(join));
            (end, v)
        });
        self.set_block(join);
        let Some(v) = loaded else {
            return Some(Operand::Constant(Constant::Null));
        };
        Some(match returned {
            Some(slow) => {
                let incoming = vec![(fast_end, v), slow];
                self.emit(Instruction::Phi { incoming, ty: repr }, repr)
            }
            None => v,
        })
    }

    /// `l.lengthInBytes` of a `ByteData`, or of a typed list, whose value is
    /// `list`; `None` for another receiver.
    pub(super) fn length_in_bytes(&mut self, receiver: ExprId, list: &Operand) -> Option<Operand> {
        if crate::target::is_wasm() {
            return None;
        }
        let size = match self.indexable(self.ctx.get_type(self.unit_id, receiver)) {
            Some(Indexable::Typed(l)) => l.element.c_size() as i64,
            Some(Indexable::Simd { .. }) => 16,
            Some(Indexable::Core { .. }) => return None,
            None if self.typed_data_class(receiver) == Some("ByteData") => 1,
            None => return None,
        };
        let list = self.coerce(list.clone(), Type::Ref);
        let n = self.typed_helper("df.typed_len", vec![(list, Type::Ref)], Type::I64);
        Some(if size == 1 {
            n
        } else {
            self.emit(Instruction::Mul(n, int(size)), Type::I64)
        })
    }

    /// The bits of `value`, of type `ty`, with the bytes in the other order.
    fn to_swapped_bytes(&mut self, value: Operand, ty: CType) -> Operand {
        let bits = match ty {
            CType::F32 => self.typed_helper("df.f32_bits", vec![(value, Type::F64)], Type::I64),
            CType::F64 => {
                let to = Type::I64;
                self.emit(Instruction::Bitcast { op: value, to }, to)
            }
            _ => value,
        };
        self.swap_bytes(bits, ty.c_size() as u32)
    }

    /// The value of type `ty` whose bytes, in the other order, are `bits`.
    fn of_swapped_bytes(&mut self, bits: Operand, ty: CType) -> Operand {
        let size = ty.c_size() as u32;
        let bits = self.swap_bytes(bits, size);
        match ty {
            CType::F32 => self.typed_helper("df.f32_of_bits", vec![(bits, Type::I64)], Type::F64),
            CType::F64 => {
                let to = Type::F64;
                self.emit(Instruction::Bitcast { op: bits, to }, to)
            }
            CType::I16 | CType::I32 => {
                let unused = int(i64::from(64 - 8 * size));
                let high = self.emit(Instruction::Shl(bits, unused.clone()), Type::I64);
                self.emit(Instruction::AShr(high, unused), Type::I64)
            }
            _ => bits,
        }
    }

    /// The low `size` bytes of `v` in the other order, the rest 0; LLVM makes one
    /// instruction of it.
    fn swap_bytes(&mut self, v: Operand, size: u32) -> Operand {
        let mut v = v;
        let mut half = 8 * size / 2;
        while half >= 8 {
            // The low half of each group of `2 * half` bits.
            let mut low = 0i64;
            for group in (0..8 * size).step_by(2 * half as usize) {
                low |= ((1i64 << half) - 1) << group;
            }
            let shift = int(i64::from(half));
            let down = self.emit(Instruction::LShr(v.clone(), shift.clone()), Type::I64);
            let down = self.emit(Instruction::And(down, int(low)), Type::I64);
            let up = self.emit(Instruction::And(v, int(low)), Type::I64);
            let up = self.emit(Instruction::Shl(up, shift), Type::I64);
            v = self.emit(Instruction::Or(down, up), Type::I64);
            half /= 2;
        }
        v
    }
}
