use super::super::cfg::STEPS;
use super::*;

fn v(n: u32) -> Operand {
    Operand::Val(ValueId(n))
}

fn int(n: i64) -> Operand {
    Operand::Constant(Constant::Int(n))
}

fn extern_call(name: &str, args: Vec<(Operand, Type)>, ret_ty: Type) -> Instruction {
    let name = name.into();
    Instruction::CallRuntime { name, args, ret_ty }
}

/// `f(x, y)`: calls `may`, asks for its exception, and gives `x` or what `may` returned,
/// through a `phi`.
///
/// ```text
/// b0: v2 = may(x); v3 = pending; v4 = v3 != 0; v4 ? b1 : b2
/// b1: return null
/// b2: y ? b3 : b4
/// b3: -> b4
/// b4: v5 = phi [b2: v2] [b3: x]; return v5
/// ```
fn sample() -> Module {
    let call = Instruction::CallStatic {
        symbol: "may".into(),
        args: vec![v(0)],
        ret_ty: Type::Ref,
    };
    let pending = extern_call("dartforge_exception_pending", vec![], Type::I8);
    let phi = Instruction::Phi {
        incoming: vec![(BlockId(2), v(2)), (BlockId(3), v(0))],
        ty: Type::Ref,
    };
    let branch = |cond, t, e| Terminator::CondBranch {
        cond,
        then_block: BlockId(t),
        else_block: BlockId(e),
    };
    let block = |id, instructions, terminator| BasicBlock {
        id: BlockId(id),
        instructions,
        terminator,
    };
    let function = |symbol: &str, params, blocks| Function {
        symbol: symbol.into(),
        name: symbol.into(),
        debug_info: None,
        params,
        return_ty: Type::Ref,
        blocks,
    };
    let f = function(
        "f",
        vec![
            (ValueId(0), "x".into(), Type::Ref),
            (ValueId(1), "y".into(), Type::I1),
        ],
        vec![
            block(
                0,
                vec![
                    (ValueId(2), call, Type::Ref),
                    (ValueId(3), pending, Type::I8),
                    (
                        ValueId(4),
                        Instruction::ICmp(ICmpOp::Ne, v(3), int(0)),
                        Type::I1,
                    ),
                ],
                branch(v(4), 1, 2),
            ),
            block(
                1,
                vec![],
                Terminator::Return(Some(Operand::Constant(Constant::Null))),
            ),
            block(2, vec![], branch(v(1), 3, 4)),
            block(3, vec![], Terminator::Branch(BlockId(4))),
            block(
                4,
                vec![(ValueId(5), phi, Type::Ref)],
                Terminator::Return(Some(v(5))),
            ),
        ],
    );
    // `may` throws: it calls what no module here defines.
    let unknown = Instruction::CallStatic {
        symbol: "unknown".into(),
        args: vec![v(0)],
        ret_ty: Type::Ref,
    };
    let may = function(
        "may",
        vec![(ValueId(0), "x".into(), Type::Ref)],
        vec![block(
            0,
            vec![(ValueId(1), unknown, Type::Ref)],
            Terminator::Return(Some(v(1))),
        )],
    );
    Module {
        functions: vec![f, may],
        ..Default::default()
    }
}

/// The message of the panic of `run`; empty if there is none.
fn caught(run: impl FnOnce()) -> String {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(()) => String::new(),
        Err(problem) => *problem.downcast::<String>().unwrap(),
    }
}

/// What the check says of a pass that does `change` to `f`; empty if nothing.
fn after(entries: Entries, change: impl FnOnce(&mut Function)) -> String {
    let mut module = sample();
    let watch = Watch::new(&module, "the test");
    let mut f = module.functions.remove(0);
    let name = ("planted", entries);
    caught(|| pass(Some(&watch), &mut f, name, &HashSet::new(), change))
}

fn planted(change: impl FnOnce(&mut Function)) -> String {
    after(Entries::All, change)
}

fn incoming(f: &mut Function) -> &mut Vec<(BlockId, Operand)> {
    match &mut f.blocks[4].instructions[0].1 {
        Instruction::Phi { incoming, .. } => incoming,
        _ => unreachable!(),
    }
}

#[test]
fn a_pass_that_changes_nothing_is_right() {
    assert_eq!(planted(|_| {}), "");
}

