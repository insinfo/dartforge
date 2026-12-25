//! The string natives done inline (P1, docs/NATIVO-ESPACO-UNIFICADO.md
//! §3.5, §3.8 and §4.3): the reads and writes the VM does as intrinsics.
//!
//! Every `String` is a `_OneByteString`/`_TwoByteString` block of the object
//! space: the length, the code units and the hash are at fixed offsets from the
//! handle, and the generated code reads them through the `@df.string_*` helpers
//! (`llvm/ir_strings.rs`, `alwaysinline`), without a runtime call:
//!
//! * `length` (`String_getLength`) → `@df.string_len`;
//! * `codeUnitAt` → `@df.string_len` and `@df.string_code_unit` with the bounds
//!   test; out of range, the native (`DartForge_string_codeUnitAt`), which throws
//!   the VM's `RangeError`;
//! * `allocateOneByteString`/`allocateTwoByteString` → `@df.string_allocate`;
//! * `writeIntoOneByteString`/`writeIntoTwoByteString` → `@df.string_write`;
//! * `hashCode` (`String_getHashCode`) → `@df.string_hash`;
//! * `==` (`DartForge_string_equals_object`, `DartForge_string_equals`) →
//!   `@df.string_equals_object`/`@df.string_equals`;
//! * `copyStringUnits` of the text buffers (`DartForge_string_copy_units`) →
//!   `@df.string_write_units`;
//! * the copy of a one-byte string into a `Uint8List`
//!   (`DartForge_typed_set_from_string`, the header writer of `dart:_http`) →
//!   `@df.typed_write_from_string`.
//!
//! The block does not move and the code units of a published string do not change, so
//! there is no cache per read point: LLVM merges repeated loads and hoists them
//! out of loops.

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_runtime::heap::LARGE_REQUEST_WORDS;

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The external string member done inline, or `None` (the usual
    /// call). `member` is `Class.name` (or just the name, in a top-level function) and
    /// `native` the name of the native, if any.
    pub(super) fn inline_string(
        &mut self,
        member: &str,
        native: Option<&str>,
        this: Option<&Operand>,
        args: &[Operand],
    ) -> Option<Operand> {
        match (member, native, this) {
            ("_StringBase.codeUnitAt", None, Some(s)) if args.len() == 1 && self.is_ref(s) => {
                let i = self.coerce(args[0].clone(), Type::I64);
                Some(self.inline_unit(s.clone(), i))
            }
            (_, Some("String_charAt"), Some(s))
                if args.len() == 1 && self.is_ref(s) && !self.ctx.arc_memory =>
            {
                let i = self.coerce(args[0].clone(), Type::I64);
                Some(self.inline_char_at(s.clone(), i))
            }
            (_, Some("String_getLength"), Some(s)) if args.is_empty() && self.is_ref(s) => {
                Some(self.helper("df.string_len", vec![(s.clone(), Type::Ref)], Type::I64))
            }
            (_, Some("String_getHashCode"), Some(s)) if args.is_empty() && self.is_ref(s) => {
                Some(self.helper("df.string_hash", vec![(s.clone(), Type::Ref)], Type::I64))
            }
            (
                _,
                Some(n @ ("Internal_allocateOneByteString" | "Internal_allocateTwoByteString")),
                None,
            ) if args.len() == 1 => {
                let len = self.coerce(args[0].clone(), Type::I64);
                let two = n == "Internal_allocateTwoByteString";
                self.check_string_room(len.clone(), two);
                let two = Operand::Constant(Constant::Bool(two));
                Some(self.helper(
                    "df.string_allocate",
                    vec![(len, Type::I64), (two, Type::I1)],
                    Type::Ref,
                ))
            }
            (
                _,
                Some("Internal_writeIntoOneByteString" | "Internal_writeIntoTwoByteString"),
                None,
            ) if args.len() == 3 => {
                let s = self.coerce(args[0].clone(), Type::Ref);
                let i = self.coerce(args[1].clone(), Type::I64);
                let u = self.coerce(args[2].clone(), Type::I64);
                self.helper(
                    "df.string_write",
                    vec![(s, Type::Ref), (i, Type::I64), (u, Type::I64)],
                    Type::Void,
                );
                Some(Operand::Constant(Constant::Null))
            }
            (_, Some("DartForge_string_copy_units"), None) if args.len() == 5 => {
                let target = self.coerce(args[0].clone(), Type::Ref);
                let at = self.coerce(args[1].clone(), Type::I64);
                let source = self.coerce(args[2].clone(), Type::Ref);
                let from = self.coerce(args[3].clone(), Type::I64);
                let count = self.coerce(args[4].clone(), Type::I64);
                Some(self.helper(
                    "df.string_write_units",
                    vec![
                        (target, Type::Ref),
                        (at, Type::I64),
                        (source, Type::Ref),
                        (from, Type::I64),
                        (count, Type::I64),
                    ],
                    Type::I1,
                ))
            }
            (_, Some("DartForge_typed_set_from_string"), None) if args.len() == 4 => {
                let target = self.coerce(args[0].clone(), Type::Ref);
                let at = self.coerce(args[1].clone(), Type::I64);
                let source = self.coerce(args[2].clone(), Type::Ref);
                let count = self.coerce(args[3].clone(), Type::I64);
                Some(self.helper(
                    "df.typed_write_from_string",
                    vec![
                        (target, Type::Ref),
                        (at, Type::I64),
                        (source, Type::Ref),
                        (count, Type::I64),
                    ],
                    Type::I1,
                ))
            }
            (
                _,
                Some(n @ ("DartForge_string_equals_object" | "DartForge_string_equals")),
                Some(s),
            ) if args.len() == 1 && self.is_ref(s) => {
                let other = self.coerce(args[0].clone(), Type::Ref);
                let name = if n == "DartForge_string_equals" {
                    "df.string_equals"
                } else {
                    "df.string_equals_object"
                };
                Some(self.helper(
                    name,
                    vec![(s.clone(), Type::Ref), (other, Type::Ref)],
                    Type::I1,
                ))
            }
            _ => None,
        }
    }

    /// A string of [`LARGE_REQUEST_WORDS`] or more may not fit the heap: the
    /// runtime throws `OutOfMemoryError` before `@df.string_allocate`, which does
    /// not throw (and whose size in bytes would overflow).
    fn check_string_room(&mut self, len: Operand, two: bool) {
        let large = LARGE_REQUEST_WORDS as i64 * if two { 4 } else { 8 };
        // A negative length (a product that overflowed) is as large as it gets.
        let small = self.emit(
            Instruction::ICmp(
                ICmpOp::Ult,
                len.clone(),
                Operand::Constant(Constant::Int(large)),
            ),
            Type::I1,
        );
        let b_large = self.new_block();
        let b_ok = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: small,
            then_block: b_ok,
            else_block: b_large,
        });
        self.set_block(b_large);
        self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_string_check_room".to_string(),
                args: vec![
                    (len, Type::I64),
                    (Operand::Constant(Constant::Int(i64::from(two))), Type::I64),
                ],
                ret_ty: Type::Void,
            },
            Type::Void,
        );
        if !self.is_terminated() {
            self.terminate(Terminator::Branch(b_ok));
        }
        self.set_block(b_ok);
    }

    /// The operand is a `Ref` (the receiver of a string native always is; another
    /// representation falls back to the usual call).
    fn is_ref(&self, op: &Operand) -> bool {
        self.operand_type(op) == Type::Ref
    }

    /// The call to a `@df.string_*` helper: it does not throw (the effects are in
    /// `llvm/ir_strings.rs`, `HELPER_EFFECTS`), so there is no exception
    /// check.
    fn helper(&mut self, name: &str, args: Vec<(Operand, Type)>, ret: Type) -> Operand {
        self.emit(
            Instruction::CallRuntime {
                name: name.to_string(),
                args,
                ret_ty: ret,
            },
            ret,
        )
    }

    /// `s[i]` (`String_charAt`): for a Latin-1 unit at `0 <= i < length`, the
    /// canonical one-character string from the thread context
    /// (`@df.string_one_char`), as the VM's intrinsic returns the predefined
    /// symbol. The native answers the rest — the first request of each unit,
    /// which fills the context's entry, a unit above 255 (a new string) and an
    /// index out of range (the `RangeError`). Only in tracing memory: under ARC the
    /// result of a helper has no ownership contract.
    fn inline_char_at(&mut self, s: Operand, i: Operand) -> Operand {
        let n = self.helper("df.string_len", vec![(s.clone(), Type::Ref)], Type::I64);
        let inside = self.emit(Instruction::ICmp(ICmpOp::Ult, i.clone(), n), Type::I1);
        let unit = self.new_block();
        let table = self.new_block();
        let found = self.new_block();
        let slow = self.new_block();
        let end = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: inside,
            then_block: unit,
            else_block: slow,
        });

        self.set_block(unit);
        let u = self.helper(
            "df.string_code_unit",
            vec![(s.clone(), Type::Ref), (i.clone(), Type::I64)],
            Type::I64,
        );
        let latin = self.emit(
            Instruction::ICmp(
                ICmpOp::Ult,
                u.clone(),
                Operand::Constant(Constant::Int(256)),
            ),
            Type::I1,
        );
        self.terminate(Terminator::CondBranch {
            cond: latin,
            then_block: table,
            else_block: slow,
        });

        self.set_block(table);
        let c = self.helper("df.string_one_char", vec![(u, Type::I64)], Type::Ref);
        let cached = self.emit(
            Instruction::ICmp(ICmpOp::Ne, c.clone(), Operand::Constant(Constant::Null)),
            Type::I1,
        );
        self.terminate(Terminator::CondBranch {
            cond: cached,
            then_block: found,
            else_block: slow,
        });

        self.set_block(found);
        self.terminate(Terminator::Branch(end));

        self.set_block(slow);
        let r = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: crate::natives::symbol("String_charAt"),
                args: vec![(s, Type::Ref), (i, Type::I64)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
        let slow_end = self.current_block;
        self.terminate(Terminator::Branch(end));
        self.set_block(end);
        self.emit(
            Instruction::Phi {
                incoming: vec![(found, c), (slow_end, r)],
                ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// `s.codeUnitAt(i)`: the code unit read inline when `0 <= i < length`; out of
    /// range, the native, which throws.
    fn inline_unit(&mut self, s: Operand, i: Operand) -> Operand {
        let n = self.helper("df.string_len", vec![(s.clone(), Type::Ref)], Type::I64);
        let inside = self.emit(Instruction::ICmp(ICmpOp::Ult, i.clone(), n), Type::I1);
        let fast = self.new_block();
        let slow = self.new_block();
        let end = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: inside,
            then_block: fast,
            else_block: slow,
        });

        self.set_block(fast);
        let u = self.helper(
            "df.string_code_unit",
            vec![(s.clone(), Type::Ref), (i.clone(), Type::I64)],
            Type::I64,
        );
        let fast_end = self.current_block;
        self.terminate(Terminator::Branch(end));

        self.set_block(slow);
        let r = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: crate::natives::symbol("DartForge_string_codeUnitAt"),
                args: vec![(s, Type::Ref), (i, Type::I64)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let slow_end = self.current_block;
        self.terminate(Terminator::Branch(end));
        self.set_block(end);
        self.emit(
            Instruction::Phi {
                incoming: vec![(fast_end, u), (slow_end, r)],
                ty: Type::I64,
            },
            Type::I64,
        )
    }
}
