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
    table.for_compile = true;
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

#[test]
fn a_native_annotation_is_any_constant() {
    // Of each `external` in order: the symbol that its annotation gives.
    let source = "import 'dart:ffi' as ffi;
        typedef Sig = ffi.Int32 Function(ffi.Int32);
        const start = 'a'; const ffi.Native<Sig>? absent = null;
        const one = ffi.Native<Sig>(symbol: '${start}bs');
        const two = bool.fromEnvironment('a') ? ffi.Native<Sig>(symbol: 'no') : (one);
        const three = absent ?? ffi.Native<Sig>(symbol: 'other');
        const Object four = ffi.Native<Sig>(symbol: 'cast');
        const five = four as ffi.Native<Sig>;
        @two external int f1(int x);
        @three external int f2(int x);
        @five external int f3(int x);
        const six = ffi.Native<Sig>(symbol: 'outer');
        class C {
          static const six = ffi.Native<Sig>(symbol: 'inner');
          @six external static int f4(int x);
          @ffi.Native<Sig>.new(symbol: null) external static int f5(int x);
          @ffi.Native<ffi.Int32>() external static int v;
        }
        void main() {}";
    let Some((found, _)) = layout_of(source) else {
        return;
    };
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let natives = found.values.iter();
    let natives = natives.filter_map(|(at, v)| Some((at.1, v.native.as_ref()?)));
    let natives: std::collections::BTreeMap<_, _> = natives.collect();
    let symbols: Vec<_> = natives.values().map(|n| n.symbol.as_deref()).collect();
    let expected = ["abs", "other", "cast", "inner"].map(Some);
    assert_eq!(symbols, [&expected[..], &[None, None]].concat());
}

#[test]
fn an_abi_mapping_has_the_constants_of_abi() {
    let source = "import 'dart:ffi'; const arm = Abi.linuxArm64;
        typedef Wide = Int64;
        @AbiSpecificIntegerMapping({arm: Int32(), Abi.linuxX64: Wide()})
        final class W extends AbiSpecificInteger { const W(); }
        void main() {}";
    let Some((found, classes)) = layout_of(source) else {
        return;
    };
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    assert_eq!(classes, ["AbiSpecificIntegerMapping"]);
    let mapping = found.values.values().next().unwrap().mapping.clone();
    let (arm, x64) = (mapping[0], mapping[1]);
    // In the order of their declarations: `linuxArm64` and `linuxX64`, `Int32` and `Int64`.
    assert!(arm.0.0 < x64.0.0 && arm.1.0 < x64.1.0, "{mapping:?}");
}

#[test]
fn what_is_not_known_takes_no_other_symbol_or_type() {
    // The evaluator does not tell two objects of the SDK apart.
    let source = "import 'dart:ffi';
        const first = identical(Duration.zero, const Duration(seconds: 1));
        typedef Sig = Int32 Function(Int32);
        @Native<Sig>(symbol: first ? 'a' : 'b') external int toupper(int x);
        const bind = first ? Native<Sig>() : Native<Sig>(symbol: 'b');
        @bind external int tolower(int x);
        const Object one = Native<Sig>(symbol: 'a'); const Object two = Native<Sig>();
        const either = first ? one : two;
        @either external int isalpha(int x);
        @AbiSpecificIntegerMapping({Abi.linuxX64: first ? Int32() : Int64()})
        final class W extends AbiSpecificInteger { const W(); }
        void main() {}";
    let Some((found, _)) = layout_of(source) else {
        return;
    };
    assert!(found.values.is_empty(), "{:?}", found.values);
    assert_eq!(found.errors.len(), 4, "{:?}", found.errors);
}

#[test]
fn a_constant_of_the_sdk_says_nothing_of_the_layout() {
    let source = "import 'dart:ffi';
        abstract interface class HasX { int get x; }
        const Object same = override;
        final class P extends Struct implements HasX {
          @override @Int32() external int x;
          @Array(4) @same external Array<Uint8> a;
          @Object() @Deprecated('') @Int16() external int y;
        }
        @override @Native<Int32 Function(Int32)>(symbol: 'abs') external int f(int x);
        @same @Native<Int32>() external int v;
        void main() {}";
    let Some((found, _)) = layout_of(source) else {
        return;
    };
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let values = || found.values.values();
    assert_eq!(values().filter(|v| v.native.is_some()).count(), 2);
    assert_eq!(values().filter(|v| v.dimensions.is_some()).count(), 1);
}