#[test]
fn each_planted_defect_names_its_pass() {
    let defects: [(&str, fn(&mut Function)); 12] = [
        ("repeated v2", |f| {
            f.blocks[0].instructions[1].0 = ValueId(2)
        }),
        ("repeated b3", |f| f.blocks[1].id = BlockId(3)),
        ("missing v9", |f| {
            f.blocks[4].terminator = Terminator::Return(Some(v(9)))
        }),
        // `v5` is only defined where the two ways meet.
        ("v5 does not dominate use in b1", |f| {
            f.blocks[1].terminator = Terminator::Return(Some(v(5)))
        }),
        ("v3 does not dominate use in b0", |f| {
            f.blocks[0].instructions.swap(1, 2)
        }),
        ("b3 points to absent b9", |f| {
            f.blocks[3].terminator = Terminator::Branch(BlockId(9))
        }),
        ("does not cover the predecessors", |f| {
            incoming(f).truncate(1)
        }),
        ("invalid Phi entry from b1 to b4", |f| {
            incoming(f).push((BlockId(1), v(0)))
        }),
        ("invalid Phi entry from b2 to b4", |f| {
            incoming(f).push((BlockId(2), v(2)))
        }),
        ("after an ordinary instruction", |f| {
            f.blocks[4].instructions.insert(
                0,
                (ValueId(6), Instruction::Const(Constant::Int(1)), Type::I64),
            )
        }),
        ("b3 branches to the entry", |f| {
            incoming(f).truncate(1);
            f.blocks[3].terminator = Terminator::Branch(BlockId(0))
        }),
        ("two edges from b2 to the Phi of b4", |f| {
            incoming(f).truncate(1);
            f.blocks.remove(3);
            f.blocks[2].terminator = Terminator::CondBranch {
                cond: v(1),
                then_block: BlockId(4),
                else_block: BlockId(4),
            }
        }),
    ];
    for (problem, change) in defects {
        let message = planted(change);
        assert!(message.contains(problem), "{problem}: {message}");
        assert!(
            message.starts_with("compiler bug after planted: f: "),
            "{message}"
        );
    }
}

/// A reference that became a number, and the opposite. The misfits that the lowering gave
/// are not defects.
#[test]
fn a_value_that_changes_its_representation_is_found() {
    // The result of the call, in the record and in the place that gets it.
    let message = planted(|f| f.blocks[0].instructions[0].2 = Type::I64);
    assert!(
        message.contains("the result wants no reference"),
        "{message}"
    );
    // A number in a `phi` of references.
    let message = planted(|f| incoming(f)[1].1 = int(7));
    assert!(message.contains("operand 0 wants a reference"), "{message}");
    // A `phi` that becomes one of numbers and keeps its entries.
    let message = planted(|f| {
        let (_, inst, ty) = &mut f.blocks[4].instructions[0];
        if let Instruction::Phi { ty, .. } = inst {
            *ty = Type::I64;
        }
        *ty = Type::I64;
        f.blocks[4].terminator = Terminator::Return(Some(v(0)));
    });
    assert!(
        message.contains("operand 0 wants no reference"),
        "{message}"
    );
    // The argument of a function that takes a reference.
    let message = planted(|f| {
        if let Instruction::CallStatic { args, .. } = &mut f.blocks[0].instructions[0].1 {
            args[0] = v(1);
        }
    });
    assert!(message.contains("operand 0 wants a reference"), "{message}");
    // `return` of a number.
    let message = planted(|f| f.blocks[1].terminator = Terminator::Return(Some(int(0))));
    assert!(message.contains("a return wants a reference"), "{message}");

    // The word of a reference, as the lowering passes it to the runtime: right where it
    // was, and a defect in another instruction.
    let bits = |id| {
        let args = vec![(v(0), Type::I64)];
        let call = extern_call("dartforge_keeps_bits", args, Type::Void);
        (ValueId(id), call, Type::Void)
    };
    let mut module = sample();
    let calls = &mut module.functions[0].blocks[3].instructions;
    calls.extend([bits(6), bits(7)]);
    if let Instruction::CallRuntime { args, .. } = &mut calls[1].1 {
        args[0].0 = int(1);
    }
    let watch = Watch::new(&module, "the test");
    let name = ("planted", Entries::All);
    let f = &mut module.functions[0];
    pass(Some(&watch), f, name, &HashSet::new(), |f| {
        f.blocks[2].instructions.push(bits(8));
    });
    assert!(planted(|f| f.blocks[3].instructions.push(bits(6))).contains("wants no reference"));
    let message = caught(|| {
        pass(Some(&watch), f, name, &HashSet::new(), |f| {
            f.blocks[3].instructions[1] = bits(7);
        });
    });
    assert!(message.contains("wants no reference"), "{message}");

    // The value of a field, whose place says nothing.
    let mut module = sample();
    let store = Instruction::SetField {
        object: v(0),
        index: 0,
        value: v(0),
    };
    let f = &mut module.functions[0];
    f.blocks[3]
        .instructions
        .push((ValueId(6), store, Type::Void));
    let watch = Watch::new(&module, "the test");
    let f = &mut module.functions[0];
    let message = caught(|| {
        pass(Some(&watch), f, name, &HashSet::new(), |f| {
            if let Instruction::SetField { value, .. } = &mut f.blocks[3].instructions[0].1 {
                *value = int(7);
            }
        });
    });
    assert!(message.contains("value 0 was a reference"), "{message}");
}

