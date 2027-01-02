//! Who the receiver may be decides between the direct access, the choice by class and
//! the method table.

use super::*;

const SEALED: &str = "
sealed class Closed {
  double twice();
}
class C0 extends Closed {
  double twice() => 2;
}
class C1 extends Closed {
  double twice() => 3;
}
double method(Closed c) => c.twice();

void main() {
  for (final Closed c in [C0(), C1()]) {
    print(method(c));
  }
}
";

/// The calls by selector and the choices by class in function `name`.
fn accesses(module: &Module, name: &str) -> (usize, usize) {
    let function = module.functions.iter().find(|f| f.name == name).unwrap();
    let count = |test: &dyn Fn(&Instruction) -> bool| {
        (function.blocks.iter())
            .flat_map(|b| &b.instructions)
            .filter(|(_, i, _)| test(i))
            .count()
    };
    (
        count(&|i| matches!(i, Instruction::CallSelector { .. })),
        count(
            &|i| matches!(i, Instruction::CallRuntime { name, .. } if name == "dartforge_value_class"),
        ),
    )
}

fn check(program: &str, expected: &[(&str, (usize, usize))]) {
    let directory = tempfile::tempdir().unwrap();
    let entry = directory.path().join("main.dart");
    std::fs::write(&entry, program).unwrap();
    let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
    let mut interner = dartforge_intern::Interner::new();
    let (program, diagnostics) =
        dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let mut table = dartforge_types::TypeTable::new();
    let core = dartforge_types::CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
    let libraries: Vec<_> = (program.libraries.iter().enumerate())
        .filter(|(_, l)| !l.is_sdk)
        .map(|(i, _)| LibraryId(i as u32))
        .collect();
    let (bodies, _) = dartforge_types::infer_library_bodies_with_locals(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &libraries,
    );
    let context =
        Context::new(&program, &interner, &table, &core, &outline, &bodies).with_source_sdk();
    let module = crate::lower::lower_program(&context);
    assert!(module.errors.is_empty(), "{:?}", module.errors);
    for (name, expected) in expected {
        assert_eq!(accesses(&module, name), *expected, "{name}");
    }
}

#[test]
fn a_sealed_class_has_no_object_of_its_own() {
    with_a_large_stack(|| {
        for word in ["sealed", "abstract"] {
            let program = SEALED.replace("sealed", word);
            check(&program, &[("method", (0, 1))]);
        }
    });
}

fn with_a_large_stack(test: fn()) {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}
