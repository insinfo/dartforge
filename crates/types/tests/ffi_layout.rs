//! The layout annotations of `dart:ffi` by their constant value
//! (`phase_ffi::layout_annotations`), over the installed SDK; without it, the
//! tests are skipped.
use dartforge_elements::environment::{CompilationEnvironment, EnvironmentTarget};
use dartforge_elements::{load::load_lenient, sdk::SdkLayout};
use dartforge_intern::Interner;
use dartforge_types::phase_ffi::{LayoutAnnotations, layout_annotations};
use dartforge_types::{CoreTypes, TypeTable, infer_library_bodies_with_locals, resolve_outline};

/// What `source` declares, and the classes of the annotation values by name.
fn layout_of(source: &str) -> Option<(LayoutAnnotations, Vec<String>)> {
    let Some(lib) = SdkLayout::discover() else {
        eprintln!("SDK not available, skipping test.");
        return None;
    };
    let mut sdk = SdkLayout::load(&lib, "vm").unwrap();
    // As in a compilation: `fromEnvironment` has a value.
    CompilationEnvironment::new(EnvironmentTarget::NativeAot, &sdk, true, &[])
        .unwrap()
        .install(&mut sdk);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("main.dart");
    std::fs::write(&file, source).unwrap();
    let mut names = Interner::new();
    let (program, _) = load_lenient(&file, &sdk, None, &mut names);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &names);
    let (mut outline, _) = resolve_outline(&program, &names, &mut table, &core);
    let entry = program.entry.expect("the entry library");
    let (bodies, _) = infer_library_bodies_with_locals(
        &program,
        &names,
        &mut table,
        &core,
        &mut outline,
        &[entry],
    );
    let found = layout_annotations(
        &program,
        &names,
        &mut table,
        &core,
        &outline,
        &bodies,
        &[entry].into_iter().collect(),
        &[entry],
    );
    let mut classes: Vec<_> = found
        .values
        .values()
        .map(|v| names.resolve(program.class(v.class).name).to_string())
        .collect();
    classes.sort();
    Some((found, classes))
}

#[test]
fn a_dimension_is_any_constant_expression() {
    let source = "import 'dart:ffi'; import 'dart:ffi' as ffi;
        const wide = bool.fromEnvironment('wide', defaultValue: true);
        const three = Array<Uint8>(3); const word = Uint16(); const list = [2, 3];
        typedef DWORD = Uint32;
        abstract final class Sizes { static const two = 1 << 1; }
        extension Five on int { static const five = 5; }
        @Packed(wide ? 2 : 4)
        final class S extends Struct {
          @Array(wide ? 4 : 8) external Array<Uint8> a;
          @ffi.Array('abc'.length + Five.five) external Array<Uint8> b;
          @three external Array<Uint8> c;
          @Array.multi([Sizes.two, ...list]) external Array<Array<Array<Uint8>>> d;
          @word external int e;
          @DWORD() external int f;
          @Array.variable(3) external Array<Array<Uint8>> g;
        }
        void main() {}";
    let Some((found, classes)) = layout_of(source) else {
        return;
    };
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let mut sizes: Vec<_> = found
        .values
        .values()
        .filter_map(|v| v.dimensions.clone())
        .collect();
    sizes.sort();
    assert_eq!(
        sizes,
        [
            (vec![0, 3], true),
            (vec![2, 2, 3], false),
            (vec![3], false),
            (vec![4], false),
            (vec![8], false),
        ]
    );
    assert_eq!(
        classes,
        [
            "Array", "Array", "Array", "Array", "Array", "Packed", "Uint16", "Uint32"
        ]
    );
    assert_eq!(found.values.values().find_map(|v| v.packing), Some(2));
}

#[test]
fn a_field_without_a_layout_is_refused() {
    let positive = "Array dimensions must be positive numbers.";
    let one_array = "Field 'a' must have exactly one 'Array' annotation.";
    let matches = "Field 'a' must have an 'Array' annotation that matches the dimensions.";
    let native = "Field 'a' requires exactly one annotation to declare its native type, which \
                  cannot be Void. dart:ffi Structs and Unions cannot have regular Dart fields.";
    let null = "Field 'a' cannot be nullable or have type 'Null', it must be `int`, `double`, \
                `Pointer`, or a subtype of `Struct` or `Union`.";
    for (field, expected) in [
        ("@Array(0) external Array<Uint8> a;", positive),
        ("@Array(-1) external Array<Uint8> a;", positive),
        ("external Array<Uint8> a;", one_array),
        ("@Array(1) @Array(2) external Array<Uint8> a;", one_array),
        ("@Array(2, 2) external Array<Uint8> a;", matches),
        ("@Array(2) external Array<Array<Uint8>> a;", matches),
        (
            "@Array.variable() external Array<Uint8> a; @Int8() external int b;",
            "Variable length 'Array's must only occur as the last field of Structs.",
        ),
        (
            "external int a;",
            "Field 'a' requires exactly one annotation to declare its native type, which cannot \
             be Void. dart:ffi Structs and Unions cannot have regular Dart fields.",
        ),
        ("@Array(0) external Array<Uint8> get a;", positive),
        (
            "@Array.variable() external Array<Uint8> get a; @Int8() external int get b;",
            "Variable length 'Array's must only occur as the last field of Structs.",
        ),
        (
            "external int get a; external set a(int v);",
            "Field 'a' requires exactly one annotation to declare its native type, which cannot \
             be Void. dart:ffi Structs and Unions cannot have regular Dart fields.",
        ),
        ("external String a;", native),
        ("external String get a;", native),
        ("external int? a;", null),
        ("external get a;", null),
        (
            "@Double() external int a;",
            "Expected type 'int' to be 'double', which is the Dart type corresponding to \
             'Double'.",
        ),
    ] {
        let source = format!(
            "import 'dart:ffi'; final class S extends Struct {{ {field} }} void main() {{}}"
        );
        let Some((found, _)) = layout_of(&source) else {
            return;
        };
        let [(_, span, message)] = &found.errors[..] else {
            panic!("{field}: {:?}", found.errors);
        };
        assert_eq!(message, expected, "{field}");
        assert_eq!(&source[span.start..span.end], "a", "{field}");
    }
}

#[test]
fn packing_counts_only_in_a_struct() {
    for (base, packing, refused) in [
        ("Struct", "@Packed(3)", true),
        ("Struct", "@Packed(16)", false),
        ("Struct", "@Packed(1) @Packed(2)", true),
        ("Union", "@Packed(3)", false),
    ] {
        let source = format!(
            "import 'dart:ffi'; {packing} final class S extends {base} {{ \
             @Int8() external int a; }} void main() {{}}"
        );
        let Some((found, _)) = layout_of(&source) else {
            return;
        };
        assert_eq!(
            !found.errors.is_empty(),
            refused,
            "{source}: {:?}",
            found.errors
        );
    }
}