#[test]
fn an_exception_check_may_not_vanish() {
    let gone = "its exception check is gone";
    // The whole check, and only the read, with the branch decided.
    let message = planted(|f| {
        f.blocks[0].instructions.truncate(1);
        f.blocks[0].terminator = Terminator::Branch(BlockId(2));
    });
    assert!(message.contains(gone), "{message}");
    let message = planted(|f| {
        f.blocks[0].instructions.remove(1);
        f.blocks[0].instructions[1].1 = Instruction::Const(Constant::Bool(false));
    });
    assert!(message.contains(gone), "{message}");
    // The branch of the check, with its ways exchanged.
    let message = planted(|f| {
        if let Terminator::CondBranch {
            then_block,
            else_block,
            ..
        } = &mut f.blocks[0].terminator
        {
            std::mem::swap(then_block, else_block);
        }
    });
    assert!(message.contains("goes to another block"), "{message}");
    // Something between the call and the check.
    let message = planted(|f| {
        let load = Instruction::Const(Constant::Int(1));
        f.blocks[0]
            .instructions
            .insert(1, (ValueId(6), load, Type::I64));
    });
    assert!(message.contains(gone), "{message}");
    // The check in the next block answers for the call; the end of the function does not,
    // even where the handler was only a `return`.
    let message = planted(|f| {
        let rest = f.blocks[0].instructions.split_off(1);
        let terminator =
            std::mem::replace(&mut f.blocks[0].terminator, Terminator::Branch(BlockId(5)));
        let id = BlockId(5);
        f.blocks.push(BasicBlock {
            id,
            instructions: rest,
            terminator,
        });
    });
    assert_eq!(message, "");
    let message = planted(|f| {
        f.blocks[0].instructions.truncate(1);
        f.blocks[0].terminator = Terminator::Return(Some(v(2)));
        f.blocks.truncate(1);
    });
    assert!(message.contains(gone), "{message}");
}

/// A call to a function that does not throw loses its check; if a pass makes that
/// function throw, it answers for it.
#[test]
fn a_function_that_throws_again_is_found() {
    let mut module = sample();
    // `may` does not throw.
    module.functions[1].blocks[0].instructions.clear();
    module.functions[1].blocks[0].terminator = Terminator::Return(Some(v(0)));
    let watch = Watch::new(&module, "the test");
    let quiet = HashSet::from(["may".to_string()]);
    let name = ("planted", Entries::All);
    pass(Some(&watch), &mut module.functions[0], name, &quiet, |f| {
        super::super::simplify::dead_checks(f, &quiet);
        super::super::constant_args::fold(f);
    });
    assert!(!format!("{:?}", module.functions[0].blocks).contains("pending"));
    let throws = |f: &mut Function| f.blocks[0].terminator = Terminator::Throw(v(0));
    let may = &mut module.functions[1];
    let problem = caught(|| pass(Some(&watch), may, name, &quiet, throws));
    assert!(problem.contains("its callers do not ask"), "{problem}");
}

