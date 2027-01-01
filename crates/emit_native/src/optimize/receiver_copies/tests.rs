use super::*;

const THIS: Operand = Operand::Val(ValueId(0));

fn block(
    id: u32,
    instructions: Vec<(u32, Instruction, Type)>,
    terminator: Terminator,
) -> BasicBlock {
    BasicBlock {
        id: BlockId(id),
        instructions: instructions
            .into_iter()
            .map(|(v, i, t)| (ValueId(v), i, t))
            .collect(),
        terminator,
    }
}

fn function(symbol: &str, blocks: Vec<BasicBlock>) -> Function {
    Function {
        symbol: symbol.into(),
        name: symbol.into(),
        debug_info: None,
        params: vec![(ValueId(0), "this".into(), Type::Ref)],
        return_ty: Type::I64,
        blocks,
    }
}

fn question(v: u32) -> (u32, Instruction, Type) {
    let ask = Instruction::CallRuntime {
        name: "dartforge_value_class".into(),
        args: vec![(THIS, Type::Ref)],
        ret_ty: Type::I64,
    };
    (v, ask, Type::I64)
}

fn call(v: u32, symbol: &str, receiver: Operand) -> (u32, Instruction, Type) {
    let call = Instruction::CallStatic {
        symbol: symbol.into(),
        args: vec![receiver],
        ret_ty: Type::I64,
    };
    (v, call, Type::I64)
}

fn give(n: i64) -> Terminator {
    Terminator::Return(Some(Operand::Constant(Constant::Int(n))))
}

/// `x`: 1 for the classes 200 and 201, 2 for 202, 3 for the others.
fn field() -> Function {
    let switch = Terminator::Switch {
        val: Operand::Val(ValueId(1)),
        default: BlockId(3),
        cases: vec![(200, BlockId(1)), (201, BlockId(1)), (202, BlockId(2))],
    };
    function(
        "x",
        vec![
            block(0, vec![question(1)], switch),
            block(1, vec![], give(1)),
            block(2, vec![], give(2)),
            block(3, vec![], give(3)),
        ],
    )
}

fn passes_on(symbol: &str, to: &str, receiver: Operand) -> Function {
    function(
        symbol,
        vec![block(
            0,
            vec![call(1, to, receiver)],
            Terminator::Return(Some(Operand::Val(ValueId(1)))),
        )],
    )
}

fn module(functions: Vec<Function>, tables: &[(u32, &str)]) -> Module {
    let mut m = Module::new();
    m.arc_fixed_ancestry = true;
    m.functions = functions;
    m.method_tables = tables
        .iter()
        .map(|(class, entry)| {
            (
                *class,
                format!("t{class}"),
                vec![("g:x".into(), entry.to_string())],
            )
        })
        .collect();
    m
}

fn entry(m: &Module, class: u32) -> &str {
    let table = m.method_tables.iter().find(|(c, ..)| *c == class).unwrap();
    &table.2[0].1
}

fn body<'a>(m: &'a Module, symbol: &str) -> &'a Function {
    m.functions.iter().find(|f| f.symbol == symbol).unwrap()
}

fn callee(f: &Function) -> &str {
    f.blocks
        .iter()
        .flat_map(|b| &b.instructions)
        .find_map(|(_, i, _)| match i {
            Instruction::CallStatic { symbol, .. } => Some(symbol.as_str()),
            _ => None,
        })
        .unwrap()
}

const ALL: [(u32, &str); 4] = [(200, "e"), (201, "e"), (202, "e"), (203, "e")];

#[test]
fn an_entry_and_its_callees_keep_the_arm_of_the_class() {
    let mut m = module(vec![field(), passes_on("e", "x", THIS)], &ALL);
    assert_eq!(rewrite(&mut m), 6);
    // 200 and 201 answer alike and share the copies.
    assert_eq!(entry(&m, 200), "e$of200");
    assert_eq!(entry(&m, 201), "e$of200");
    assert_eq!(entry(&m, 202), "e$of202");
    assert_eq!(entry(&m, 203), "e$of203");
    for (class, value) in [(200, 1), (202, 2), (203, 3)] {
        let x = callee(body(&m, &format!("e$of{class}")));
        assert_eq!(x, format!("x$of{class}"));
        let x = body(&m, x);
        assert!(
            x.blocks
                .iter()
                .all(|b| !matches!(b.terminator, Terminator::Switch { .. }))
        );
        let returned: Vec<_> = x
            .blocks
            .iter()
            .filter_map(|b| match &b.terminator {
                Terminator::Return(r) => r.clone(),
                _ => None,
            })
            .collect();
        assert_eq!(returned, [Operand::Constant(Constant::Int(value))]);
    }
    // The original stays whole for the other callers.
    assert_eq!(body(&m, "x").blocks.len(), 4);
    assert_eq!(callee(body(&m, "e")), "x");
}

