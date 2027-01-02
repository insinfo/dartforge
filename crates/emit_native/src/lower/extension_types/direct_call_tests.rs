//! An extension type that implements a class is not a class below it: the calls of
//! the class stay direct in the whole program.

use super::*;

const PROGRAM: &str = "
class Base {
  double sum = 0;
  double get x => sum;
  set x(double v) { sum += v; }
  double twice(double v) => v * 2;
}

double members(Base b) {
  b.x = 1.5;
  return b.twice(b.x);
}

int text(String s, int i) => s.codeUnitAt(i);

int number(int a, int b) => a.compareTo(b);

void main() {
  print(members(Base()));
  print(text('abc', 1) + number(1, 2));
}
";

const VIEWS: &str = "
extension type OverBase(Base b) implements Base {}
extension type Name(String s) implements String {}
extension type Id(int i) implements int {}
";

/// The selectors called in each function of `names`.
fn selectors(source: &str, names: &[&str]) -> Vec<Vec<String>> {
    let directory = tempfile::tempdir().unwrap();
    let entry = directory.path().join("main.dart");
    std::fs::write(&entry, source).unwrap();
    let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
    let mut interner = dartforge_intern::Interner::new();
    let (program, diagnostics) =
        dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let mut table = dartforge_types::TypeTable::new();
    let core = dartforge_types::CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
    let libraries: Vec<_> = program
        .libraries
        .iter()
        .enumerate()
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
    names
        .iter()
        .map(|name| {
            let function = module.functions.iter().find(|f| f.name == *name).unwrap();
            function
                .blocks
                .iter()
                .flat_map(|b| &b.instructions)
                .filter_map(|(_, i, _)| match i {
                    Instruction::CallSelector { selector, .. } => Some(selector.clone()),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

#[test]
fn an_extension_type_does_not_open_the_class_that_it_implements() {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(|| {
            let names = ["members", "text", "number"];
            let direct = vec![Vec::<String>::new(); names.len()];
            assert_eq!(selectors(PROGRAM, &names), direct);
            assert_eq!(selectors(&format!("{PROGRAM}{VIEWS}"), &names), direct);
        })
        .unwrap()
        .join()
        .unwrap();
}