/// A call that changes of kind in a pass (a selector that becomes a direct call) is still
/// the same call.
#[test]
fn a_call_of_another_kind_keeps_its_check() {
    let other = |f: &mut Function| {
        if let Instruction::CallStatic { symbol, .. } = &mut f.blocks[0].instructions[0].1 {
            *symbol = "may$specialized".into();
        }
    };
    assert_eq!(planted(other), "");
    let message = planted(|f| {
        other(f);
        f.blocks[0].instructions.truncate(1);
        f.blocks[0].terminator = Terminator::Branch(BlockId(2));
    });
    assert!(message.contains("its exception check is gone"), "{message}");
}

#[test]
fn a_copy_keeps_the_checks_of_the_original() {
    // `f` with the body of `may` in place of the call, and with `spoil` done to it.
    let copied = |spoil: fn(&mut Function), module: Module| {
        let mut module = module;
        let watch = Watch::new(&module, "the test");
        let none = HashSet::new();
        let copies = HashMap::from([("may".to_string(), (module.functions[1].clone(), true))]);
        let bodies = watch.bodies(&copies, &none);
        let f = &mut module.functions[0];
        caught(|| {
            let run = |f: &mut Function| {
                let (from, mut to) = (HashMap::new(), HashMap::new());
                assert!(super::super::inline::inlining_with_origins(
                    f, &copies, &from, &mut to
                ));
                spoil(f);
                vec![(ValueId(2), "may".to_string())]
            };
            inlining(Some((&watch, &bodies)), f, &none, run);
        })
    };
    // The call inside `may` ends its function; in the copy, the check that came after
    // the call to `may` answers for it.
    assert_eq!(copied(|_| {}, sample()), "");
    let without = |f: &mut Function| {
        for b in &mut f.blocks {
            for (_, inst, _) in b.instructions.iter_mut().filter(|(_, i, _)| is_check(i)) {
                *inst = Instruction::Const(Constant::Int(0));
            }
        }
    };
    let problem = copied(without, sample());
    assert!(
        problem.contains("a copy without an exception check"),
        "{problem}"
    );
    // Nobody answered for the call that was copied: nobody has to for what it ends with.
    let mut module = sample();
    let f = &mut module.functions[0];
    f.blocks[0].instructions.remove(1);
    f.blocks[0].instructions[1].1 = Instruction::Const(Constant::Bool(false));
    assert_eq!(copied(|_| {}, module), "");
}

/// A copy takes the numbers after the largest one that is left, which may be that of a call
/// that an earlier copy replaced: it is another instruction.
#[test]
fn the_number_of_a_replaced_call_may_come_back() {
    let call = |symbol: &str| Instruction::CallStatic {
        symbol: symbol.into(),
        args: vec![v(0)],
        ret_ty: Type::Ref,
    };
    let mut module = sample();
    let f = &mut module.functions[0];
    f.blocks[0].instructions[0].1 = call("unknown");
    // `b3` calls `same`, which gives back its argument, and `may`, which now hands the
    // word of a reference to the runtime.
    let calls = [(ValueId(9), call("same")), (ValueId(8), call("may"))];
    let calls = calls.map(|(v, inst)| (v, inst, Type::Ref));
    f.blocks[3].instructions.extend(calls);
    let mut same = module.functions[1].clone();
    same.symbol = "same".into();
    same.blocks[0].instructions.clear();
    same.blocks[0].terminator = Terminator::Return(Some(v(0)));
    let bits = extern_call("dartforge_keeps_bits", vec![(v(0), Type::I64)], Type::I64);
    let body = &mut module.functions[1].blocks[0].instructions;
    body.insert(0, (ValueId(2), bits, Type::I64));
    module.functions.push(same);
    let watch = Watch::new(&module, "the test");
    let none = HashSet::new();
    let copies: HashMap<String, (Function, bool)> = (module.functions[1..].iter())
        .map(|f| (f.symbol.clone(), (f.clone(), f.symbol == "may")))
        .collect();
    let bodies = watch.bodies(&copies, &none);
    let f = &mut module.functions[0];
    let message = caught(|| {
        let replaced = inlining(Some((&watch, &bodies)), f, &none, |f| {
            super::super::inline::inlining_with_metadata(
                f,
                &copies,
                &HashMap::new(),
                &mut HashMap::new(),
                &HashMap::new(),
                &mut HashMap::new(),
                &HashMap::new(),
            )
        });
        let expected = [(9, "same"), (8, "may")].map(|(v, s)| (ValueId(v), s.to_string()));
        assert_eq!(replaced, expected);
    });
    assert_eq!(message, "");
    let mut all = f.blocks.iter().flat_map(|b| &b.instructions);
    let (_, back, _) = all.find(|(v, _, _)| *v == ValueId(9)).unwrap();
    assert!(
        matches!(back, Instruction::CallRuntime { name, .. } if name == "dartforge_keeps_bits"),
        "{back:?}"
    );
}