#[test]
fn another_receiver_keeps_the_original() {
    // `e(this) => x(null)`: what `x` receives is not the receiver of the entry.
    let other = Operand::Constant(Constant::Null);
    let mut m = module(vec![field(), passes_on("e", "x", other)], &ALL);
    assert_eq!(rewrite(&mut m), 0);
    assert_eq!(entry(&m, 200), "e");
}

#[test]
fn a_class_used_as_a_number_is_not_shared() {
    let mut x = field();
    x.blocks[1].terminator = Terminator::Return(Some(Operand::Val(ValueId(1))));
    let mut m = module(vec![x], &[(200, "x"), (201, "x")]);
    assert_eq!(rewrite(&mut m), 2);
    assert_ne!(entry(&m, 200), entry(&m, 201));
}

#[test]
fn recursion_through_the_receiver_stays_in_the_copy() {
    let mut x = field();
    x.blocks[1] = block(
        1,
        vec![call(2, "x", THIS)],
        Terminator::Return(Some(Operand::Val(ValueId(2)))),
    );
    let mut m = module(vec![x], &[(200, "x"), (202, "x")]);
    assert_eq!(rewrite(&mut m), 2);
    assert_eq!(callee(body(&m, "x$of200")), "x$of200");
}

#[test]
fn what_has_no_proof_is_refused() {
    let build = || module(vec![field(), passes_on("e", "x", THIS)], &ALL);
    // A reload may add a class or change a body.
    let mut m = build();
    m.arc_fixed_ancestry = false;
    assert_eq!(rewrite(&mut m), 0);
    // A class of the runtime: its value may not be an object with a header.
    let mut m = module(vec![field()], &[(5, "x")]);
    assert_eq!(rewrite(&mut m), 0);
    // An entry of another module, and a symbol with two bodies.
    let mut m = module(vec![field()], &[(200, "elsewhere")]);
    assert_eq!(rewrite(&mut m), 0);
    let mut m = module(vec![field(), field()], &[(200, "x")]);
    assert_eq!(rewrite(&mut m), 0);
    // The declaration asks for one body.
    let mut m = module(vec![field()], &[(200, "x")]);
    m.inline_policies.insert("x".into(), InlinePolicy::Never);
    assert_eq!(rewrite(&mut m), 0);
}

#[test]
fn too_many_different_copies_keep_the_original() {
    let classes: Vec<u32> = (200..200 + MOST_COPIES as u32 + 1).collect();
    let mut blocks = vec![block(
        0,
        vec![question(1)],
        Terminator::Switch {
            val: Operand::Val(ValueId(1)),
            default: BlockId(1),
            cases: classes
                .iter()
                .map(|c| (i64::from(*c), BlockId(*c)))
                .collect(),
        },
    )];
    blocks.push(block(1, vec![], give(0)));
    blocks.extend(
        classes
            .iter()
            .map(|c| block(*c, vec![], give(i64::from(*c)))),
    );
    let tables: Vec<_> = classes.iter().map(|c| (*c, "x")).collect();
    let mut m = module(vec![function("x", blocks)], &tables);
    assert_eq!(rewrite(&mut m), 0);
    m.method_tables.pop();
    assert_eq!(rewrite(&mut m), MOST_COPIES);
}

/// The stack marks go by symbol (`stack_need`): a copy of a function that needs too
/// much stack to be called without a check needs it too.
#[test]
fn a_copy_of_a_function_that_needs_much_stack_is_marked() {
    let sums = |first: u32, count: u32| -> Vec<(u32, Instruction, Type)> {
        (first..first + count)
            .map(|v| {
                let wide = Instruction::CallStatic {
                    symbol: "leaf".into(),
                    args: vec![Operand::Constant(Constant::Int(i64::from(v)))],
                    ret_ty: Type::I64,
                };
                (v, wide, Type::I64)
            })
            .collect()
    };
    let mut deep = field();
    deep.symbol = "deep".into();
    let mut calls = sums(10, 600);
    calls.push(call(5000, "below", THIS));
    let calls = calls.into_iter().map(|(v, i, t)| (ValueId(v), i, t));
    deep.blocks[0].instructions.extend(calls);
    let below = function("below", vec![block(0, sums(1, 2500), give(0))]);
    let mut leaf = function("leaf", vec![block(0, vec![], give(0))]);
    leaf.params[0].2 = Type::I64;
    let mut m = module(vec![deep, below, leaf], &[(200, "deep"), (202, "deep")]);
    crate::optimize::optimize(&mut m);
    for class in [200, 202] {
        let symbol = entry(&m, class);
        assert_ne!(symbol, "deep");
        assert!(m.checks_deep_stack.contains(symbol), "{symbol}");
    }
    assert!(!m.checks_deep_stack.contains("below"));
}