#[test]
fn an_annotation_counts_through_any_name() {
    let source = "import 'dart:ffi';
        typedef Sig = Int32 Function(Int32);
        class C { static const four = Array<Uint8>(4); static const one = Packed(1); }
        typedef Also = C;
        typedef Vec<T extends NativeType> = Array<T>;
        extension E on int { static const abs = Native<Sig>(symbol: 'abs'); }
        const record = (1, 2); const function = identical;
        extension type const Of<T>(T value) { const Of.first(this.value, Object other); }
        typedef AlsoOf = Of<Array<Uint8>>;
        const bound = Of(Native<Sig>(symbol: 'bound'));
        @bound external int g(int x);
        @Of(Native<Sig>(symbol: 'of')) external int h(int x);
        @Of.first(Native<Sig>(symbol: 'first'), Native<Sig>()) external int i(int x);
        @Also.one @record @function
        final class S extends Struct {
          @record @Also.four external Array<Uint8> a;
          @Vec(4) external Array<Uint8> b;
          @AlsoOf(Array<Uint8>(4)) external Array<Uint8> c;
        }
        @record @E.abs @function external int f(int x);
        @record external void unused();
        void main() {}";
    let Some((found, classes)) = layout_of(source) else {
        return;
    };
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let natives = ["Native"; 4];
    assert_eq!(classes, [&["Array"; 3][..], &natives, &["Packed"]].concat());
    let mut symbols: Vec<_> = (found.values.values())
        .filter_map(|v| v.native.as_ref()?.symbol.as_deref())
        .collect();
    symbols.sort();
    assert_eq!(symbols, ["abs", "bound", "first", "of"]);
    let sizes = found.values.values().filter_map(|v| v.dimensions.clone());
    assert_eq!(sizes.collect::<Vec<_>>(), vec![(vec![4], false); 3]);
}

#[test]
fn an_accessor_of_data_is_not_in_an_instance() {
    let source = "import 'dart:ffi';
        class A {
          @Native<Int32>(symbol: 'a') external int get one;
          @Native<Int32>(symbol: 'a') external set one(int v);
          @Native<Int32>(symbol: 'a') external static int get two;
          @Native<Int32 Function(Handle)>(symbol: 'a') external int get three;
        }
        extension on int { @Native<Int32>(symbol: 'a') external int get four; }
        @Native<Handle>(symbol: 'a') external Object get five;
        @Native<Int32>(symbol: 'a') external int get six;
        void main() {}";
    let Some((found, _)) = layout_of(source) else {
        return;
    };
    let errors = found
        .errors
        .iter()
        .map(|(_, at, text)| (&source[at.start..at.end], text.split('.').next().unwrap()));
    let instance = "Native fields must be static";
    let expected = [
        ("five", "Unsupported type for native fields"),
        ("one", instance),
        ("one", instance),
        ("four", instance),
    ];
    assert_eq!(errors.collect::<Vec<_>>(), expected);
}

#[test]
fn an_object_goes_to_the_native_function_as_a_handle() {
    let source = "import 'dart:ffi';
        class A {
          @Native<Int32 Function(Handle)>(symbol: 'a') external int one();
          @Native<Int32 Function(Int32)>(symbol: 'a') external int two();
          @Native<Int32 Function()>(symbol: 'a') external int get three;
          @Native<Int32 Function()>(symbol: 'a') external static int four();
        }
        enum E { a; @Native<Int32 Function(Int32)>(symbol: 'a') external int five(); }
        extension on int { @Native<Int32 Function(Int32)>(symbol: 'a') external int six(); }
        extension type T(int v) implements int {
          @Native<Int32 Function(Int32)>(symbol: 'a') external int seven();
        }
        void main() {}";
    let Some((found, _)) = layout_of(source) else {
        return;
    };
    let errors = found
        .errors
        .iter()
        .map(|(_, at, _)| &source[at.start..at.end]);
    assert_eq!(errors.collect::<Vec<_>>(), ["two", "three", "five"]);
}