/// Without a `phi` of one entry, its value goes straight to the place that read it: a word
/// that the lowering gave to a `phi` of references is no defect of the cleanup.
#[test]
fn a_misfit_goes_through_a_phi() {
    let misfit = |entry: Operand| {
        let mut module = sample();
        let f = &mut module.functions[0];
        // `b4` only comes from `b3`.
        f.blocks[2].terminator = Terminator::Branch(BlockId(3));
        incoming(f).remove(0);
        incoming(f)[0].1 = entry;
        module
    };
    let clean = |mut module: Module, change: fn(&mut Function)| {
        let watch = Watch::new(&module, "the test");
        let name = ("planted", Entries::All);
        let f = &mut module.functions[0];
        caught(|| pass(Some(&watch), f, name, &HashSet::new(), change))
    };
    let join = |f: &mut Function| assert!(super::super::simplify::join_blocks(f));
    assert_eq!(clean(misfit(int(7)), join), "");
    // Another word is a defect, and so is the same one if the `phi` had a reference.
    let other = |f: &mut Function| {
        assert!(super::super::simplify::join_blocks(f));
        let last = f.blocks.iter_mut().find(|b| {
            matches!(
                b.terminator,
                Terminator::Return(Some(Operand::Constant(Constant::Int(_))))
            )
        });
        last.unwrap().terminator = Terminator::Return(Some(int(8)));
    };
    assert!(clean(misfit(int(7)), other).contains("a return wants a reference"));
    let planted = |f: &mut Function| f.blocks[4].terminator = Terminator::Return(Some(int(7)));
    assert!(clean(misfit(v(0)), planted).contains("a return wants a reference"));
    // The `phi` is still there: the word did not go through it.
    assert!(clean(misfit(int(7)), planted).contains("a return wants a reference"));
}

/// The end of a statement inside a `try` asks for the exception twice in a row, and the
/// second answer is the one that the branch tests.
#[test]
fn a_check_that_asks_twice() {
    let run = |change: fn(&mut Function)| {
        let mut module = sample();
        let first = extern_call("dartforge_exception_pending", vec![], Type::I8);
        let check = &mut module.functions[0].blocks[0].instructions;
        check.insert(1, (ValueId(6), first, Type::I8));
        let watch = Watch::new(&module, "the test");
        let name = ("planted", Entries::All);
        let f = &mut module.functions[0];
        caught(|| pass(Some(&watch), f, name, &HashSet::new(), change))
    };
    // The cleanup takes the first one away.
    let first = |f: &mut Function| {
        f.blocks[0].instructions.remove(1);
    };
    assert_eq!(run(first), "");
    let exchanged = |f: &mut Function| {
        if let Terminator::CondBranch {
            then_block,
            else_block,
            ..
        } = &mut f.blocks[0].terminator
        {
            std::mem::swap(then_block, else_block);
        }
    };
    assert!(run(exchanged).contains("goes to another block"));
    let gone = |f: &mut Function| {
        f.blocks[0].instructions.truncate(2);
        f.blocks[0].terminator = Terminator::Branch(BlockId(2));
    };
    assert!(run(gone).contains("goes to another block"));
}

