//! The conversion of whole functions over the real SDK against the Kernel of the
//! CFE: `kernel/order.txt` is what `kernel/dump.dart` writes for
//! `kernel/order.dart`, compiled by the `dart2js` of the SDK 3.14.5.

#[allow(dead_code)]
mod common;

use dartforge_elements::model::{
    ClassId, FunctionElementId, FunctionKind, FunctionRef, UnitId, VariableId,
};
use dartforge_frontend::ast;
use dartforge_js_ir::dump::Dumper;
use dartforge_js_ir::lower::{Facts, Input, Refusal, lower_field, lower_function};
use dartforge_js_ir::verify::verify;

struct NoFacts;

impl Facts for NoFacts {
    fn condition(&self, _: UnitId, _: ast::ExprId) -> Option<bool> {
        None
    }
    fn asserts(&self) -> bool {
        true
    }
    fn mixed_in(&self, _: ClassId) -> bool {
        false
    }
}

const PROGRAM: &str = include_str!("kernel/order.dart");
const KERNEL: &str = include_str!("kernel/order.txt");

#[test]
fn is_the_kernel_of_the_front_end() {
    let Some(mut w) = common::world(PROGRAM) else {
        return;
    };
    let entry = w.program.entry.unwrap();
    let (bodies, _) = dartforge_types::infer_library_bodies_with_locals(
        &w.program,
        &w.interner,
        &mut w.table,
        &w.core,
        &mut w.outline,
        &[entry],
    );
    let input = Input {
        program: &w.program,
        interner: &w.interner,
        table: &w.table,
        core: &w.core,
        outline: &w.outline,
        bodies: &bodies,
        facts: &NoFacts,
    };
    let text = |name: &str, body| match body {
        Err(Refusal(reason)) => format!("REFUSED {reason}"),
        Ok(body) => {
            assert_eq!(verify(&body), Ok(()), "{name}");
            Dumper::new(&body, &w.program, &w.interner).member_text()
        }
    };
    let class = |c: Option<ClassId>| match c {
        Some(c) => format!("{}.", w.interner.resolve(w.program.class(c).name)),
        None => String::new(),
    };
    let mut ours = std::collections::HashMap::new();
    for (i, f) in w.program.functions.iter().enumerate() {
        let constructor = match f.node {
            _ if f.library != entry => continue,
            FunctionRef::Function { .. } => false,
            FunctionRef::Constructor { .. } => !f.factory,
            FunctionRef::None if f.kind == FunctionKind::SyntheticConstructor => true,
            FunctionRef::None => continue,
        };
        let mut name = class(f.class);
        if constructor {
            name = format!("new {name}");
        }
        name += match w.interner.resolve(f.name) {
            "" => "new",
            n => n,
        };
        if f.kind == FunctionKind::Setter {
            name += "=";
        }
        let body = lower_function(input, FunctionElementId(i as u32));
        let text = text(&name, body);
        ours.insert(name, text);
    }
    for (i, v) in w.program.variables.iter().enumerate() {
        if v.library == entry {
            let name = format!("field {}{}", class(v.class), w.interner.resolve(v.name));
            let body = lower_field(input, VariableId(i as u32));
            let text = text(&name, body);
            ours.insert(name, text);
        }
    }
    let mut different = 0;
    for line in KERNEL.lines() {
        let (name, kernel) = line.split_once('\t').unwrap();
        let ours = ours.get(name).map_or("MISSING", |t| &**t);
        // What is not converted yet, and the constructors that the elements do
        // not have.
        let known = [
            ("new Point3.new", "REFUSED inherited default value"),
            ("Pair.other", "REFUSED annotation without type"),
            ("new Applied.new", "MISSING"),
            ("new Shape.new", "MISSING"),
        ];
        if ours != kernel && ours != "REFUSED extension member" && !known.contains(&(name, ours)) {
            different += 1;
            println!("{name}\n  kernel {kernel}\n  ours   {ours}");
        }
    }
    assert_eq!(different, 0);
}