/// `mem2reg` gives no entry for a predecessor that no path reaches; the cleanup takes
/// that block away. A use there needs no dominance, only a definition.
#[test]
fn a_block_that_no_path_reaches() {
    let dead = |f: &mut Function| {
        f.blocks.push(BasicBlock {
            id: BlockId(5),
            instructions: vec![(ValueId(6), Instruction::Neg(v(3)), Type::I64)],
            terminator: Terminator::Branch(BlockId(4)),
        })
    };
    assert!(planted(dead).contains("does not cover the predecessors"));
    assert_eq!(after(Entries::Reached, dead), "");
    // Only for that block: the entry of one that a path reaches must be there, and the
    // next cleanup answers for all.
    let live = |f: &mut Function| {
        dead(f);
        incoming(f).pop();
    };
    assert!(after(Entries::Reached, live).contains("does not cover the predecessors"));
    let cleaned = |f: &mut Function| {
        dead(f);
        super::super::clear(f, &HashSet::new());
    };
    assert_eq!(planted(cleaned), "");
    let whole = |f: &mut Function| {
        dead(f);
        // `v5` is defined after this block, and nothing orders the two.
        incoming(f).push((BlockId(5), v(5)));
    };
    assert_eq!(planted(whole), "");
    let missing = |f: &mut Function| {
        dead(f);
        f.blocks[5].instructions[0].1 = Instruction::Neg(v(9));
    };
    assert!(after(Entries::Reached, missing).contains("missing v9"));
}

/// `mem2reg` gives a vector read where no path reaches the value `null`, and the box
/// after it wants no reference. The program runs, and the cleanup takes both away.
#[test]
fn what_no_path_reaches_may_have_any_value() {
    let null = || Operand::Constant(Constant::Null);
    let boxed = || Instruction::Box {
        op: null(),
        from: Type::V4F32,
    };
    let dead = |f: &mut Function| {
        f.blocks.push(BasicBlock {
            id: BlockId(5),
            instructions: vec![(ValueId(6), boxed(), Type::Ref)],
            terminator: Terminator::Throw(v(6)),
        })
    };
    assert_eq!(planted(dead), "");
    // The same in a block that a path reaches is a defect.
    let live = |f: &mut Function| {
        let new = (ValueId(6), boxed(), Type::Ref);
        f.blocks[3].instructions.push(new);
    };
    assert!(planted(live).contains("operand 0 wants no reference"));
    // And so is an entry of a `phi`, unless it comes from there.
    let entry = |f: &mut Function, from: u32| {
        f.blocks[4].instructions.insert(
            0,
            (
                ValueId(7),
                Instruction::Phi {
                    incoming: [2, 3, 5]
                        .map(|b| match b == from {
                            true => (BlockId(b), null()),
                            false => (BlockId(b), int(0)),
                        })
                        .to_vec(),
                    ty: Type::I64,
                },
                Type::I64,
            ),
        );
    };
    let from = |from: u32| {
        planted(|f| {
            f.blocks.push(BasicBlock {
                id: BlockId(5),
                instructions: vec![],
                terminator: Terminator::Branch(BlockId(4)),
            });
            incoming(f).push((BlockId(5), v(0)));
            entry(f, from);
        })
    };
    assert_eq!(from(5), "");
    assert!(from(3).contains("operand 0 wants no reference"));
    // A function that does not throw may keep a throw that no path reaches.
    let mut module = sample();
    let watch = Watch::new(&module, "the test");
    let quiet = HashSet::from(["f".to_string(), "may".to_string()]);
    let f = &mut module.functions[0];
    assert_eq!(
        caught(|| pass(Some(&watch), f, ("planted", Entries::All), &quiet, dead)),
        ""
    );
}

/// The walk of the dominator tree answers as its definition, and its cost is the size of
/// the function.
#[test]
fn a_long_function_is_checked_once() {
    let chain = |count: u32| {
        let mut module = sample();
        let f = &mut module.functions[0];
        f.blocks = (0..count)
            .map(|k| BasicBlock {
                id: BlockId(k),
                instructions: vec![(ValueId(k + 2), Instruction::Neg(v(k.max(1) + 1)), Type::I64)],
                terminator: match k + 1 < count {
                    true => Terminator::Branch(BlockId(k + 1)),
                    false => Terminator::Return(Some(v(0))),
                },
            })
            .collect();
        f.blocks[0].instructions[0].1 = Instruction::Const(Constant::Int(1));
        STEPS.set(0);
        structure(&module.functions[0], Entries::All).unwrap();
        STEPS.get()
    };
    let (small, large) = (chain(1_000), chain(4_000));
    assert!(large < small * 6, "{small} {large}");
}
