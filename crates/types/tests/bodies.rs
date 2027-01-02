//! Normative test suite for function bodies, type inference, flow analysis and diagnostics.
//!
//! Covers:
//! 1. `promotion_and_inference`: fast unit tests (<100ms) without the SDK.
//! 2. `negativos_do_analyzer`: >= 40 negative cases from the official analyzer.
//! 3. `sdk_bodies_type_check`: all 36 SDK libraries type-check, with statistics.
//! 4. `pub_corpus_type_checks`: packages from `references/pub` type-check.
//! 5. `new_sali_type_checks`: the `new_sali` frontend and backend type-check.

use dartforge_diagnostics::AnalyzerReference;
use dartforge_elements::load::{load, load_lenient};
use dartforge_elements::sdk::SdkLayout;
use dartforge_intern::Interner;
use dartforge_types::codes::*;
use dartforge_types::table::{CoreTypes, TypeTable};
use dartforge_types::{infer_program_bodies, resolve_outline};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn mock_sdk(dir: &Path) -> SdkLayout {
    let lib_dir = dir.join("lib");
    fs::create_dir_all(&lib_dir).unwrap();
    let libraries_json = lib_dir.join("libraries.json");
    fs::write(
        &libraries_json,
        r#"{
            "dartdevc": {
                "libraries": {
                    "core": {
                        "uri": "core/core.dart",
                        "patches": []
                    },
                    "async": {
                        "uri": "async/async.dart",
                        "patches": []
                    }
                }
            }
        }"#,
    )
    .unwrap();

    let core_dir = lib_dir.join("core");
    fs::create_dir_all(&core_dir).unwrap();
    fs::write(
        core_dir.join("core.dart"),
        r#"
        library dart.core;
        class Object {
            const Object();
            bool operator ==(Object other) => true;
            String toString() => "";
        }
        abstract interface class Enum {
            int get index;
        }
        class int extends num {
            int operator +(int other) => this;
            int operator -(int other) => this;
            int operator *(int other) => this;
            bool operator <(num other) => true;
            bool operator >(num other) => true;
            bool operator <=(num other) => true;
            bool operator >=(num other) => true;
        }
        class num extends Object {}
        class double extends num {}
        class String extends Object {
            int get length => 0;
            String operator +(String other) => this;
        }
        class bool extends Object {}
        class Null extends Object {}
        class Function extends Object {}
        class Record extends Object {}
        class Iterable<E> extends Object {
            int get length => 0;
            E get first;
        }
        class List<E> extends Object implements Iterable<E> {
            int get length => 0;
            E operator [](int index);
            void operator []=(int index, E value);
            void add(E value);
        }
        class Map<K, V> extends Object {
            V? operator [](Object? key);
            void operator []=(K key, V value);
        }
        class Set<E> extends Object implements Iterable<E> {}
        external bool identical(Object? a, Object? b);
        external void print(Object? object);
        "#,
    )
    .unwrap();

    let async_dir = lib_dir.join("async");
    fs::create_dir_all(&async_dir).unwrap();
    fs::write(
        async_dir.join("async.dart"),
        r#"
        library dart.async;
        import 'dart:core';
        class Future<T> extends Object {}
        "#,
    )
    .unwrap();

    SdkLayout::load(&lib_dir, "dartdevc").expect("loads the simulated sdk layout")
}

fn get_real_sdk() -> Option<(PathBuf, SdkLayout)> {
    let lib_dir = SdkLayout::discover().or_else(|| {
        let p = PathBuf::from("C:/tools/dartsdk-3.6.2/lib");
        if p.join("libraries.json").exists() {
            Some(p)
        } else {
            None
        }
    })?;
    let layout = SdkLayout::load(&lib_dir, "dartdevc").ok()?;
    Some((lib_dir, layout))
}

// ===========================================================================
// 1. Flow Promotion and Inference (without the SDK)
// ===========================================================================

#[test]
fn promotion_and_inference() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();

    let the_proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&the_proj_dir).unwrap();
    let main_dart = the_proj_dir.join("main.dart");

    fs::write(
        &main_dart,
        r#"
        library test_flow;
        import 'dart:core';

        void test_is_promotion(Object x) {
            if (x is int) {
                var y = x + 1;
            }
        }

        void test_null_promotion(int? x) {
            if (x != null) {
                var y = x + 1;
            }
        }

        void test_and_promotion(Object x) {
            if (x is String && x.length > 0) {
                var s = x + "!";
            }
        }

        int test_join_lub(bool cond) {
            int a;
            if (cond) {
                a = 1;
            } else {
                a = 2;
            }
            return a;
        }

        void test_collection_inference() {
            var lista = [1, 2, 3];
            var mapa = {"a": 1, "b": 2};
        }

        void test_closure_inference() {
            var dobro = (int x) => x + x;
            var r = dobro(10);
        }
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loads the test program");
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, outline_diags) = resolve_outline(&prog, &interner, &mut table, &core);

    assert!(
        outline_diags.is_empty(),
        "The outline must not have diagnostics: {outline_diags:?}"
    );

    let (body_types, diags) =
        infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    // Unit 0 is `dart:core` (without body inference); the user's is the entry one.
    let entry_unit = prog.library(prog.entry.unwrap()).units[0];
    let unit = &body_types.units[entry_unit.0 as usize];
    assert!(unit.expression_count() > 10, "Expressions must be typed");

    // Checks that there were no spurious diagnostics
    assert!(
        diags.is_empty(),
        "Valid bodies must not emit diagnostics: {diags:?}"
    );
}

/// A lookup made while a top-level variable is inferred builds interfaces with
/// provisional types for the fields nobody inferred yet. None of them may serve
/// a later lookup, not even `I`'s, built over the one of `S` that was already
/// there (nothing provisional is read while `I`'s is built).
#[test]
fn provisional_field_types_do_not_outlive_their_lookup() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let project = tmp.path().join("proj");
    fs::create_dir_all(&project).unwrap();
    let main_dart = project.join("main.dart");
    fs::write(
        &main_dart,
        r#"
        final first = D().go();
        class S { var s = 1; var other = "a"; }
        abstract class I implements S {}
        class D extends S implements I { int go() => 1; }
        int right(I i) => i.s;
        String wrongOfI(I i) => i.s;
        int wrongOfD(D d) => d.other;
        "#,
    )
    .unwrap();
    let program = load(&main_dart, &sdk, None, &mut interner).expect("loads the test program");
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = resolve_outline(&program, &interner, &mut table, &core);
    let (_, found) = infer_program_bodies(&program, &interner, &mut table, &core, &mut outline);
    let messages: Vec<&str> = found.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(found.len(), 2, "{messages:?}");
    assert!(
        messages[0].contains("'int'") && messages[1].contains("'String'"),
        "{messages:?}"
    );
}

/// The implicit instantiation of a generic function is the inference of its
/// type against the context as it is, whatever the expression is: a variable
/// (`apply(f, 1)`) like a tear-off (JS74). The front end of `dart2js` and of
/// the VM closes the unknown parameter to `Never` for a variable and refuses
/// the program, which the analyzer accepts.
#[test]
fn implicit_instantiation_in_a_partial_context() {
    for for_compile in [false, true] {
        let tmp = tempdir().unwrap();
        let sdk = mock_sdk(tmp.path());
        let mut interner = Interner::new();
        let main_dart = tmp.path().join("main.dart");
        fs::write(
            &main_dart,
            r#"
            library test;
            import 'dart:core';
            class P<T> { P(T v); }
            class K { P<T> call<T>(T v) => P<T>(v); }
            T id<T>(T v) => v;
            P<T> make<T>(T v) => P<T>(v);
            void apply<A>(A Function(A) f, A value) {}
            R build<A, R>(R Function(A) f, A value) => f(value);
            void test(int i) {
                final f = id;
                apply(id, i);
                apply(f, i);
                final P<num> a = build(P.new, i);
                final P<num> b = build(make, i);
                final P<num> Function(int) c = make;
                final P<num> Function(int) d = K();
            }
            "#,
        )
        .unwrap();
        let program = load(&main_dart, &sdk, None, &mut interner).expect("loads the test program");
        let mut table = TypeTable::new();
        table.for_compile = for_compile;
        let core = CoreTypes::init(&mut table, &program, &interner);
        let (mut outline, _) = resolve_outline(&program, &interner, &mut table, &core);
        let (bodies, found) =
            infer_program_bodies(&program, &interner, &mut table, &core, &mut outline);
        assert!(found.is_empty(), "{found:?}");
        let unit = &bodies.units[program.library(program.entry.unwrap()).units[0].0 as usize];
        let written = |of: &std::collections::HashMap<_, Box<[_]>>| {
            let mut all: Vec<_> = of.iter().collect();
            all.sort_by_key(|&(&e, _): &(&dartforge_frontend::ast::ExprId, _)| e.0);
            all.iter()
                .flat_map(|(_, types)| types.iter())
                .map(|&t| table.format(t, &interner, &program))
                .collect::<Vec<String>>()
        };
        assert_eq!(
            written(&unit.tearoff_instantiations),
            ["dynamic", "dynamic", "num", "num", "int"]
        );
        assert_eq!(written(&unit.implicit_call_instantiations), ["int"]);
        // Each has the generic function it instantiates, with as many parameters.
        let functions = &unit.instantiated_functions;
        assert_eq!(functions.len(), unit.tearoff_instantiations.len());
        for (e, types) in &unit.tearoff_instantiations {
            let dartforge_types::table::Type::Function { type_params, .. } =
                table.get(functions[e])
            else {
                panic!("the instantiation of a type that is not of a function");
            };
            assert_eq!(type_params.len(), types.len());
        }
    }
}

/// The analyzer instantiates a generic function through the `FutureOr` of the
/// context; the front end of the compilers refuses the program, as the
/// specification does (the context has to be a function type).
#[test]
fn implicit_instantiation_through_future_or() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    for (for_compile, expected) in [(false, 0), (true, 1)] {
        let tmp = tempdir().unwrap();
        let mut interner = Interner::new();
        let main_dart = tmp.path().join("main.dart");
        fs::write(
            &main_dart,
            r#"
            import 'dart:async';
            T id<T>(T v) => v;
            FutureOr<int Function(int)> f() {
                FutureOr<int Function(int)> g = id;
                return g;
            }
            "#,
        )
        .unwrap();
        let program = load(&main_dart, &sdk, None, &mut interner).expect("loads the test program");
        let mut table = TypeTable::new();
        table.for_compile = for_compile;
        let core = CoreTypes::init(&mut table, &program, &interner);
        let (mut outline, _) = resolve_outline(&program, &interner, &mut table, &core);
        let entry = program.entry.unwrap();
        let (_, found) = dartforge_types::infer_library_bodies(
            &program,
            &interner,
            &mut table,
            &core,
            &mut outline,
            &[entry],
        );
        assert_eq!(found.len(), expected, "{found:?}");
    }
}

/// The `call` of an object in parentheses is recorded at the object, for the analyzer
/// too: it is there that the lint `implicit_call_tearoffs` reports it.
#[test]
fn implicit_call_inside_parentheses() {
    for for_compile in [false, true] {
        let tmp = tempdir().unwrap();
        let sdk = mock_sdk(tmp.path());
        let mut interner = Interner::new();
        let main_dart = tmp.path().join("main.dart");
        let source = r#"
            library test;
            import 'dart:core';
            class K { int call() => 1; }
            void test(int Function()? f, int Function() g) {
                f ??= (K());
                g = ((K()));
                final int Function() h = (K());
            }
            "#;
        fs::write(&main_dart, source).unwrap();
        let program = load(&main_dart, &sdk, None, &mut interner).expect("loads the test program");
        let mut table = TypeTable::new();
        table.for_compile = for_compile;
        let core = CoreTypes::init(&mut table, &program, &interner);
        let (mut outline, _) = resolve_outline(&program, &interner, &mut table, &core);
        let (bodies, found) =
            infer_program_bodies(&program, &interner, &mut table, &core, &mut outline);
        assert!(found.is_empty(), "{found:?}");
        let unit = program.library(program.entry.unwrap()).units[0];
        let recorded = &bodies.units[unit.0 as usize].implicit_calls;
        let written: Vec<&str> = (recorded.iter())
            .map(|&e| {
                let span = program.unit(unit).ast.expr(e).span;
                &source[span.start..span.end]
            })
            .collect();
        assert_eq!(written, ["K()"; 3]);
    }
}

/// A generic function returned from an `async` body is converted to the future
/// value type (FE29); where no instantiation has that type, and inside the
/// arguments of the returned expression, the program is still refused. The
/// lines are those that the front end of the VM refuses.
#[test]
fn implicit_instantiation_of_an_async_return() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
import 'dart:async';
X top<X>(X x) => x;
X only<X extends num>(X x) => x;
Future<int Function(int)> r1() async => top;
Future<int Function(int)> r2() async { return (top); }
FutureOr<int Function(int)?> r3(bool b) async => b ? top : (top);
Future<int Function(int)> Function() r4 = () async => top;
Future<int Function(int)> Function() r5 = () async { return only; };
Future<X Function<X>(X)> r6() async => top;
extension on X Function<X>(X) { int Function(int) r8() => this; Future<int Function(int)> r9() async => (this); }
Future<int Function(int)> r7() { Future<int Function(int)> f() async => top; return f(); }
extension on X Function<X>(X) { String Function(int) w11() => this; } // refused
Future<String Function(int)> w1() async => top; // refused
Future<int Function(int, int)> w2() async { return top; } // refused
Future<int> w3() async => top; // refused
Future<String Function(String)> w4() async => only; // refused
Future<String Function(int)> Function() w5 = () async => top; // refused
Future<int Function(int)> w6() async => Future.value(top); // refused
Future<int Function(int)> w7(Future<X Function<X>(X)> f) async => f; // refused
Future<X Function<X>(X)> w8() async => top<int>; // refused
Future<FutureOr<int Function(int)>> w9() async => top; // refused
Future<int Function(int)> w10(bool b) async => b ? top : only; // refused
Future<int Function(int)> w12(bool b) async { int Function(int) f = await (b ? top : only); return f; } // refused
"#;
    assert_refused_lines(source, &sdk);
}

/// The lines of `source` that the compilers refuse are those that end with
/// `// refused`.
fn assert_refused_lines(source: &str, sdk: &SdkLayout) {
    assert_lines_with_errors(source, sdk, true, &["// refused"]);
}

/// The lines of `source` with an error, for the compilers (`for_compile`) or for
/// `analyze`, are those that end with one of `marks`.
fn assert_lines_with_errors(source: &str, sdk: &SdkLayout, for_compile: bool, marks: &[&str]) {
    let expected: Vec<usize> = (1..)
        .zip(source.lines())
        .filter(|(_, l)| marks.iter().any(|m| l.ends_with(m)))
        .map(|(n, _)| n)
        .collect();
    let tmp = tempdir().unwrap();
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    fs::write(&main_dart, source).unwrap();
    let program = load(&main_dart, sdk, None, &mut interner).expect("loads the test program");
    let mut table = TypeTable::new();
    table.for_compile = for_compile;
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = resolve_outline(&program, &interner, &mut table, &core);
    let entry = program.entry.unwrap();
    let (_, found) = dartforge_types::infer_library_bodies(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &[entry],
    );
    let mut lines: Vec<usize> = found
        .iter()
        .map(|d| source[..d.span.start].matches('\n').count() + 1)
        .collect();
    lines.sort_unstable();
    lines.dedup();
    assert_eq!(lines, expected, "{found:?}");
}

/// The `call` of an object is torn off where the front end of the compilers
/// expects a function type, `Function` or the `FutureOr` of one: a second
/// `FutureOr` hides it, and that of a function type instantiates no generic
/// `call` (JS132). The lines are those that the front end of the VM refuses.
#[test]
fn implicit_call_in_a_future_or_context() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
import 'dart:async';
class Callable { int call(int x) => x; }
class Generic { X call<X>(X x) => x; }
FutureOr<int Function(int)> r1(Callable c) => c;
FutureOr<Function> r2(Callable c) => (c);
Future<int Function(int)> r3(Generic c) async => (c);
Future<FutureOr<int Function(int)>> r4(Callable c) async => c;
FutureOr<X Function<X>(X)> r5(Generic c) => c;
FutureOr<int Function(int)> w1(Generic c) => c; // refused
FutureOr<FutureOr<int Function(int)>> w2(Callable c) => c; // refused
FutureOr<int Function(int)> w3(Callable? c) => c; // refused
FutureOr<String Function(int)> w4(Callable c) => c; // refused
Future<FutureOr<int Function(int)>> w5(Generic c) async => c; // refused
"#;
    assert_refused_lines(source, &sdk);
}

/// What a `mixin class` passes on to its `noSuchMethod` is not in the class that applies
/// it: `super` finds nothing concrete there, and a superclass with its own method for it
/// has one (FE161). The lines are those that the front end of the VM refuses.
#[test]
fn super_over_the_application_of_a_class_with_no_such_method() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
class Put { String put() => ''; String get read => ''; set read(String x) {} }
mixin class Over implements Put { Object? noSuchMethod(Invocation i) => null; }
class A extends Object with Over {
  void m() {
    super.put(); // refused
    super.read; // refused
    super.read = ''; // refused
  }
}
abstract class B extends Object with Over {}
class C extends B {
  void m() => super.put(); // refused
}
class D extends A { void m() => super.put(); }
class E extends Over { void m() => super.put(); }
class F extends Put with Over { void m() => super.put(); }
void main() {}
"#;
    assert_refused_lines(source, &sdk);
}

/// A name in an extension on a type variable is a member of `this`, also in a call: one that
/// two extensions give, and neither is more specific, is refused (FE165). The lines are those
/// that the front end of the VM refuses.
#[test]
fn a_name_that_two_extensions_give_to_a_type_variable() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
class A { int own(int x) => x; }
extension X on A { int add(int x) => 1; int get g => 1; set s(int v) {} int only() => 1; }
extension Y on A { int add(int x) => 2; int get g => 2; set s(int v) {} int own(int x) => 2; }
extension E<T extends A> on T {
  int a() => own(1) + only();
  int b() => add(1); // refused
  int c() => this.add(1); // refused
  int d() => g; // refused
  void e() { s = 1; } // refused
}
extension F on A {
  int a() => own(1) + only();
  int b() => add(1); // refused
}
void main() {}
"#;
    assert_refused_lines(source, &sdk);
}

/// `super` has the member that the front end of the compilers makes in the superclass where
/// the word `covariant` of an interface lets a parameter take more than the inherited one
/// (FE166): not under an abstract declaration, a member of the program, or one that was
/// covariant before. The lines marked `refused` are those that the front end of the VM 3.6.2
/// and 3.14.5 refuses; `dart analyze` 3.6.2 refuses the others too.
#[test]
fn super_takes_what_the_interface_of_the_superclass_takes() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
class Box { int size = 0; void grow(int v) {} T same<T>(T v, int w) => v; int operator +(int v) => v; }
abstract class Wide {
  set size(covariant Object? v);
  void grow(covariant Object? v);
  T same<T>(T v, covariant Object? w);
  int operator +(covariant Object? v);
}
mixin AddsWide implements Wide {}
abstract class Narrow { set size(covariant int v); void grow(covariant int v); }
mixin AddsNarrow implements Narrow {}
abstract class Gen<T> { set size(T v); void grow(T v); }
mixin AddsGen<T> implements Gen<T> {}
class Checked { int get size => 0; set size(covariant int v) {} void grow(covariant int v) {} }
mixin Own { int get size => 0; set size(int v) {} void grow(int v) {} }
class Applied extends Box with AddsWide {
  void m(Object? v) {
    super.size = v; // widened
    super.grow(v); // widened
    super.same<String>('', v); // widened
    super + v; // widened
  }
}
class Above extends Box with AddsWide {}
class Under extends Above {
  void m(Object? v) {
    super.grow(v); // widened
  }
}
class ByArgument extends Checked with AddsGen<num> {
  void m(num v) {
    super.size = v; // widened
    super.grow(v); // widened
  }
}
abstract class Declares extends Box {
  set size(covariant Object? v);
  void grow(covariant Object? v);
}
class UnderDeclares extends Declares {
  void m(Object? v) {
    super.size = v; // refused
    super.grow(v); // refused
  }
}
class AgainUnderDeclares extends Declares with AddsWide {
  void m(Object? v) {
    super.size = v; // refused
    super.grow(v); // refused
  }
}
abstract class Members { set size(covariant Object? v); void grow(covariant Object? v); }
mixin AddsMembers implements Members {}
class CheckedAlready extends Checked with AddsMembers {
  void m(Object? v) {
    super.size = v; // refused
    super.grow(v); // refused
  }
}
class Overrides extends Box with AddsWide {
  set size(covariant int v) {}
  void grow(covariant int v) {}
}
class UnderOverrides extends Overrides {
  void m(Object? v) {
    super.size = v; // refused
    super.grow(v); // refused
  }
}
class Narrowed extends Box with AddsNarrow {}
class UnderNarrowed extends Narrowed with AddsWide {
  void m(Object? v) {
    super.size = v; // refused
    super.grow(v); // refused
  }
}
abstract class Grows { void grow(covariant Object? v); }
mixin AddsGrows implements Grows {}
class OwnLast extends Object with AddsGrows, Own {
  void m(Object? v) {
    super.size = v; // refused
    super.grow(v); // refused
  }
}
abstract class MoreParameters { void grow(covariant Object? v, [int w]); }
abstract class WithMore extends Box implements MoreParameters {}
class UnderMore extends WithMore {
  void grow(Object? v, [int w = 0]) {}
  void m(Object? v) {
    super.grow(1);
    super.grow(1, 2); // refused
    super.grow(v); // refused
  }
}
abstract class Shorter { void grow(covariant Object? v); }
class AgainOverMore extends WithMore with AddsShorter {
  void grow(Object? v, [int w = 0]) {}
  void m(Object? v) {
    super.grow(v); // refused
  }
}
mixin AddsShorter implements Shorter {}
class Loose { dynamic v = ''; }
abstract class Word { covariant Object? v; }
mixin AddsWord implements Word {}
class OverLoose extends Loose with AddsWord {}
class UnderLoose extends OverLoose { int m() => super.v.length; }
void main() {}
"#;
    assert_refused_lines(source, &sdk);
    assert_lines_with_errors(source, &sdk, false, &["// refused", "// widened"]);
}

/// The `call` that an extension type declares, or has from a type it
/// implements, is torn off where a function is expected (FE36); a getter named
/// `call`, a `call` of another type and the representation are not. The lines
/// are those that the front end of the VM refuses.
#[test]
fn implicit_call_of_an_extension_type() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
class Callable { int call(int x) => x; }
extension type E(int i) { int call(int x) => x; }
extension type G(int i) { X call<X>(X x) => x; }
extension type I(int i) implements E {}
extension type J(Callable c) implements Callable {}
extension type Getter(int i) { int Function(int) get call => (x) => x; }
extension type Representation(int Function(int) call) {}
extension type Bounded(int i) { X call<X extends String>(X x) => x; }
extension type Plain(Callable c) {}
int Function(int) r1(E e) => e;
int Function(int) r2(G e) => (e);
Function r3(I e) => e;
int Function(int) r4(J e) => e;
int Function(int) r5<T extends E>(T e) => e;
int Function(int) r6(E? e, E f) => e ?? f;
Future<int Function(int)> r7(G e) async => e;
int Function(int) w1(Getter e) => e; // refused
int Function(int) w2(Representation e) => e; // refused
int Function(int) w3(Bounded e) => e; // refused
int Function(int) w4(Plain e) => e; // refused
int Function(int) w5(E? e) => e; // refused
String Function(int) w6(E e) => e; // refused
List<int Function(int)> w7(List<E> e) => e; // refused
int Function(int) w8(Object e) => e; // refused
int Function(int) w9(bool b, E e, G f) => b ? e : f; // refused
"#;
    assert_refused_lines(source, &sdk);
}

/// The `call` of an object, or of an extension type, is not torn off in the
/// branches of `?:` and in the operands of `??`
/// (`_shouldSkipImplicitCallTearOffDueToForm` of the analyzer, and the front
/// end of the compilers): the whole expression is converted, when the type of
/// both sides still has a `call`. For the compilers, neither in the cases of a
/// `switch` expression nor in the operand of `await`.
#[test]
fn implicit_calls_skip_conditional_branches() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
class C { int call(int x) => x; }
extension type E(int n) { int call(int x) => x; }
typedef F = int Function(int);
int inc(int x) => x;
F w1(bool b, C c) => b ? c : inc; // refused
F w2(bool b, C c) => b ? inc : c; // refused
F w3(F? g, C c) => g ?? c; // refused
F w4(bool b, E c) => b ? c : inc; // refused
F w5(F? g, E c) => g ?? c; // refused
void w6(F? g, C c) { F f = g ?? c; } // refused
F w7(bool b, C c) => (b ? (c) : inc); // refused
F w8(C? c) => c ?? inc; // refused
Future<F> w9(bool b, C c) async => b ? c : inc; // refused
F w10(int n, C c) => switch (n) { 1 => c, _ => inc }; // refused
F w11(int n, E c) => switch (n) { 1 => inc, _ => c }; // refused
Future<F> w12(bool b, C c) async { final F f = b ? await c : inc; return f; } // refused
F r1(bool b, C c) => b ? c : c;
F r2(C? c, C d) => c ?? d;
F r3(F? g, C c) { g ??= c; return g; }
F r4(bool b, E c) => b ? c : c;
F r5(E? c, E d) => c ?? d;
F r6(int n, C c) => switch (n) { 1 => c, _ => (c) };
F r7(int n, E c) => switch (n) { _ => c };
F r8(bool b, int n, C c) => b ? (switch (n) { _ => c }) : c;
F r9(int n, C c) => (switch (n) { 1 => c, _ => null }) ?? c;
Future<F> r10(bool b, C c) async { final F f = b ? await c : c; return f; }
Future<F> r11(bool b, C c) async => await c;
"#;
    assert_refused_lines(source, &sdk);
}

/// The compilers convert to a function a value that no expression has, before
/// it is written: the element of a `for`-`in` and the result of the operator of
/// a compound assignment, of `++` and of `--`. The value converted is checked
/// against the type written also where the analyzer does not look at it: in the
/// write of a field, of a setter or of a top-level variable, and where the
/// getter has another type than the setter.
#[test]
fn written_values_become_functions() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
typedef F = int Function(int);
T id<T>(T x) => x;
T text<T extends String>(T x) => x;
class C { int call(int x) => x; }
class G { X call<X>(X x) => x; }
class S { String call(int x) => ''; }
class Getter { F get call => (x) => x; }
class V { C operator +(int i) => C(); T Function<T>(T) operator -(int i) => id; String operator *(int i) => ''; }
class Table { V operator [](int i) => V(); void operator []=(int i, F f) {} }
class Numbers { int operator [](int i) => 1; void operator []=(int i, String s) {} }
late F top;
late String name;
set written(F f) {}
class Holder { String field = ''; void m() { for (field in <String>['']) {} } }
void r1() { for (F f in <C>[C()]) {} }
void r2() { for (F f in <T Function<T>(T)>[id]) {} }
void r3() { for (F f in <G>[G()]) {} }
void r4() { F f; for (f in <C>[C()]) {} for (f in <T Function<T>(T)>[id]) {} }
void r5() { for (top in <T Function<T>(T)>[id]) {} for (written in <T Function<T>(T)>[id]) {} }
void r6() { Table()[0] += 1; Table()[0] -= 1; Table()[0]++; --Table()[0]; }
void r7<X extends C>(List<X> l) { for (F f in l) {} }
void r8() { for (F? f in <T Function<T>(T)>[id]) {} }
void r9(dynamic d) { for (F f in d) {} for (name in d) {} }
void w1() { for (F f in <S>[S()]) {} } // refused
void w2() { for (F f in <T Function<T extends String>(T)>[text]) {} } // refused
void w3() { for (F f in <C?>[C()]) {} } // refused
void w4() { for (F f in <Getter>[Getter()]) {} } // refused
void w5() { for (name in <int>[1]) {} } // refused
void w6() { for (top in <S>[S()]) {} } // refused
void w7() { for (written in <int>[1]) {} } // refused
class W8 { String field = ''; void m() { for (field in <int>[1]) {} } } // refused
void w9() { Table()[0] *= 1; } // refused
void w10() { Numbers()[0] += 1; } // refused
void w11() { Numbers()[0]++; } // refused
void w12() { for (F f in <Object>[C()]) {} } // refused
"#;
    assert_refused_lines(source, &sdk);
}

// ===========================================================================
// 2. Analyzer Negative Cases (>= 40 tests translated from the official suite)
// ===========================================================================

fn verify_diagnostic(dart_code: &str, expected_diagnostic: DiagnosticCode) {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();

    let the_proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&the_proj_dir).unwrap();
    let main_dart = the_proj_dir.join("main.dart");

    fs::write(
        &main_dart,
        format!("library test_neg;\nimport 'dart:core';\n{dart_code}"),
    )
    .unwrap();

    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    // The diagnostic may come out with the `types::codes` template or already
    // with the analyzer's code (the official English message).
    let found = diags.iter().any(|d| {
        d.message.contains(expected_diagnostic.template)
            || d.code
                .is_some_and(|c| c.info().name == expected_diagnostic.name)
    });
    assert!(
        found,
        "Expected diagnostic '{}', but got:\n{:?}",
        expected_diagnostic.template, diags
    );
}

#[test]
fn class_getter_without_setter_in_simple_assignment() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class A { int get x => 0; } class B { int get x => 0; set x(int v) {} } void f(A a, B b) { a.x = 0; a.x += 0; ++a.x; a.x++; a.y = 0; b.x = 0; b.x += 0; ++b.x; b.x++; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let readonly: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.message
                .starts_with(ASSIGNMENT_TO_FINAL_NO_SETTER.template)
        })
        .collect();
    assert_eq!(readonly.len(), 4, "{diags:?}");
    for (d, target) in readonly
        .iter()
        .zip(["a.x = 0", "a.x += 0", "++a.x", "a.x++"])
    {
        let x = source.find(target).unwrap() + target.find("x").unwrap();
        assert_eq!(d.span.start, x, "{diags:?}");
        assert_eq!(d.span.end, x + 1, "{diags:?}");
        assert!(d.message.contains("'x' in class 'A'"), "{diags:?}");
    }
    let missing: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(UNDEFINED_SETTER.template))
        .collect();
    assert_eq!(missing.len(), 1, "{diags:?}");
    assert_eq!(missing[0].span.start, source.find("a.y = 0").unwrap() + 2);
}

#[test]
fn assign_to_types_and_top_level_function() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class C<T> { void m() { T = null; } } enum E { e } typedef F = C<int>; void f() {} void g() { C = null; E = null; F = null; dynamic = 1; f = null; } void h() { var C = 0; C = 1; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    assert_eq!(diags.len(), 6, "{diags:?}");
    let types: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_TYPE.template))
        .collect();
    assert_eq!(types.len(), 5, "{diags:?}");
    for (d, snippet) in types.iter().zip([
        "T = null",
        "C = null",
        "E = null",
        "F = null",
        "dynamic = 1",
    ]) {
        assert_eq!(d.span.start, source.find(snippet).unwrap(), "{diags:?}");
        assert_eq!(
            d.span.end,
            source.find(snippet).unwrap() + snippet.split(' ').next().unwrap().len(),
            "{diags:?}"
        );
    }
    let functions: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_FUNCTION.template))
        .collect();
    assert_eq!(functions.len(), 1, "{diags:?}");
    assert_eq!(
        functions[0].span.start,
        source.find("f = null").unwrap(),
        "{diags:?}"
    );
}

#[test]
fn local_function_is_not_assignable_final_variable() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; void f() { g(int x) {} g = 0; void Function() h = () {}; h = () {}; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(
        diags[0]
            .message
            .starts_with(ASSIGNMENT_TO_FUNCTION.template),
        "{diags:?}"
    );
    assert_eq!(
        diags[0].span.start,
        source.find("g = 0").unwrap(),
        "{diags:?}"
    );
    assert_eq!(
        diags[0].span.end,
        source.find("g = 0").unwrap() + 1,
        "{diags:?}"
    );
}

#[test]
fn written_type_of_an_initializing_formal_against_the_field() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class A { int Function(int)? f, g; int i; Object o; A(this.f(int x), this.o(int x), [this.g(int x)? = null, num this.i = 1]); }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let places: Vec<_> = (diags.iter().map(|d| &source[d.span.start..d.span.end])).collect();
    assert_eq!(
        places,
        ["this.f(int x)", "this.g(int x)?", "num this.i"],
        "{diags:?}"
    );
}

#[test]
fn lexical_getter_without_setter_in_assignments_and_increments() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class A { int get x => 0; static int get s => 0; void f() { x = 0; x += 0; ++x; x++; s = 0; s += 0; ++s; s++; } } class B extends A { void g() { x = 0; } }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let readonly: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.message
                .starts_with(ASSIGNMENT_TO_FINAL_NO_SETTER.template)
        })
        .collect();
    assert_eq!(readonly.len(), 9, "{diags:?}");
    for (d, target) in readonly.iter().zip([
        "x = 0", "x += 0", "++x", "x++", "s = 0", "s += 0", "++s", "s++",
    ]) {
        let index = source.find(target).unwrap() + target.find(['x', 's']).unwrap();
        assert_eq!(d.span.start, index, "{diags:?}");
        assert_eq!(d.span.end, index + 1, "{diags:?}");
        assert!(d.message.contains("in class 'A'"), "{diags:?}");
    }
    let inherited = source.rfind("x = 0").unwrap();
    assert_eq!(readonly[8].span.start, inherited, "{diags:?}");
    assert!(readonly[8].message.contains("in class 'A'"), "{diags:?}");
}

#[test]
fn extension_getter_without_setter() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; extension E on int { int get x => 0; } void f() { 0.x = 0; 0.x += 0; ++0.x; 0.x++; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let readonly: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.message
                .starts_with(ASSIGNMENT_TO_FINAL_NO_SETTER.template)
        })
        .collect();
    assert_eq!(readonly.len(), 4, "{diags:?}");
    for (d, target) in readonly
        .iter()
        .zip(["0.x = 0", "0.x += 0", "++0.x", "0.x++"])
    {
        let index = source.find(target).unwrap() + target.find('x').unwrap();
        assert_eq!(d.span.start, index, "{diags:?}");
        assert_eq!(d.span.end, index + 1, "{diags:?}");
        assert!(d.message.contains("in class 'E'"), "{diags:?}");
    }
}

#[test]
fn explicit_extension_override_without_setter() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; extension E on int { int get foo => 0; } extension F on int { set bar(int v) {} } void f() { E(0).foo = 1; E(0).foo += 1; F(0).bar = 1; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let the_missing: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_SETTER.template))
        .collect();
    assert_eq!(the_missing.len(), 2, "{diags:?}");
    for d in the_missing {
        assert_eq!(&source[d.span.start..d.span.end], "foo", "{diags:?}");
        assert!(d.message.contains("'foo' in 'E'"), "{diags:?}");
    }
    assert!(
        !diags.iter().any(|d| d
            .message
            .starts_with(ASSIGNMENT_TO_FINAL_NO_SETTER.template)),
        "{diags:?}"
    );
    assert!(
        !diags.iter().any(|d| d.message.contains("'bar'")),
        "{diags:?}"
    );
}

#[test]
fn explicit_override_without_getter_uses_extension_code() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; extension E on int { set foo(int v) {} } void f() { E(0).foo; E(0).foo += 1; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let the_missing: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_GETTER.template))
        .collect();
    assert_eq!(the_missing.len(), 2, "{diags:?}");
    for d in the_missing {
        assert_eq!(&source[d.span.start..d.span.end], "foo");
        assert!(d.message.contains("'foo' in 'E'"));
    }
    assert!(
        !diags
            .iter()
            .any(|d| d.message.starts_with(UNDEFINED_GETTER.template)),
        "{diags:?}"
    );
}

#[test]
fn missing_static_getter_in_extension_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, offset) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_getter/UndefinedExtensionGetter__static_withou_8f374a5b.dart"
            )),
            40,
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_getter/UndefinedExtensionGetter__static_withInference.dart"
            )),
            35,
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

        let the_missing: Vec<_> = diags
            .iter()
            .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_GETTER.template))
            .collect();
        assert_eq!(the_missing.len(), 1, "{diags:?}");
        assert_eq!(
            (the_missing[0].span.start, the_missing[0].span.end),
            (offset, offset + 1)
        );
        assert!(the_missing[0].message.contains("'v' in 'E'"));
    }
}

#[test]
fn missing_static_setter_in_extension_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../corpus/diagnostics/analyzer/undefined_extension_setter/UndefinedExtensionSetter__static_undefined.dart"
    ));
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let the_found: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_SETTER.template))
        .collect();
    assert_eq!(the_found.len(), 1, "{diags:?}");
    let d = the_found[0];
    assert_eq!(&source[d.span.start..d.span.end], "foo");
    assert_eq!(d.span.start, source.find("E.foo").unwrap() + 2);
    assert!(d.message.contains("'foo' in 'E'"));
}

#[test]
fn static_access_to_extension_instance_members_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, the_name) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__extension_getter.dart"
            )),
            "g",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__extension_method.dart"
            )),
            "m",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__extension_setter.dart"
            )),
            "s",
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let the_found: Vec<_> = diags
            .iter()
            .filter(|d| {
                d.message
                    .starts_with(STATIC_ACCESS_TO_INSTANCE_MEMBER.template)
            })
            .collect();
        assert_eq!(the_found.len(), 1, "{the_name}: {diags:?}");
        let d = the_found[0];
        assert_eq!(&source[d.span.start..d.span.end], the_name);
        assert_eq!(
            d.span.start,
            source.find(&format!("E.{the_name}")).unwrap() + 2
        );
        assert!(
            !diags.iter().any(
                |d| d.message.starts_with(UNDEFINED_EXTENSION_GETTER.template)
                    || d.message.starts_with(UNDEFINED_EXTENSION_METHOD.template)
            ),
            "{diags:?}"
        );
    }
}

#[test]
fn static_access_to_class_instance_members_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    let positives = [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__method_invocation.dart"
            )),
            "m",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__method_reference.dart"
            )),
            "m",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__propertyA_5eff7611.dart"
            )),
            "t",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__propertyA_618b8c7e.dart"
            )),
            "f",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__propertyA_baf43dcf.dart"
            )),
            "f",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__propertyA_dfc9b0ea.dart"
            )),
            "f",
        ),
    ];
    for (source, the_name) in positives {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let the_found: Vec<_> = diags
            .iter()
            .filter(|d| {
                d.message
                    .starts_with(STATIC_ACCESS_TO_INSTANCE_MEMBER.template)
            })
            .collect();
        assert_eq!(the_found.len(), 1, "{the_name}: {diags:?}");
        let d = the_found[0];
        assert_eq!(&source[d.span.start..d.span.end], the_name);
        assert_eq!(
            d.span.start,
            source.rfind(&format!(".{the_name}")).unwrap() + 1
        );
        // The parity bridge translates this internal template into the oracle's
        // English message; the types test checks the code and the argument.
        assert_eq!(
            d.message,
            format!(
                "{}: '{the_name}'",
                STATIC_ACCESS_TO_INSTANCE_MEMBER.template
            )
        );
        assert!(
            !diags.iter().any(|other| other.span == d.span
                && other.message.starts_with(UNDEFINED_GETTER.template)),
            "{diags:?}"
        );
    }
    for source in [
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__static_method.dart"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__static_pr_24220736.dart"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/diagnostics/analyzer/static_access_to_instance_member/StaticAccessToInstanceMember__static_pr_d7df5494.dart"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__alias.dart"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__instanceMember.dart"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__instanceSetter.dart"
        )),
        // Dart 3.13.4 oracle: a named constructor and a same-named instance
        // method coexist; `A.named` is the constructor's tear-off.
        "class A { A.named(); void named() {} } var tearoff = A.named;",
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        assert!(
            !diags.iter().any(|d| d
                .message
                .starts_with(STATIC_ACCESS_TO_INSTANCE_MEMBER.template)),
            "{diags:?}"
        );
    }
    // A private name from another library is not an accessible class member.
    fs::write(tmp.path().join("lib.dart"), "class A { void _m() {} }").unwrap();
    fs::write(&main_dart, "import 'lib.dart'; void f() { A._m(); }").unwrap();
    let mut interner = Interner::new();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    assert!(
        !diags.iter().any(|d| d
            .message
            .starts_with(STATIC_ACCESS_TO_INSTANCE_MEMBER.template)),
        "{diags:?}"
    );
}

#[test]
fn write_to_instance_method_via_type_and_undefined_setter() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../corpus/diagnostics/linguagem/static/field3_test.dart"
    ));
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let offset = source.find("Foo.m = 1").unwrap() + "Foo.".len();
    let at_target: Vec<_> = diags.iter().filter(|d| d.span.start == offset).collect();
    assert_eq!(at_target.len(), 1, "{diags:?}");
    assert!(
        at_target[0].message.starts_with(UNDEFINED_SETTER.template),
        "{diags:?}"
    );
    assert!(at_target[0].message.contains("'m'"), "{diags:?}");
    assert_eq!(at_target[0].span.end, offset + 1);
}

#[test]
fn missing_new_after_instantiated_type_keeps_constructor_diagnostic() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../corpus/diagnostics/linguagem/constructor/unnamed_new_error_test.dart"
    ));
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    for (expr, code) in [
        ("NoUnnamed.new();", NEW_WITH_UNDEFINED_CONSTRUCTOR_DEFAULT),
        ("NoUnnamed<int>.new();", NEW_WITH_UNDEFINED_CONSTRUCTOR),
    ] {
        let offset = source.find(expr).unwrap() + expr.find(".new").unwrap() + 1;
        let at_target: Vec<_> = diags.iter().filter(|d| d.span.start == offset).collect();
        assert_eq!(at_target.len(), 1, "{expr}: {diags:?}");
        // By the analyzer's code (the report carries its message, not the legacy
        // text of `codes.rs`); or, without a code, by the legacy text.
        let by_code = at_target[0]
            .code
            .is_some_and(|c| c.info().name == code.name);
        assert!(
            by_code || at_target[0].message.starts_with(code.template),
            "{expr}: {diags:?}"
        );
        assert_eq!(at_target[0].span.end, offset + 3);
    }
}

#[test]
fn enum_generative_constructor_reference_is_not_missing_constructor() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, expr, suffix) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor/InvalidReferenceToGenerativeEnumConstru_f77bae06.dart"
            )),
            "E.new",
            ";",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor/InvalidReferenceToGenerativeEnumConstru_24430155.dart"
            )),
            "E.named",
            ";",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor/InvalidReferenceToGenerativeEnumConstru_3e9c8dca.dart"
            )),
            "E.named",
            "();",
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let offset = source.find(&format!("  {expr}{suffix}")).unwrap() + 2;
        let target: Vec<_> = diags.iter().filter(|d| d.span.start == offset).collect();
        assert_eq!(target.len(), 1, "{expr}: {diags:?}");
        assert!(
            target[0]
                .message
                .starts_with(INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR.template),
            "{expr}: {diags:?}"
        );
        assert_eq!(target[0].span.end, offset + expr.len());
    }
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor/InvalidReferenceToGenerativeEnumConstru_4790a320.dart"
    ));
    let mut interner = Interner::new();
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    assert!(
        !diags.iter().any(|d| d
            .message
            .starts_with(INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR.template)),
        "{diags:?}"
    );
}

#[test]
fn enum_generative_constructor_invocation_with_new_const_and_unnamed() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    // (corpus file, snippet with the starting point, offset of the
    // constructor name in the snippet, length of the oracle's range)
    for (file, snippet, shift, comp) in [
        (
            "InvalidReferenceToGenerativeEnumConstru_f38943a5.dart",
            "  E();",
            2,
            1,
        ),
        (
            "InvalidReferenceToGenerativeEnumConstru_b2744770.dart",
            "  new E();",
            6,
            1,
        ),
        (
            "InvalidReferenceToGenerativeEnumConstru_3b68350d.dart",
            "  const E();",
            8,
            1,
        ),
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor").join(file);
        let source = fs::read_to_string(&path).unwrap();
        let mut interner = Interner::new();
        fs::write(&main_dart, &source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let offset = source.find(snippet).unwrap() + shift;
        let target: Vec<_> = diags.iter().filter(|d| d.span.start == offset).collect();
        assert_eq!(target.len(), 1, "{file}: {diags:?}");
        assert!(
            target[0]
                .message
                .starts_with(INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR.template),
            "{file}: {diags:?}"
        );
        assert_eq!(target[0].span.end, offset + comp, "{file}: {diags:?}");
    }
    // Negatives: a factory with the same name and redirections to the
    // generative one in an initializer (`: this(...)`) still do not report;
    // an explicit name without a target (`const E.foo()`) is another code.
    for file in [
        "InvalidReferenceToGenerativeEnumConstru_7e4106b1.dart",
        "InvalidReferenceToGenerativeEnumConstru_4fcf1842.dart",
        "InvalidReferenceToGenerativeEnumConstru_bd7327c1.dart",
        "../const_with_undefined_constructor/ConstWithUndefinedConstructor__enum_not_6ecbcaf1.dart",
        "../const_with_undefined_constructor/ConstWithUndefinedConstructor__enum_not_a082a644.dart",
        "../const_with_undefined_constructor/ConstWithUndefinedConstructor__enum_unresolved.dart",
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor").join(file);
        let source = fs::read_to_string(&path).unwrap();
        let mut interner = Interner::new();
        fs::write(&main_dart, &source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        assert!(
            !diags.iter().any(|d| d
                .message
                .starts_with(INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR.template)),
            "{file}: {diags:?}"
        );
    }
}

#[test]
fn redirecting_factory_to_enum_generative_reports_at_target() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    // (corpus file, snippet with the starting point, offset of the target
    // in the snippet, length of the oracle's range)
    for (file, snippet, shift, comp) in [
        (
            "InvalidReferenceToGenerativeEnumConstru_31f7f2b6.dart",
            " = E.named;",
            3,
            7,
        ),
        (
            "InvalidReferenceToGenerativeEnumConstru_f6f82211.dart",
            " = E;",
            3,
            1,
        ),
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/diagnostics/analyzer/invalid_reference_to_generative_enum_constructor").join(file);
        let source = fs::read_to_string(&path).unwrap();
        let mut interner = Interner::new();
        fs::write(&main_dart, &source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let offset = source.find(snippet).unwrap() + shift;
        let target: Vec<_> = diags.iter().filter(|d| d.span.start == offset).collect();
        assert_eq!(target.len(), 1, "{file}: {diags:?}");
        assert!(
            target[0]
                .message
                .starts_with(INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR.template),
            "{file}: {diags:?}"
        );
        assert_eq!(target[0].span.end, offset + comp, "{file}: {diags:?}");
    }
    // Negatives: factory to factory, a non-enum class and an undefined name
    // still do not report this code.
    for (the_name, source) in [
        (
            "fabrica_para_fabrica",
            "enum E { v(); factory E.named() => v; const factory E.other() = E.named; const E(); }",
        ),
        (
            "classe_comum",
            "class C { const C(); const factory C.a() = C; }",
        ),
        (
            "nome_indefinido",
            "enum E { v; const factory E.a() = E.inexistente; const E(); }",
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        assert!(
            !diags.iter().any(|d| d
                .message
                .starts_with(INVALID_REFERENCE_TO_GENERATIVE_ENUM_CONSTRUCTOR.template)),
            "{the_name}: {diags:?}"
        );
    }
}

#[test]
fn instance_member_in_explicit_instantiation_has_own_code_and_span() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, access) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__alias.dart"
            )),
            "TA<int>.i",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__instanceMember.dart"
            )),
            "A<int>.i",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__instanceSetter.dart"
            )),
            "A<int>.i",
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let the_found: Vec<_> = diags
            .iter()
            .filter(|d| {
                d.message
                    .starts_with(CLASS_INSTANTIATION_ACCESS_TO_INSTANCE_MEMBER.template)
            })
            .collect();
        assert_eq!(the_found.len(), 1, "{access}: {diags:?}");
        let d = the_found[0];
        assert_eq!(
            d.message,
            format!(
                "{}: 'i'",
                CLASS_INSTANTIATION_ACCESS_TO_INSTANCE_MEMBER.template
            )
        );
        assert_eq!(&source[d.span.start..d.span.end], access);
    }
}

#[test]
fn static_or_unknown_member_in_explicit_instantiation() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, code, argument) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__staticMember.dart"
            )),
            CLASS_INSTANTIATION_ACCESS_TO_STATIC_MEMBER,
            "'i'",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__staticSetter.dart"
            )),
            CLASS_INSTANTIATION_ACCESS_TO_STATIC_MEMBER,
            "'i'",
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/class_instantiation_access_to_member/ClassInstantiationAccessToMember__exten_0fa28792.dart"
            )),
            CLASS_INSTANTIATION_ACCESS_TO_UNKNOWN_MEMBER,
            "'A', 'i'",
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let the_found: Vec<_> = diags
            .iter()
            .filter(|d| d.message.starts_with(code.template))
            .collect();
        assert_eq!(the_found.len(), 1, "{diags:?}");
        let d = the_found[0];
        assert_eq!(d.message, format!("{}: {argument}", code.template));
        assert_eq!(&source[d.span.start..d.span.end], "A<int>.i");
    }
}

#[test]
fn explicit_override_without_method_uses_extension_code() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source =
        "library test; import 'dart:core'; extension E on String {} void f() { E('a').m(); }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let the_missing: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_METHOD.template))
        .collect();
    assert_eq!(the_missing.len(), 1, "{diags:?}");
    assert_eq!(
        &source[the_missing[0].span.start..the_missing[0].span.end],
        "m"
    );
    assert!(the_missing[0].message.contains("'m' in 'E'"));
}

#[test]
fn missing_static_method_in_extension_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, offset) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_method/UndefinedExtensionMethod__static_withInference.dart"
            )),
            35,
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_method/UndefinedExtensionMethod__static_withou_709c4429.dart"
            )),
            40,
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

        let the_missing: Vec<_> = diags
            .iter()
            .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_METHOD.template))
            .collect();
        assert_eq!(the_missing.len(), 1, "{diags:?}");
        assert_eq!(
            (the_missing[0].span.start, the_missing[0].span.end),
            (offset, offset + 1)
        );
        assert!(the_missing[0].message.contains("'m' in 'E'"));
    }
}

#[test]
fn explicit_extension_override_rejects_static_members() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; extension E on String { static String get empty => ''; static void set empty(String s) {} } void f() { E('a').empty; E('a').empty = 'b'; E('a').empty += 'b'; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let statics: Vec<_> = diags
        .iter()
        .filter(|d| d.message == EXTENSION_OVERRIDE_ACCESS_TO_STATIC_MEMBER.template)
        .collect();
    assert_eq!(statics.len(), 3, "{diags:?}");
    for d in statics {
        assert_eq!(&source[d.span.start..d.span.end], "empty", "{diags:?}");
    }
    assert!(
        !diags
            .iter()
            .any(|d| d.message.starts_with(UNDEFINED_EXTENSION_SETTER.template)),
        "{diags:?}"
    );
}

#[test]
fn static_method_in_extension_override() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; extension E on String { static String empty() => ''; String instance() => ''; } void f() { E('a').empty(); E('a').instance(); }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let statics: Vec<_> = diags
        .iter()
        .filter(|d| d.message == EXTENSION_OVERRIDE_ACCESS_TO_STATIC_MEMBER.template)
        .collect();
    assert_eq!(statics.len(), 1, "{diags:?}");
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert_eq!(&source[statics[0].span.start..statics[0].span.end], "empty");
    assert!(
        !diags.iter().any(|d| d.message.contains("instance")),
        "{diags:?}"
    );
}

#[test]
fn static_call_in_extension_override() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; extension E on int { static void call() {} } void f() { E(0)(); }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let statics: Vec<_> = diags
        .iter()
        .filter(|d| d.message == EXTENSION_OVERRIDE_ACCESS_TO_STATIC_MEMBER.template)
        .collect();
    assert_eq!(statics.len(), 1, "{diags:?}");
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert_eq!(&source[statics[0].span.start..statics[0].span.end], "()");

    let instance_source = "library test; import 'dart:core'; extension F on int { void call() {} } void g() { F(0)(); }";
    fs::write(&main_dart, instance_source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    assert!(
        !diags
            .iter()
            .any(|d| d.message == EXTENSION_OVERRIDE_ACCESS_TO_STATIC_MEMBER.template),
        "{diags:?}"
    );
}

#[test]
fn override_without_call_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../corpus/diagnostics/analyzer/invocation_of_extension_without_call/InvocationOfExtensionWithoutCall__insta_ae18bfa4.dart"
    ));
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let the_missing: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.message
                .starts_with(INVOCATION_OF_EXTENSION_WITHOUT_CALL.template)
        })
        .collect();
    assert_eq!(the_missing.len(), 1, "{diags:?}");
    assert_eq!(
        &source[the_missing[0].span.start..the_missing[0].span.end],
        "E(0)"
    );
}

#[test]
fn unary_operator_in_override_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, missing_) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__prefix_minu_99f91916.dart"
            )),
            true,
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__prefix_minus_defined.dart"
            )),
            false,
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let operators: Vec<_> = diags
            .iter()
            .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_OPERATOR.template))
            .collect();
        assert_eq!(operators.len(), usize::from(missing_), "{diags:?}");
        if missing_ {
            assert_eq!((operators[0].span.start, operators[0].span.end), (33, 34));
            assert!(operators[0].message.contains("'unary-' in 'E'"));
        }
    }
}

#[test]
fn binary_operator_in_override_per_oracle() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, missing_) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__binary_undefined.dart"
            )),
            true,
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__binary_defined.dart"
            )),
            false,
        ),
    ] {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let operators: Vec<_> = diags
            .iter()
            .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_OPERATOR.template))
            .collect();
        assert_eq!(operators.len(), usize::from(missing_), "{diags:?}");
        if missing_ {
            assert_eq!((operators[0].span.start, operators[0].span.end), (40, 41));
            assert!(operators[0].message.contains("'+' in 'E'"));
        }
    }

    let source = "extension E on String {} void f() { E('a') /* + */ + 1; }";
    let mut interner = Interner::new();
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let operator = diags
        .iter()
        .find(|d| d.message.starts_with(UNDEFINED_EXTENSION_OPERATOR.template))
        .expect("missing operator");
    assert_eq!(operator.span.start, source.rfind('+').unwrap());
}

#[test]
fn index_operators_in_override_per_oracle() {
    let cases: &[(&str, &[&str])] = &[
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_get_hasGetter.dart"
            )),
            &[],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_get_hasNone.dart"
            )),
            &["[]"],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_get_hasSetter.dart"
            )),
            &["[]"],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_getSe_517d7597.dart"
            )),
            &["[]"],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_getSe_eb3ada23.dart"
            )),
            &["[]="],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_getSet_hasBoth.dart"
            )),
            &[],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_getSet_hasNone.dart"
            )),
            &["[]", "[]="],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_set_hasGetter.dart"
            )),
            &["[]="],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_set_hasNone.dart"
            )),
            &["[]="],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../corpus/diagnostics/analyzer/undefined_extension_operator/UndefinedExtensionOperator__index_set_hasSetter.dart"
            )),
            &[],
        ),
    ];
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let main_dart = tmp.path().join("main.dart");
    for (source, the_expected) in cases {
        let mut interner = Interner::new();
        fs::write(&main_dart, source).unwrap();
        let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let mut the_found: Vec<_> = diags
            .iter()
            .filter(|d| d.message.starts_with(UNDEFINED_EXTENSION_OPERATOR.template))
            .map(|d| {
                let operator = if d.message.contains("'[]='") {
                    "[]="
                } else {
                    "[]"
                };
                (operator, d.span.start, d.span.end)
            })
            .collect();
        the_found.sort();
        let start = source.find("[0]").unwrap();
        let mut expected: Vec<_> = the_expected
            .iter()
            .map(|the_name| (*the_name, start, start + 3))
            .collect();
        expected.sort();
        assert_eq!(the_found, expected, "{diags:?}");
    }
    let source = "class A {} extension E on A {} void f(A a) { E(a) /* [ */ [0]; }";
    let mut interner = Interner::new();
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let operator = diags
        .iter()
        .find(|d| d.message.starts_with(UNDEFINED_EXTENSION_OPERATOR.template))
        .expect("missing operator");
    assert_eq!(operator.span.start, source.rfind("[0]").unwrap());
}

#[test]
fn final_field_without_setter_and_assignable_late_final() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class A { final int x = 0; late final int y; late final int z = 0; static final int s = 0; static const int c = 0; void f() { x = 0; x += 0; ++x; x++; s = 0; z = 1; c = 1; y = 1; } } void g(A a) { a.x = 0; a.x += 0; ++a.x; a.x++; a.z = 1; a.y = 1; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let finals: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_FINAL.template))
        .collect();
    assert_eq!(finals.len(), 11, "{diags:?}");
    for d in finals {
        let snippet = &source[d.span.start..d.span.end];
        assert!(
            snippet == "x" || snippet == "s" || snippet == "z",
            "{diags:?}"
        );
        assert!(d.message.contains(&format!("'{snippet}'")), "{diags:?}");
    }
    let constants: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_CONST.template))
        .collect();
    assert_eq!(constants.len(), 1, "{diags:?}");
    assert_eq!(&source[constants[0].span.start..constants[0].span.end], "c");
    assert!(
        !diags.iter().any(|d| d.message.contains("'y'")),
        "{diags:?}"
    );
}

#[test]
fn read_only_static_members_in_assignments() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class A { static final int x = 0; static int get g => 0; static late final int l; static const int c = 0; } void f() { A.x = 0; A.x += 0; ++A.x; A.x++; A.g = 0; A.g += 0; ++A.g; A.g++; A.c = 1; A.l = 1; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let finals: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_FINAL.template))
        .collect();
    let getters: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.message
                .starts_with(ASSIGNMENT_TO_FINAL_NO_SETTER.template)
        })
        .collect();
    let constants: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_CONST.template))
        .collect();
    assert_eq!(finals.len(), 4, "{diags:?}");
    assert_eq!(getters.len(), 4, "{diags:?}");
    assert_eq!(constants.len(), 1, "{diags:?}");
    for d in finals {
        assert_eq!(&source[d.span.start..d.span.end], "x");
    }
    for d in getters {
        assert_eq!(&source[d.span.start..d.span.end], "g");
        assert!(d.message.contains("in class 'A'"));
    }
    assert_eq!(&source[constants[0].span.start..constants[0].span.end], "c");
    assert!(
        !diags.iter().any(|d| d.message.contains("'l'")),
        "{diags:?}"
    );
}

#[test]
fn top_level_getter_without_setter_and_pair_with_setter() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; int get x => 0; int get y => 0; set y(int v) {} void f() { x = 0; x += 0; ++x; x++; y = 0; y += 0; ++y; y++; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let finals: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_FINAL.template))
        .collect();
    assert_eq!(finals.len(), 4, "{diags:?}");
    for (d, target) in finals.iter().zip(["x = 0", "x += 0", "++x", "x++"]) {
        let index = source.find(target).unwrap() + target.find('x').unwrap();
        assert_eq!(d.span.start, index, "{diags:?}");
        assert_eq!(d.span.end, index + 1, "{diags:?}");
        assert!(d.message.contains("'x'"), "{diags:?}");
    }
    assert!(
        !diags.iter().any(|d| d.message.contains("'y'")),
        "{diags:?}"
    );
}

#[test]
fn class_method_is_not_setter_even_with_extension() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; class A { void foo() {} int bar = 0; void g() { foo = 0; } } extension E on A { set foo(int v) {} } void f(A a) { a.foo = 0; a.foo += 1; a.foo++; ++a.foo; a.bar = 0; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let methods: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_METHOD.template))
        .collect();
    assert_eq!(methods.len(), 5, "{diags:?}");
    for d in methods {
        assert_eq!(&source[d.span.start..d.span.end], "foo", "{diags:?}");
    }
    assert!(
        !diags.iter().any(|d| d.message.contains("'bar'")),
        "{diags:?}"
    );
}

#[test]
fn top_level_late_final_without_initializer_accepts_write() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core'; late final int x; late final int y = 0; void f() { x = 0; x += 0; ++x; x++; y = 0; y += 0; ++y; y++; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let finals: Vec<_> = diags
        .iter()
        .filter(|d| d.message.starts_with(ASSIGNMENT_TO_FINAL.template))
        .collect();
    assert_eq!(finals.len(), 4, "{diags:?}");
    for d in finals {
        assert_eq!(&source[d.span.start..d.span.end], "y", "{diags:?}");
    }
    assert!(
        !diags.iter().any(|d| d.message.contains("'x'")),
        "{diags:?}"
    );
}

#[test]
fn assignment_to_final_local_marks_only_identifier() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source =
        "library teste; import 'dart:core'; void f() { final int x = 0; x = 1; x += 1; ++x; }";
    fs::write(&main_dart, source).unwrap();

    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

    let findings: Vec<_> = diags
        .iter()
        .filter(|d| d.message.contains(ASSIGNMENT_TO_FINAL_LOCAL.template))
        .collect();
    assert_eq!(findings.len(), 3, "{diags:?}");
    for d in findings {
        assert_eq!(&source[d.span.start..d.span.end], "x", "{d:?}");
    }
}

#[test]
fn const_local_and_top_level_final_are_not_final_local() {
    verify_diagnostic("void f() { const x = 1; x = 2; }", ASSIGNMENT_TO_CONST);
    verify_diagnostic("final int x = 1; void f() { x = 2; }", ASSIGNMENT_TO_FINAL);
}

#[test]
fn pattern_assignment_checks_local_write_flow() {
    let cases = [
        (
            "int f(){final a=1;(a,)=(2,);return a;}",
            "assignment_to_final_local",
            1,
        ),
        (
            "int f(){final int a;(a,)=(1,);(a,)=(2,);return a;}",
            "assignment_to_final_local",
            1,
        ),
        (
            "int f(bool b){final int a;if(b)a=1;(a,)=(2,);return a;}",
            "assignment_to_final_local",
            1,
        ),
        (
            "int f(){late final int a;a=1;(a,)=(2,);return a;}",
            "late_final_local_already_assigned",
            1,
        ),
        (
            "int f(){late final int a=1;(a,)=(2,);return a;}",
            "late_final_local_already_assigned",
            1,
        ),
        (
            "int f(){final a=1;var b=0;(b,(a,))=(2,(3,));return a+b;}",
            "assignment_to_final_local",
            1,
        ),
        (
            "int f(){final a=1;[a]=[2];return a;}",
            "assignment_to_final_local",
            1,
        ),
        (
            "int f(){final int a;(a,a)=(1,2);return a;}",
            "assignment_to_final_local",
            1,
        ),
        (
            "int f(){final int a;(a,)=(a=1,);return a;}",
            "assignment_to_final_local",
            1,
        ),
        ("int f(){final int a;(a,)=(2,);return a;}", "", 0),
        ("int f(){late final int a;(a,)=(2,);return a;}", "", 0),
        ("int f(){var a=1;(a,)=(2,);return a;}", "", 0),
        // SDK 3.6.2's analyzer omits this error, but its compiler crashes on the
        // same invalid program. Keep the ordinary const-write restriction.
        (
            "int f(){const a=1;(a,)=(2,);return a;}",
            "assignment_to_const",
            1,
        ),
        (
            "int f(){int a()=>1;(a,)=(()=>2,);return a();}",
            "pattern_assignment_not_local_variable",
            1,
        ),
    ];
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    for ((source, expected, count), decoration) in cases
        .into_iter()
        .flat_map(|case| [false, true].map(|decoration| (case, decoration)))
    {
        let mut interner = Interner::new();
        let path = tmp.path().join("main.dart");
        fs::write(&path, source).unwrap();
        let (prog, _) = load_lenient(&path, &sdk, None, &mut interner);
        let mut table = TypeTable::new();
        table.preserve_decoration = decoration;
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
        let writes: Vec<_> = diags
            .iter()
            .filter(|d| {
                d.code.is_some_and(|c| {
                    matches!(
                        c.info().name,
                        "assignment_to_final_local"
                            | "late_final_local_already_assigned"
                            | "assignment_to_const"
                            | "pattern_assignment_not_local_variable"
                    )
                }) || d.message.starts_with(ASSIGNMENT_TO_FINAL_LOCAL.template)
                    || d.message.starts_with(ASSIGNMENT_TO_CONST.template)
            })
            .collect();
        assert_eq!(writes.len(), count, "{source}: {diags:?}");
        for d in writes {
            assert!(
                d.code.is_some_and(|c| c.info().name == expected)
                    || (expected == "assignment_to_final_local"
                        && d.message.starts_with(ASSIGNMENT_TO_FINAL_LOCAL.template))
                    || (expected == "assignment_to_const"
                        && d.message.starts_with(ASSIGNMENT_TO_CONST.template)),
                "{source}: {d:?}"
            );
            assert_eq!(&source[d.span.start..d.span.end], "a", "{source}: {d:?}");
            let expected_offset = if let Some(start) = source.find("(a,a)") {
                start + 3
            } else if let Some(start) = source.rfind("(a,") {
                start + 1
            } else {
                source.find("[a]").unwrap() + 1
            };
            assert_eq!(d.span.start, expected_offset, "{source}: {d:?}");
        }
    }
}

#[test]
fn analyzer_negatives_40_cases() {
    // 1. ARGUMENT_TYPE_NOT_ASSIGNABLE: passes String to int
    verify_diagnostic(
        "void f(int x) {} void main() { f('str'); }",
        ARGUMENT_TYPE_NOT_ASSIGNABLE,
    );

    // 2. ARGUMENT_TYPE_NOT_ASSIGNABLE: passes Object to String
    verify_diagnostic(
        "void f(String s) {} void main(Object o) { f(o); }",
        ARGUMENT_TYPE_NOT_ASSIGNABLE,
    );

    // 3. ARGUMENT_TYPE_NOT_ASSIGNABLE: int's + operator receives a String
    verify_diagnostic(
        "void main() { int a = 1; var b = a + 'x'; }",
        ARGUMENT_TYPE_NOT_ASSIGNABLE,
    );

    // 4. RETURN_OF_INVALID_TYPE: returns String from an int function
    verify_diagnostic("int f() { return 'not an int'; }", RETURN_OF_INVALID_TYPE);

    // 5. RETURN_OF_INVALID_TYPE: returns int from a String function
    verify_diagnostic("String f() { return 42; }", RETURN_OF_INVALID_TYPE);

    // 6. ASSIGNMENT_TO_FINAL_LOCAL: reassignment of a final variable
    verify_diagnostic(
        "void main() { final int x = 1; x = 2; }",
        ASSIGNMENT_TO_FINAL_LOCAL,
    );

    // 7. ASSIGNMENT_TO_FINAL_LOCAL: reassignment of an inferred final
    verify_diagnostic(
        "void main() { final x = 'a'; x = 'b'; }",
        ASSIGNMENT_TO_FINAL_LOCAL,
    );

    // 8. ASSIGNMENT_TO_FINAL_LOCAL: reassignment of a final parameter
    verify_diagnostic(
        "void main(final int x) { x = 3; }",
        ASSIGNMENT_TO_FINAL_LOCAL,
    );

    // 9. UNDEFINED_GETTER: access to a nonexistent getter on int
    verify_diagnostic(
        "void main() { int x = 1; var y = x.propriedadeInexistente; }",
        UNDEFINED_GETTER,
    );

    // 10. UNDEFINED_GETTER: access to a nonexistent getter on String
    verify_diagnostic(
        "void main() { String s = 'a'; var y = s.foo; }",
        UNDEFINED_GETTER,
    );

    // 11. UNDEFINED_METHOD: call to a nonexistent method on int
    verify_diagnostic(
        "void main() { int x = 1; x.metodoInexistente(); }",
        UNDEFINED_METHOD,
    );

    // 12. UNDEFINED_METHOD: call to a nonexistent method on String
    verify_diagnostic(
        "void main() { String s = 'hello'; s.bar(); }",
        UNDEFINED_METHOD,
    );

    // 13. UNDEFINED_SETTER: assignment to a nonexistent setter on int
    verify_diagnostic(
        "void main() { int x = 1; x.setterInexistente = 2; }",
        UNDEFINED_SETTER,
    );

    // 14. UNDEFINED_IDENTIFIER: undeclared variable
    verify_diagnostic(
        "void main() { var y = variavelTotalmenteInexistente; }",
        UNDEFINED_IDENTIFIER,
    );

    // 15. NOT_ENOUGH_POSITIONAL_ARGUMENTS: a function expecting 2 arguments gets 1
    verify_diagnostic(
        "void f(int a, int b) {} void main() { f(1); }",
        NOT_ENOUGH_POSITIONAL_ARGUMENTS,
    );

    // 16. NOT_ENOUGH_POSITIONAL_ARGUMENTS: a function expecting 1 argument gets 0
    verify_diagnostic(
        "void f(int a) {} void main() { f(); }",
        NOT_ENOUGH_POSITIONAL_ARGUMENTS,
    );

    // 17. EXTRA_POSITIONAL_ARGUMENTS: a function without arguments gets 1
    verify_diagnostic(
        "void f() {} void main() { f(1); }",
        EXTRA_POSITIONAL_ARGUMENTS,
    );

    // 18. EXTRA_POSITIONAL_ARGUMENTS: a 1-argument function gets 2
    verify_diagnostic(
        "void f(int a) {} void main() { f(1, 2); }",
        EXTRA_POSITIONAL_ARGUMENTS,
    );

    // 19. UNDEFINED_NAMED_PARAMETER: a nonexistent named parameter is passed
    verify_diagnostic(
        "void f({int? x}) {} void main() { f(nomeInexistente: 1); }",
        UNDEFINED_NAMED_PARAMETER,
    );

    // 20. UNDEFINED_NAMED_PARAMETER: a function without named ones gets a named one
    verify_diagnostic(
        "void f(int a) {} void main() { f(1, foo: 2); }",
        UNDEFINED_NAMED_PARAMETER,
    );

    // 21. MISSING_REQUIRED_ARGUMENT: a required named parameter is omitted
    verify_diagnostic(
        "void f({required int x}) {} void main() { f(); }",
        MISSING_REQUIRED_ARGUMENT,
    );

    // 22. DEFINITELY_UNASSIGNED: use of an uninitialized local
    verify_diagnostic(
        "void main() { int x; var y = x + 1; }",
        DEFINITELY_UNASSIGNED_VARIABLE,
    );

    // 23. DEFINITELY_UNASSIGNED: use in an if where only one branch assigns
    verify_diagnostic(
        "void main(bool c) { int x; if (c) { x = 1; } var y = x + 1; }",
        DEFINITELY_UNASSIGNED_VARIABLE,
    );

    // 24. REFERENCED_BEFORE_DECLARATION: local variable referenced before its line
    verify_diagnostic(
        "void main() { print(x); int x = 10; } void print(Object o) {}",
        REFERENCED_BEFORE_DECLARATION,
    );

    // 25. NON_BOOL_CONDITION: an if condition is int
    verify_diagnostic("void main() { if (42) {} }", NON_BOOL_CONDITION);

    // 26. NON_BOOL_CONDITION: a while condition is String
    verify_diagnostic("void main() { while ('loop') {} }", NON_BOOL_CONDITION);

    // 27. NON_BOOL_CONDITION: a do-while condition is int
    verify_diagnostic("void main() { do {} while (0); }", NON_BOOL_CONDITION);

    // 28. NON_BOOL_CONDITION: ternary operator with an int condition
    verify_diagnostic("void main() { var x = 1 ? 'a' : 'b'; }", NON_BOOL_CONDITION);

    // 29. INVALID_ASSIGNMENT: assignment of String to an int variable
    verify_diagnostic(
        "void main() { int x = 1; x = 'nao int'; }",
        INVALID_ASSIGNMENT,
    );

    // 30. INVALID_ASSIGNMENT: assignment of Object to an int variable
    verify_diagnostic(
        "void main(Object o) { int x = 1; x = o; }",
        INVALID_ASSIGNMENT,
    );

    // 31. EQUAL_ELEMENTS_IN_CONST_SET: const set with duplicate keys
    verify_diagnostic(
        "void main() { const s = {1, 1}; }",
        EQUAL_ELEMENTS_IN_CONST_SET,
    );

    // 32. EQUAL_KEYS_IN_CONST_MAP: const map with repeated keys
    verify_diagnostic(
        "void main() { const m = {'a': 1, 'a': 2}; }",
        EQUAL_KEYS_IN_CONST_MAP,
    );

    // 33. CONST_EVAL_THROWS_EXCEPTION: division by zero in a const
    verify_diagnostic(
        "void main() { const x = 1 ~/ 0; }",
        CONST_EVAL_THROWS_EXCEPTION,
    );

    // 34. CONST_INITIALIZED_WITH_NON_CONSTANT_VALUE: const with a non-const variable
    verify_diagnostic(
        "void main() { var a = 1; const b = a; }",
        CONST_INITIALIZED_WITH_NON_CONSTANT_VALUE,
    );

    // 35. UNNECESSARY_NON_NULL_ASSERTION: bang (!) on a type guaranteed non-null
    // (the analyzer does not use `invalid_null_aware_operator` for the `!`).
    verify_diagnostic(
        "void main() { int x = 1; var y = x!; }",
        UNNECESSARY_NON_NULL_ASSERTION,
    );

    // 36. INVALID_NULL_AWARE_OPERATOR: ?. on a non-null int
    verify_diagnostic(
        "void main() { int x = 1; var y = x?.toString(); }",
        INVALID_NULL_AWARE_OPERATOR,
    );

    // 37. UNNECESSARY_CAST: cast from int to int
    verify_diagnostic(
        "void main() { int x = 1; var y = x as int; }",
        UNNECESSARY_CAST,
    );

    // 38. UNNECESSARY_TYPE_CHECK_TRUE: an is Object test on int
    verify_diagnostic(
        "void main() { int x = 1; if (x is Object) {} }",
        UNNECESSARY_TYPE_CHECK_TRUE,
    );

    // 39. DEAD_CODE: code after an unconditional return
    verify_diagnostic("void main() { return; int x = 1; }", DEAD_CODE);

    // 40. DEAD_CODE: code after an unconditional throw
    verify_diagnostic("void main() { throw 'erro'; int x = 1; }", DEAD_CODE);
}

// ===========================================================================
// 3. Real SDK Bodies Type-Check (36 libraries)
// ===========================================================================

#[test]
#[ignore]
fn sdk_bodies_type_check() {
    let Some((_lib_dir, sdk)) = get_real_sdk() else {
        eprintln!("SDK 3.6.2 not available, skipping test.");
        return;
    };

    let tmp = tempdir().unwrap();
    let entry = tmp.path().join("main.dart");

    let mut imports = String::new();
    let mut lib_count = 0;
    for (name, lib) in &sdk.libraries {
        if lib.supported && !name.starts_with('_') {
            imports.push_str(&format!("import 'dart:{name}';\n"));
            lib_count += 1;
        }
    }
    imports.push_str("void main() {}\n");
    fs::write(&entry, &imports).unwrap();

    let mut interner = Interner::new();
    let (program, elements_diags) = load_lenient(&entry, &sdk, None, &mut interner);

    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, outline_diags) = resolve_outline(&program, &interner, &mut table, &core);

    let t0 = std::time::Instant::now();
    let (body_types, body_diags) =
        infer_program_bodies(&program, &interner, &mut table, &core, &mut outline);
    let time = t0.elapsed();

    let mut total_exprs = 0;
    let mut resolved_exprs = 0;
    for u in &body_types.units {
        total_exprs += u.expression_count();
        resolved_exprs += u.resolved_targets().count();
    }

    println!("============================================================");
    println!(" Dart SDK 3.6.2 Body Typing ({lib_count} libraries)");
    println!("============================================================");
    println!("Units (.dart):                  {}", program.units.len());
    println!("Typed expressions:              {}", total_exprs);
    println!(
        "Resolved expressions:           {} ({:.1}%)",
        resolved_exprs,
        (resolved_exprs as f64 / total_exprs as f64) * 100.0
    );
    println!("Unique types in TypeTable:      {}", table.len());
    println!("Inference time:                 {:.2?}", time);
    println!("Parser diagnostics:             {}", elements_diags.len());
    println!("Outline diagnostics:            {}", outline_diags.len());
    println!("Body diagnostics:               {}", body_diags.len());
    println!("============================================================");

    // Since the DDC emission, SDK bodies are not inferred (only the outline):
    // the tables of the SDK units stay empty and no warning comes from them.
    assert_eq!(total_exprs, 0, "SDK units do not get body inference");
    assert!(
        body_diags.is_empty(),
        "no body warning may come from the SDK: {}",
        body_diags.len()
    );
}

// ===========================================================================
// 4. Corpus Pub Tipa
// ===========================================================================

#[test]
#[ignore]
fn pub_corpus_type_checks() {
    let Some((_lib_dir, sdk)) = get_real_sdk() else {
        eprintln!("SDK 3.6.2 not available, skipping test.");
        return;
    };

    let pub_dir = PathBuf::from("references/pub");
    if !pub_dir.exists() {
        eprintln!("references/pub does not exist, skipping test.");
        return;
    }

    let Ok(entries) = fs::read_dir(&pub_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let pkg_path = entry.path();
        if !pkg_path.is_dir() {
            continue;
        }

        let lib_path = pkg_path.join("lib");
        if !lib_path.exists() {
            continue;
        }

        let Ok(files) = fs::read_dir(&lib_path) else {
            continue;
        };
        for f in files.flatten() {
            let p = f.path();
            if p.extension().is_some_and(|e| e == "dart") {
                let mut interner = Interner::new();
                let (prog, _) = load_lenient(&p, &sdk, None, &mut interner);
                let mut table = TypeTable::new();
                let core = CoreTypes::init(&mut table, &prog, &interner);
                let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
                let (body_types, _) =
                    infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

                let mut total_exprs = 0;
                for u in &body_types.units {
                    total_exprs += u.expression_count();
                }
                println!(
                    "Package {}: {} typed expressions",
                    pkg_path.file_name().unwrap().to_string_lossy(),
                    total_exprs
                );
                break;
            }
        }
    }
}

// ===========================================================================
// 5. new_sali Type-Checks (Frontend and Backend)
// ===========================================================================

#[test]
#[ignore]
fn new_sali_type_checks() {
    let Some((_lib_dir, sdk)) = get_real_sdk() else {
        eprintln!("SDK 3.6.2 not available, skipping test.");
        return;
    };

    let frontend_entry = PathBuf::from("C:/MyDartProjects/new_sali/frontend/web/main.dart");
    let backend_entry = PathBuf::from("C:/MyDartProjects/new_sali/backend/bin/server.dart");

    for (label, entry) in [("Frontend", frontend_entry), ("Backend", backend_entry)] {
        if !entry.exists() {
            eprintln!("{entry:?} not found, skipping {label}.");
            continue;
        }

        let pkg_cfg = entry
            .parent()
            .and_then(|p| p.parent())
            .map(|r| r.join(".dart_tool/package_config.json"));

        let mut interner = Interner::new();
        let (prog, _) = load_lenient(&entry, &sdk, pkg_cfg.as_deref(), &mut interner);
        let mut table = TypeTable::new();
        let core = CoreTypes::init(&mut table, &prog, &interner);
        let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
        let (body_types, _) =
            infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);

        let mut total_exprs = 0;
        let mut resolved_exprs = 0;
        for u in &body_types.units {
            total_exprs += u.expression_count();
            resolved_exprs += u.resolved_targets().count();
        }

        println!(
            "new_sali {label}: {} units, {} typed expressions, {} resolved",
            prog.units.len(),
            total_exprs,
            resolved_exprs
        );
        assert!(
            total_exprs > 0,
            "new_sali {label} must contain expressions in bodies"
        );
    }
}

/// Body diagnostics of a source over the simulated SDK.
fn diagnostics_of(source: &str) -> Vec<dartforge_diagnostics::Diagnostic> {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline).1
}

#[test]
fn inherited_member_uses_most_specific_declaration() {
    // `CompilationUnitElement implements UriReferencedElement implements
    // _ExistingElement implements Element`: the non-nullable `library` of
    // `_ExistingElement` overrides `Element`'s nullable one, declared earlier.
    let source = "library test; import 'dart:core';
        class Lib { int get n => 0; }
        abstract class Elem { Lib? get library; }
        abstract class Existe implements Elem { Lib get library; }
        abstract class Uri implements Existe {}
        abstract class Unit implements Uri, Elem {}
        int f(Unit u) => u.library.n;";
    let diags = diagnostics_of(source);
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn creation_of_non_class_name() {
    let source = "library test; import 'dart:core'; class C<T> { m() => new T(); } void f() { new A(); const B.x(); }";
    let diags = diagnostics_of(source);
    let creations: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.code
                .is_some_and(|c| c.info().name == "creation_with_non_type")
        })
        .map(|d| (&source[d.span.start..d.span.end], d.message.as_str()))
        .collect();
    assert_eq!(
        creations,
        vec![
            ("T", "The name 'T' isn't a class."),
            ("A", "The name 'A' isn't a class."),
            ("B.x", "The name 'x' isn't a class."),
        ],
        "{diags:?}"
    );
}

#[test]
fn imported_same_name_extensions_remain_applicable() {
    // `package:collection` and the analyzer each declare an
    // `IterableExtension`: the name conflicts, the members stay accessible.
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    fs::write(
        tmp.path().join("a.dart"),
        "library a; extension E on String { int get primeiro => 0; }",
    )
    .unwrap();
    fs::write(
        tmp.path().join("b.dart"),
        "library b; extension E on String { int get segundo => 0; }",
    )
    .unwrap();
    let main_dart = tmp.path().join("main.dart");
    fs::write(
        &main_dart,
        "library test; import 'dart:core'; import 'a.dart'; import 'b.dart'; int f(String s) => s.primeiro + s.segundo;",
    )
    .unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn cases_sharing_body_and_irrefutable_case_assign() {
    // Join variable of `case`s that share the body (dart_style), and a
    // `case _:` that makes the no-match exit unreachable.
    let source = "library test; import 'dart:core';
        class A { int? i; int? j; }
        int f(Object o) {
          switch (o) {
            case A a when a.i != null:
            case A a when a.j != null:
              return a.i ?? 0;
          }
          return 0;
        }
        int g(Object o) {
          int x;
          switch (o) {
            case int _:
              x = 1;
            case _:
              x = 0;
          }
          return x;
        }";
    let diags = diagnostics_of(source);
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn static_member_through_instance() {
    let source = "library test; import 'dart:core'; class C { static void a() {} static int get g => 0; } void f(C c) { c.a(); c.g; }";
    let diags = diagnostics_of(source);
    let v: Vec<_> = diags
        .iter()
        .map(|d| (&source[d.span.start..d.span.end], d.message.as_str()))
        .collect();
    assert_eq!(
        v,
        vec![
            (
                "a",
                "The static method 'a' can't be accessed through an instance."
            ),
            (
                "g",
                "The static getter 'g' can't be accessed through an instance."
            ),
        ],
        "{diags:?}"
    );
}

#[test]
fn creation_via_alias_infers_nested_argument_from_context() {
    // The context constrains the alias's parameter inside List<X>, both in
    // the implicit creation and in new and the named constructor.
    let source = "library test; import 'dart:core';
        class C<X> { C(); C.nome(); }
        typedef D<X> = C<List<X>>;
        C<List<int>> implicita() => D();
        C<List<int>> explicita() => new D();
        C<List<int>> nomeada() => D.nome();
        C<List<int>> nomeadaExplicita() => new D.nome();
        C<List<String>> outroContexto() => D();";
    let diags = diagnostics_of(source);
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn creation_via_alias_with_written_argument_keeps_incompatible_type() {
    // Written arguments prevail over the context; inferring dynamic would
    // hide the incompatibility that this case needs to keep.
    let source = "library test; import 'dart:core';
        class C<X> { C(); C.nome(); }
        typedef D<X> = C<List<X>>;
        C<List<String>> f() => D<int>();
        C<List<String>> g() => D<int>.nome();";
    let diags = diagnostics_of(source);
    assert_eq!(diags.len(), 2, "{diags:?}");
    for d in &diags {
        assert!(
            d.message.contains("C<List<int>>") && d.message.contains("C<List<String>>"),
            "{d:?}"
        );
    }
}

#[test]
fn constant_in_case_and_promotion_on_rhs_of_if_null() {
    // `case _k:` reads the constant (it does not declare `_k` without a
    // value); `o ??= a!` does not promote `a` after the statement (the right
    // side may not run).
    let source = "library test; import 'dart:core';
        const _k = 1;
        int g(int t) {
          switch (t) {
            case _k:
              return _k;
          }
          return t;
        }
        int? h(int? a) {
          int? o;
          o ??= a!;
          return a!;
        }";
    let diags = diagnostics_of(source);
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn type_arguments_out_of_bounds() {
    // `C<Object>` and the alias `F<Object>` violate `X extends num`;
    // `C<dynamic>` is super-bounded (the inverted `C<Never>` fits); `C<int>`
    // fits; `extends` does not accept super-bounded. The bound of the
    // typedef's parameter must be resolved in the outline.
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    let source = "library test; import 'dart:core';
        class C<X extends num> {}
        typedef F<X extends num> = X Function();
        class D extends C<dynamic> {}
        void f() { C<Object> a; F<Object> b; C<int> c; C<dynamic> d; }";
    fs::write(&main_dart, source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let unit = prog.library(prog.entry.unwrap()).units[0];
    let diags = dartforge_types::bound_checks::arguments_out_of_bounds(
        &prog, &interner, &mut table, &core, &outline, None, unit,
    );
    let v: Vec<(&str, &str)> = diags
        .iter()
        .map(|d| (&source[d.span.start..d.span.end], d.message.as_str()))
        .collect();
    assert_eq!(
        v,
        vec![
            (
                "dynamic",
                "'dynamic' doesn't conform to the bound 'num' of the type parameter 'X'."
            ),
            (
                "Object",
                "'Object' doesn't conform to the bound 'num' of the type parameter 'X'."
            ),
            (
                "Object",
                "'Object' doesn't conform to the bound 'num' of the type parameter 'X'."
            ),
        ],
        "{diags:?}"
    );
}

#[test]
fn void_result_use() {
    // Argument, initializer and condition with a `void` value: the analyzer
    // reports `use_of_void_result` (at the name, in a function invocation),
    // not `argument_type_not_assignable`/`invalid_assignment`.
    // `void v = f();` and `f();` as a statement are allowed.
    let source = "library test; import 'dart:core';
        void f() {}
        void g(Object? o) {}
        void h(void x) {
          g(f());
          Object? y = f();
          void v = f();
          f();
          if (x) {}
        }";
    let diags = diagnostics_of(source);
    let v: Vec<(&str, &str)> = diags
        .iter()
        .map(|d| {
            (
                &source[d.span.start..d.span.end],
                d.code.map_or("", |c| c.info().name),
            )
        })
        .collect();
    assert_eq!(
        v,
        vec![
            ("f", "use_of_void_result"),
            ("f", "use_of_void_result"),
            ("x", "use_of_void_result")
        ],
        "{diags:?}"
    );
}

// ===========================================================================
// Inference rules measured against the oracle (analyzer 3.6.2), with the real
// SDK: the displayed type of an expression, as in the corpus dump.
// ===========================================================================

/// `(snippet, ty)` of each expression of `source`, in code order (with the
/// real SDK; `None` without it). The types come out as in the corpus dump.
fn types_with_sdk(source: &str) -> Option<Vec<(String, String)>> {
    let (_, sdk) = get_real_sdk()?;
    let tmp = tempdir().unwrap();
    let main = tmp.path().join("main.dart");
    fs::write(&main, source).unwrap();
    let lines = std::thread::Builder::new()
        .stack_size(1 << 28)
        .spawn(move || {
            let d = dartforge_types::dump::dump(&main, &sdk, None);
            d.units.into_iter().next().expect("dumped unit").lines
        })
        .unwrap()
        .join()
        .unwrap();
    // ASCII source: UTF-16 offsets = byte offsets.
    Some(
        lines
            .into_iter()
            .map(|l| (source[l.offset..l.offset + l.length].to_string(), l.ty))
            .collect(),
    )
}

/// Type of the `n`-th (from 0) expression whose text is `snippet`.
fn type_of<'a>(types: &'a [(String, String)], snippet: &str, n: usize) -> &'a str {
    types
        .iter()
        .filter(|(t, _)| t == snippet)
        .nth(n)
        .map(|(_, ty)| ty.as_str())
        .unwrap_or_else(|| panic!("expression `{snippet}` #{n} not found in {types:?}"))
}

#[test]
fn override_inherits_inferred_type_of_untyped_field() {
    // Override inference over a field without a written type: the field's
    // type only exists after the initializer's inference, and the
    // overriding getter and setter inherit it (also as the body's context).
    let Some(t) = types_with_sdk(
        "class A { var lista = [1.5]; var n = 1; }
class B extends A {
  @override get lista => [];
  @override set n(v) { print(v); }
}
void f(B b) { print(b.lista); }",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "[]", 0), "List<double>");
    assert_eq!(type_of(&t, "v", 0), "int");
    assert_eq!(type_of(&t, "b.lista", 0), "List<double>");
}

#[test]
fn instantiation_to_bounds_follows_dependencies_and_written_bound() {
    // A raw `A<T extends U, U extends num>` is `A<num, num>`; a written
    // `Object?` is a bound (not the implicit one, which becomes `dynamic`)
    // and appears in the display.
    let Some(t) = types_with_sdk(
        "class A<T extends U, U extends num> {}
class O<T extends Object?> {}
class P<T> {}
void g<T, U extends Object?>(T t, U u) {}
void f() { A a = A(); var o = O(); var p = P(); print([a, o, p, g]); }",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "A()", 0), "A<num, num>");
    assert_eq!(type_of(&t, "O()", 0), "O<Object?>");
    assert_eq!(type_of(&t, "P()", 0), "P<dynamic>");
    assert_eq!(
        type_of(&t, "g", 0),
        "void Function<T, U extends Object?>(T, U)"
    );
}

#[test]
fn horizontal_inference_follows_dependencies_between_closures() {
    // `c` fixes T; `b` depends on T and fixes U; `a` depends on U: the order
    // is c, b, a, not the text order.
    let Some(t) = types_with_sdk(
        "V h<T, U, V>(V Function(U) a, U Function(T) b, T c) => a(b(c));
void f() { var r = h((u) => u.isEven, (t) => t * 2, 1); print(r); }",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "(u) => u.isEven", 0), "bool Function(int)");
    assert_eq!(type_of(&t, "(t) => t * 2", 0), "int Function(int)");
    assert_eq!(type_of(&t, "r", 0), "bool");
}

#[test]
fn generator_without_yield_and_empty_return_like_analyzer_3_6_2() {
    // A generator without `yield` or `return`: element `dynamic`; `return;`
    // in a generator contributes `Null` (the 3.6.2 rule, before the 2024-12
    // change).
    let Some(t) = types_with_sdk(
        "void f() {
  var c = () sync* {};
  var d = () sync* { yield 1; return; };
  var e = () async* { yield 1; };
  print([c, d, e]);
}",
    ) else {
        return;
    };
    assert_eq!(
        type_of(&t, "() sync* {}", 0),
        "Iterable<dynamic> Function()"
    );
    assert_eq!(
        type_of(&t, "() sync* { yield 1; return; }", 0),
        "Iterable<int?> Function()"
    );
    assert_eq!(
        type_of(&t, "() async* { yield 1; }", 0),
        "Stream<int> Function()"
    );
}

#[test]
fn if_null_with_non_completing_rhs_promotes_lhs() {
    // `y ?? (throw 0)`: on the branch where `y` is not null it is promoted;
    // the other does not complete, so `y` stays promoted afterwards. With a
    // right side that completes, nothing is promoted.
    let Some(t) = types_with_sdk(
        "void f(int? y, int? w) {
  var z = y ?? (throw 0);
  print([z, y]);
  var k = w ?? 0;
  print([k, w]);
}",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "y", 1), "int");
    assert_eq!(type_of(&t, "[z, y]", 0), "List<int>");
    assert_eq!(type_of(&t, "w", 1), "int?");
}

#[test]
fn completing_finally_carries_promotions_past_try() {
    // `attachFinally`: the `finally`'s promotions hold after the `try`, and
    // what the `finally` writes keeps its state.
    let Some(t) = types_with_sdk(
        "void f(Object o, int? x) {
  try { print(0); } finally { o as int; }
  print(o);
  try { print(1); } finally { x = 1; }
  print(x);
}",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "o", 1), "int");
    assert_eq!(type_of(&t, "x", 1), "int");
}

#[test]
fn member_from_different_interfaces_uses_most_specific_signature() {
    // Combined member signature: between `num get v` (I1) and `int get v`
    // (I2), the one whose type is a subtype of all the others wins, not the
    // first in the lookup.
    let Some(t) = types_with_sdk(
        "abstract class I1 { num get v; }
abstract class I2 { int get v; }
abstract class J implements I1, I2 {}
abstract class K implements I2, I1 {}
void f(J j, K k) { print([j.v, k.v]); }",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "j.v", 0), "int");
    assert_eq!(type_of(&t, "k.v", 0), "int");
}

#[test]
fn property_access_on_never_receiver() {
    // analyzer 3.6.2: `id.x` (PrefixedIdentifier) with `id: Never` is
    // `Never`; `failure().x` (PropertyAccess) only looks in `Object`: an
    // `Object` member has its type, another name gets the recovery type
    // `InvalidType`.
    let Some(t) = types_with_sdk(
        "Never falha() => throw 0;
void f(bool b, Never n) {
  if (b) print(falha().x);
  if (b) print(falha().hashCode);
  if (b) print(n.x);
}",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "falha().x", 0), "InvalidType");
    assert_eq!(type_of(&t, "falha().hashCode", 0), "int");
    assert_eq!(type_of(&t, "n.x", 0), "Never");
}

/// The `dead_code` fragments as the analyzer's `NullSafetyDeadCodeVerifier`
/// reports them: from the first unreachable node to the end of the basic
/// block (the last statement; in a constructor, its end), the whole
/// unreachable branch (`if (false) { … }`, the body of `while (false)`), and
/// the updates of a `for` whose body is unreachable. Checked against
/// `dart analyze` 3.6.2.
#[test]
fn dead_code_snippets_like_analyzer() {
    let tmp = tempdir().unwrap();
    let sdk = mock_sdk(tmp.path());
    let mut interner = Interner::new();
    let the_proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&the_proj_dir).unwrap();
    let main_dart = the_proj_dir.join("main.dart");
    let code = "void h() { for (int i = 0; false; i++) { print(i); } print(2); }\n\
        void k() { return; print(1); if (true) { print(2); } }\n\
        class A { A() { return; print(3); } }\n\
        void m(bool b) { if (false) { print(4); } else { print(5); } while (false) {} }\n\
        void print(Object? o) {}\n";
    let source = format!("library test_neg;\nimport 'dart:core';\n{code}");
    fs::write(&main_dart, &source).unwrap();
    let (prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let mut snippets: Vec<&str> = diags
        .iter()
        .filter(|d| {
            d.message.contains(DEAD_CODE.template)
                || d.code.is_some_and(|c| c.info().name == "dead_code")
        })
        .map(|d| &source[d.span.start..d.span.end])
        .collect();
    snippets.sort();
    let mut expected = vec![
        "i++",
        "{ print(i); }",
        "print(1); if (true) { print(2); }",
        "print(3); }",
        "{ print(4); }",
        "{}",
    ];
    expected.sort();
    assert_eq!(snippets, expected, "{diags:?}");
}

/// A signature omitted in an augmentation: the types come from the augmented
/// declaration. Analyzer 3.13.4 (`augmentations`, `enhanced-parts`) reports
/// exactly these four errors; without the inheritance, `f`, `g` and `topo`
/// would be `dynamic` and nothing would be reported. (The 3.13.4 CFE does not
/// inherit: it compiles and fails at runtime, a divergence recorded in
/// docs/AUGMENTATIONS.md.)
#[test]
fn augmentation_inherits_omitted_types() {
    let tmp = tempdir().unwrap();
    let mut sdk = mock_sdk(tmp.path());
    sdk.experiments
        .push(dartforge_frontend::features::Feature::Augmentations);
    sdk.experiments
        .push(dartforge_frontend::features::Feature::EnhancedParts);
    let mut interner = Interner::new();
    let the_proj = tmp.path().join("proj");
    fs::create_dir_all(&the_proj).unwrap();
    let principal = "part 'p.dart';\n\
        class C {\n  String f(int x);\n  int get g;\n}\n\
        List<int> topo(int n);\n\
        void main() {\n  int a = C().f(3);\n  C().f('x');\n  String b = C().g;\n  String c = topo(1);\n}\n";
    fs::write(the_proj.join("main.dart"), principal).unwrap();
    fs::write(
        the_proj.join("p.dart"),
        "part of 'main.dart';\naugment class C {\n  augment f(x) => 'v';\n  augment get g => 41;\n}\naugment topo(n) => <int>[];\n",
    )
    .unwrap();
    let (prog, load_diags) = load_lenient(&the_proj.join("main.dart"), &sdk, None, &mut interner);
    assert!(
        load_diags.iter().all(|d| !d.message.contains("augment")),
        "{load_diags:?}"
    );
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let snippet = |d: &dartforge_diagnostics::Diagnostic| {
        principal
            .get(d.span.start..d.span.end)
            .unwrap_or("")
            .to_string()
    };
    // The analyzer's code, or the `types::codes` template (the parity bridge
    // converts one into the other).
    let code = |d: &dartforge_diagnostics::Diagnostic| match d.code.map(|c| c.info().name) {
        Some(n) => n,
        None if d.message.starts_with(INVALID_ASSIGNMENT.template) => "invalid_assignment",
        None if d.message.starts_with(ARGUMENT_TYPE_NOT_ASSIGNABLE.template) => {
            "argument_type_not_assignable"
        }
        None => "",
    };
    let mut findings: Vec<(String, String)> = diags
        .iter()
        .filter(|d| {
            matches!(
                code(d),
                "invalid_assignment" | "argument_type_not_assignable"
            )
        })
        .map(|d| (code(d).to_string(), snippet(d)))
        .collect();
    findings.sort();
    assert_eq!(
        findings,
        vec![
            (
                "argument_type_not_assignable".to_string(),
                "'x'".to_string()
            ),
            ("invalid_assignment".to_string(), "C().f(3)".to_string()),
            ("invalid_assignment".to_string(), "C().g".to_string()),
            ("invalid_assignment".to_string(), "topo(1)".to_string()),
        ],
        "{diags:?}"
    );
}

/// `C` and `C.new` are the same constructor, also for an augmentation: each of the two
/// spellings augments the other, as `dart analyze` 3.14.5 says (`augmentations`,
/// `enhanced-parts`).
#[test]
fn augmentation_of_a_constructor_written_as_new() {
    let tmp = tempdir().unwrap();
    let mut sdk = mock_sdk(tmp.path());
    sdk.experiments
        .push(dartforge_frontend::features::Feature::Augmentations);
    sdk.experiments
        .push(dartforge_frontend::features::Feature::EnhancedParts);
    let mut interner = Interner::new();
    let the_proj = tmp.path().join("proj");
    fs::create_dir_all(&the_proj).unwrap();
    fs::write(
        the_proj.join("main.dart"),
        "part 'p.dart';\nclass A {\n  A(int x);\n}\nclass B {\n  B.new(int x);\n}\nvoid main() {\n  A(1);\n  B(1);\n}\n",
    )
    .unwrap();
    fs::write(
        the_proj.join("p.dart"),
        "part of 'main.dart';\naugment class A {\n  augment A.new(int x) {}\n}\naugment class B {\n  augment B(int x) {}\n}\n",
    )
    .unwrap();
    let (_, load_diags) = load_lenient(&the_proj.join("main.dart"), &sdk, None, &mut interner);
    assert!(
        load_diags.iter().all(|d| !d.message.contains("augment")),
        "{load_diags:?}"
    );
}

/// Enum augmentation: new values (after those of the declaration), instance
/// and static members. `dart analyze` 3.13.4 (`augmentations`,
/// `enhanced-parts`) reports nothing on this program; here neither, and the
/// types come out as its own (`int n = Cor.values.length` without an error;
/// `String s = Cor.azul.index` is `invalid_assignment`, as there). The 3.13.4
/// CFE rejects enum augmentation ("already declared"): no runtime oracle.
#[test]
fn enum_augmentation_adds_values_and_members() {
    let tmp = tempdir().unwrap();
    let mut sdk = mock_sdk(tmp.path());
    sdk.experiments
        .push(dartforge_frontend::features::Feature::Augmentations);
    sdk.experiments
        .push(dartforge_frontend::features::Feature::EnhancedParts);
    let mut interner = Interner::new();
    let the_proj = tmp.path().join("proj");
    fs::create_dir_all(&the_proj).unwrap();
    let principal = "part 'p.dart';\n\
        enum Cor {\n  vermelho('v'),\n  verde('g');\n  const Cor(this.sigla);\n  final String sigla;\n}\n\
        void main() {\n  int n = Cor.values.length;\n  String m = Cor.azul.maiuscula;\n  Cor c = Cor.porSigla('g');\n  String s = Cor.azul.index;\n}\n";
    fs::write(the_proj.join("main.dart"), principal).unwrap();
    fs::write(
        the_proj.join("p.dart"),
        "part of 'main.dart';\naugment enum Cor {\n  azul('b');\n  String get maiuscula => sigla;\n  static Cor porSigla(String s) => Cor.verde;\n}\n",
    )
    .unwrap();
    let (prog, load_diags) = load_lenient(&the_proj.join("main.dart"), &sdk, None, &mut interner);
    assert!(
        load_diags.iter().all(|d| !d.message.contains("augment")),
        "{load_diags:?}"
    );
    let color_class = prog
        .classes
        .iter()
        .find(|c| interner.resolve(c.name) == "Cor")
        .expect("Cor");
    let values: Vec<&str> = color_class
        .enum_constants
        .iter()
        .map(|v| interner.resolve(prog.variable(*v).name))
        .collect();
    assert_eq!(values, vec!["vermelho", "verde", "azul"]);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let (_, diags) = infer_program_bodies(&prog, &interner, &mut table, &core, &mut outline);
    let errors: Vec<String> = diags
        .iter()
        .filter(|d| d.severity == dartforge_diagnostics::Severity::Error)
        .map(|d| {
            format!(
                "{} @ {}",
                d.message,
                principal.get(d.span.start..d.span.end).unwrap_or("?")
            )
        })
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    // `invalid_assignment` comes out with the analyzer's code and text.
    assert!(
        errors[0]
            .starts_with("A value of type 'int' can't be assigned to a variable of type 'String'.")
            && errors[0].ends_with("@ Cor.azul.index"),
        "{errors:?}"
    );
}

#[test]
fn switch_on_nullable_sealed_is_exhaustive() {
    // `isAlwaysExhaustive` ignores the `?`: `case var y?` and `case null`
    // cover the `S?` of a `sealed` class, and `r` is assigned after the
    // `switch` (the `fieldType` of analyzer 7.7.1's `ast_builder.dart`).
    let source = "library test; import 'dart:core';
        sealed class S {}
        class A extends S {}
        String f(S? x) {
          String r;
          switch (x) {
            case var y?: r = 'a';
            case null: r = 'n';
          }
          return r;
        }";
    let diags = diagnostics_of(source);
    assert!(
        !diags
            .iter()
            .any(|d| d.message.contains("is read before it is assigned")),
        "{diags:?}"
    );
}

#[test]
fn an_underscore_that_binds_nothing_is_an_undefined_name() {
    let source =
        "void f(int _) { final int _ = 1; use(_); _ = 2; use(zz); } void use(Object? o) {}";
    let diags = diagnostics_of(source);
    let mut at: Vec<&str> = diags
        .iter()
        .filter(|d| d.message.contains("Nome indefinido"))
        .map(|d| &source[d.span.start..d.span.end])
        .collect();
    at.sort_unstable();
    assert_eq!(at, ["_", "_", "zz"], "{diags:?}");
}

#[test]
fn wildcard_of_representation_type_covers_extension_type() {
    // `promoteForPattern` compares extension type erasures: `int _` matches
    // every `E`, so `j` is assigned after the `switch`
    // (tests/language/extension_type/fully_covers_test.dart).
    let source = "library test; import 'dart:core';
        extension type E(int i) {}
        void use(Object? o) {}
        void f(E e) {
          int j;
          switch (e) {
            case int _: j = 0;
          }
          use(j);
        }";
    let diags = diagnostics_of(source);
    assert!(
        !diags
            .iter()
            .any(|d| d.message.contains("is read before it is assigned")),
        "{diags:?}"
    );
}

/// Body and constant (`const_eval::verify`) diagnostics of a source over the
/// SDK 3.6.2, or `None` (the test skips) when it is not available.
fn constant_diagnostics_of(source: &str) -> Option<Vec<dartforge_diagnostics::Diagnostic>> {
    diagnostics_in_mode(source, false, false, AnalyzerReference::V3_6)
}

#[test]
fn enum_values_are_constant_during_inference() {
    let diags = diagnostics_of(
        "enum Flag { off, on }
         typedef State = Flag;
         extension Ext on Flag { static Flag first() => Flag.off; }
         void f() {
           const first = Ext.first;
           const all = Flag.values;
           const nested = [State.values, [Flag.on]];
           const map = {'flags': Flag.values};
         }",
    );
    assert!(diags.is_empty(), "{diags:?}");
    let diags = diagnostics_of(
        "enum E { a, b; static const all = values; }
         enum G<T> { x<int>(1); const G(this.v); final T v; static const all = [values]; }
         typedef S = E;
         class A { final Object o; const A(this.o); const A.named({this.o = E.values}); }
         class B extends A {
           final List<E> l;
           const B([List<E> l = S.values]) : l = l, super(E.values);
           const B.redirect() : this(S.values);
         }
         @A(E.values)
         extension type const X(List<E> v) { static const all = X(E.values); }
         const spread = [...E.values], sets = {...E.values}, maps = {E.values: S.values};
         const elements = [if (sets != maps) ...G.values else ...E.values];
         const cond = sets != maps ? E.values : S.values, same = identical(E.values, S.values);
         const rec = (E.values, name: G.values), typed = <List<E>>[E.values];
         String f([List<E> l = E.values]) => '$l';
         void g(Object o) { switch (o) { case E.values: print(f()); } }",
    );
    assert!(diags.is_empty(), "{diags:?}");
}

/// `E.values` and a value without arguments of a generic enum mention no
/// parameter of the enum: bounds for the list, the inferred creation `E()` for
/// the value.
#[test]
fn values_of_a_generic_enum_are_instantiated_to_bounds() {
    let source = "enum G<T extends num> {
          x(1), y<double>(2.5), z;
          const G([this.v]);
          final T? v;
          static const all = values;
          static final inferred = values;
          static List<G<num>> get mine => values;
          void look() { var l = values; l = [G.x]; }
        }
        enum U<T> { a, b(); const U(); }
        enum D<T, S extends List<T>> { raw }
        class K {
          final G<int> one;
          final List<G<num>> all;
          const K(this.one, [this.all = G.values]);
        }
        const c = G.values;
        const List<G<num>> typed = [G.x, G.y, G.z];
        const Map<G<int>, int> keys = {G.x: 1};
        const k = K(G.x);
        void main() {
          var l = G.values;
          l = [G.y];
          final num? v = l.first.v;
          List<U<dynamic>> u = U.values;
          D<dynamic, List<Object?>> d = D.raw;
          print([v, u, d]);
        }";
    let diags = diagnostics_of(source);
    assert!(diags.is_empty(), "{diags:?}");
    if let Some(diags) = constant_diagnostics_of(source) {
        assert!(diags.is_empty(), "{diags:?}");
    }
    let diags = diagnostics_of(
        "enum G<T extends num> { x(1); const G(this.v); final T v; List<G<T>> get l => values; }
         enum H<T extends num, U extends Map<T, U>?> { raw }",
    );
    assert_eq!(
        code_names(&diags),
        [
            "return_of_invalid_type",
            "type_argument_not_matching_bounds"
        ],
        "{diags:?}"
    );
}

#[test]
fn enum_constants_and_sdk_constants_in_const_contexts() {
    let source = "import 'dart:math' as math;
        import 'dart:core';
        import 'dart:core' as core;
        enum Flag {
          off(0), on(1);
          const Flag(this.code);
          final int code;
          static const all = values;
        }
        typedef State = Flag;
        const states = State.values;
        class Holder {
          static const items = Flag.values;
          final List<Flag> flags;
          final List<Flag> other;
          const Holder([this.flags = State.values]) : other = Flag.values;
        }
        void main() {
          const local = [State.on, Flag.all, Holder.items, states, Holder()];
          const sdk = [core.Duration.secondsPerMinute, DateTime.january, math.pi];
          print([local, sdk]);
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn written_getters_and_unknown_enum_members_are_not_constants() {
    let source = "class Source { static int get values => 1; }
        enum Flag { on, off }
        void f() { const a = Source.values; const b = Flag.absent; }";
    let diags = diagnostics_of(source);
    assert!(
        diags.iter().any(|d| {
            d.message == CONST_INITIALIZED_WITH_NON_CONSTANT_VALUE.template
                && &source[d.span.start..d.span.end] == "Source.values"
        }),
        "{diags:?}"
    );
    assert!(
        code_names(&diags).contains(&"undefined_enum_constant"),
        "{diags:?}"
    );
}

#[test]
fn constant_modern_null_aware_elements_omit_null_values() {
    let source = "// @dart=3.13\n
        const int? absent = null;
        const int? present = 4;
        const list = <int>[?absent, ?present];
        const set = <int>{?absent, ?present};
        const map = <String, int>{?null: 1, 'a': ?absent, 'a': ?present};
        class Key {
          const Key();
          bool operator ==(Object other) => true;
          int get hashCode => 0;
        }
        const omitted = <Key, int>{const Key(): ?absent};
        void main() { print([list, set, map, omitted]); }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    // The value of an entry whose key is always null is never read (the analyzer
    // of Dart 3.14.5 says the same).
    let unread = source.find("1, 'a'").unwrap();
    let [dead] = &diags[..] else {
        panic!("{diags:?}");
    };
    assert_eq!(dead.message, DEAD_CODE.template);
    assert_eq!((dead.span.start, dead.span.end), (unread, unread + 1));
    let inserted = source.replace("const Key(): ?absent", "const Key(): 1");
    let diags = constant_diagnostics_of(&inserted).unwrap();
    assert!(
        code_names(&diags).contains(&"const_map_key_not_primitive_equality"),
        "{diags:?}"
    );
}

#[test]
fn constant_modern_null_aware_entries_keep_other_operand_checks() {
    for (entry, expected) in [
        ("?null: 'wrong'", "map_value_type_not_assignable"),
        ("1: ?null", "map_key_type_not_assignable"),
        ("?null: runtimeValue()", "const_eval_method_invocation"),
    ] {
        let source = format!(
            "// @dart=3.13\nint runtimeValue() => 1;\n\
             const map = <String, int>{{{entry}}};\nvoid main() {{ print(map); }}"
        );
        let Some(diags) = constant_diagnostics_of(&source) else {
            return;
        };
        assert!(code_names(&diags).contains(&expected), "{entry}: {diags:?}");
    }
}

#[test]
fn constant_creation_through_a_mixin_application() {
    let classes = "
        class C {
          final int n;
          const C(this.n);
          const C.optional([this.n = 1]);
          C.plain(this.n);
          const factory C.made(int n) = C;
        }
        mixin M { int get twice => 2; }
        mixin Field { final int field = 1; }
        class E = C with M;
        class F = C with Field;
        class G = F with M;
        int runtimeValue() => 1;
        void main() { print(value); }";
    for (creation, expected) in [
        ("E(1)", None),
        ("E.new(1)", None),
        ("E.optional()", None),
        ("E.optional(2)", None),
        ("const E(1)", None),
        ("E.plain(1)", Some("const_with_non_const")),
        ("F(1)", Some("const_with_non_const")),
        ("G(1)", Some("const_with_non_const")),
        ("E(runtimeValue())", Some("const_eval_method_invocation")),
        ("E.made(1)", Some("undefined_method")),
    ] {
        let source = format!("const value = {creation};{classes}");
        let Some(diags) = constant_diagnostics_of(&source) else {
            return;
        };
        match expected {
            None => assert!(diags.is_empty(), "{creation}: {diags:?}"),
            Some(code) => assert!(code_names(&diags).contains(&code), "{creation}: {diags:?}"),
        }
    }
}

/// The analyzer reports the missing argument in the constant too, only for a
/// forwarded constructor; the compilers do not (`TypeTable::for_compile`).
#[test]
fn missing_argument_of_a_forwarded_constant_constructor() {
    let classes = "
        class C {
          final int n;
          const C(this.n);
          const C.named(int a, {required int b, int c = 1}) : n = a;
          const C.optional([this.n = 3]);
        }
        mixin M {}
        class E = C with M;
        void main() { print(value); }";
    for (creation, invalid) in [
        ("E()", true),
        ("const E()", true),
        ("E.named(1)", true),
        ("E.named(b: 2)", true),
        ("const E.named(1)", true),
        ("E.named(1, b: 2)", false),
        ("const E.named(1, b: 2)", false),
        ("const E.optional()", false),
        ("E.optional()", false),
        ("C()", false),
    ] {
        let source = format!("const value = {creation};{classes}");
        let Some(diags) = constant_diagnostics_of(&source) else {
            return;
        };
        let reported = code_names(&diags).contains(&"invalid_constant");
        assert_eq!(reported, invalid, "{creation}: {diags:?}");
    }
}

/// What a declaration gives to the initializer of a constant constructor: a
/// constructor and the `values` of an enum are constants for everyone, the
/// static methods that the analyzer of 3.6 refuses are constants for the later
/// ones and for the compilers, and nothing behind a deferred prefix is one, but
/// for the constructors, and later the types, in the analyzer (FE65). A getter
/// or a variable is not one either: the compilers, as the CFE, only say so where
/// a creation evaluates the initializer (FE117).
#[test]
fn constants_of_declarations_in_constant_initializers() {
    for (value, for_analyzer, for_later, for_compilers) in [
        ("C.st", true, true, true),
        ("C.st<int>", true, true, true),
        ("(C.st)", true, true, true),
        ("E.st", false, true, true),
        ("E.st<int>", false, true, true),
        ("(E.st)<int>", false, true, true),
        ("p.int.parse", false, true, true),
        ("p.identical", true, true, true),
        ("p.Object.new", true, true, true),
        ("p.DateTime.now", true, true, true),
        ("p.List<int>.filled", true, true, true),
        ("N.values", true, true, true),
        ("N.a", true, true, true),
        ("C.getter", false, false, true),
        ("C.variable", false, false, true),
        ("E.inst", false, false, false),
        ("d.pi", false, false, false),
        ("d.max", false, false, false),
        ("d.max<int>", false, false, false),
        ("d.Random.new", true, true, false),
        ("d.Random", false, true, false),
        ("1 + d.pi", false, false, false),
    ] {
        let source = format!(
            "import 'dart:core';
            import 'dart:core' as p;
            import 'dart:math' deferred as d;
            class C {{
              static T st<T>(T x) => x;
              static int get getter => 1;
              static int variable = 1;
            }}
            extension E on String {{
              static T st<T>(T x) => x;
              T inst<T>(T x) => x;
            }}
            enum N {{ a }}
            class H {{ const H() : f = {value}; final Object f; }}
            void main() {{ print(H().f); }}"
        );
        for (for_compile, reference, valid) in [
            (false, AnalyzerReference::V3_6, for_analyzer),
            (false, AnalyzerReference::V3_13, for_later),
            (true, AnalyzerReference::V3_6, for_compilers),
        ] {
            let mode = diagnostics_in_mode(&source, !for_compile, for_compile, reference);
            let Some(diags) = mode else { return };
            // The compilers may refuse it as a name that is not there, as the CFE.
            let refused = match for_compile {
                true => !diags.is_empty(),
                false => code_names(&diags).contains(&"invalid_constant"),
            };
            assert_eq!(
                refused, !valid,
                "{value}, {for_compile}, {reference:?}: {diags:?}"
            );
        }
        // The creation evaluates the initializer.
        let created = source.replace("print(H()", "print(const H()");
        let Some(diags) = diagnostics_in_mode(&created, false, true, AnalyzerReference::V3_6)
        else {
            return;
        };
        let constant = for_compilers && !matches!(value, "C.getter" | "C.variable");
        assert_eq!(diags.is_empty(), constant, "const H(), {value}: {diags:?}");
    }
}

/// The arguments of a redirecting factory's target written through an alias are
/// those of the alias (`dartLangSpec.tex`, "Type Aliases"). The CFE 3.6.2 and
/// 3.14.5 count the parameters of the class.
#[test]
fn arguments_of_an_alias_in_a_redirecting_factory() {
    let classes = "
        class R<A, B> extends S<B> { R(); R.n(); }
        class P<T> extends S<T> { P(); }
        class Q<T extends num> extends S<Never> { Q(); }
        typedef One<X> = R<List<X>, Never>;
        typedef Two<X, Y> = P<Never>;
        typedef Plain = P<Never>;
        typedef Small<X extends int> = Q<X>;
        void main() { S.f(); }";
    for (target, refused) in [
        ("One<int>", false),
        ("One<int>.n", false),
        ("One<int, int>", true),
        ("Two<int, int>", false),
        ("Two<int>", true),
        ("Plain", false),
        ("Plain<int>", true),
        ("Small<int>", false),
        ("R<int, Never>", false),
        ("R<int>", true),
    ] {
        let source = format!("class S<T> {{ S(); factory S.f() = {target}; }}{classes}");
        for analyzer in [false, true] {
            let Some(diags) =
                diagnostics_in_mode(&source, analyzer, false, AnalyzerReference::V3_6)
            else {
                return;
            };
            let codes = code_names(&diags);
            let found = codes.contains(&"wrong_number_of_type_arguments")
                || codes.contains(&"type_argument_not_matching_bounds");
            assert_eq!(found, refused, "{target}: {diags:?}");
            assert!(refused || diags.is_empty(), "{target}: {diags:?}");
        }
    }
}

#[test]
fn constant_modern_explicit_shorthand_constructor_defaults() {
    let source = "// @dart=3.13\n
        enum Choice { first, second }
        class Point { final int x; const Point.origin() : x = 0; }
        void use([Choice c = .second, Point p = const .origin()]) {}
        void main() { use(); }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
    let source = "// @dart=3.13\n
        class Point { Point.origin(); }
        void use([Point p = const .origin()]) {}
        void main() { use(); }";
    let diags = constant_diagnostics_of(source).unwrap();
    assert!(!diags.is_empty(), "non-const constructors must be rejected");
}

/// `B(super.x) : super.new();` is `: super()`. The analyzer 3.6.2 does not find `super.new` and
/// refuses every `super.x` (UP138); the front end and the analyzer 3.14.5 find it, and refuse only a
/// parameter that the super constructor does not have.
#[test]
fn super_parameters_with_a_written_super_new() {
    const MISSING: &str = "super_formal_parameter_without_associated_positional";
    for (super_parameters, parameters, for_analyzer, for_compilers) in [
        ("this.x", "super.x", 1, 0),
        ("this.x, [int y = 0]", "super.x, super.y", 2, 0),
        ("", "super.x", 1, 1),
        ("this.x", "super.x, super.y", 2, 1),
    ] {
        let source = format!(
            "class A {{\n  int x = 0;\n  A({super_parameters});\n}}\n\
             class B extends A {{\n  B({parameters}) : super.new();\n}}\n\
             void main() {{}}\n"
        );
        for (for_compile, reference, expected) in [
            (false, AnalyzerReference::V3_6, for_analyzer),
            (true, AnalyzerReference::V3_6, for_compilers),
            (false, AnalyzerReference::V3_13, for_compilers),
            (true, AnalyzerReference::V3_13, for_compilers),
        ] {
            let mode = diagnostics_in_mode(&source, !for_compile, for_compile, reference);
            let Some(found) = mode else { return };
            let names = code_names(&found);
            let missing = names.iter().filter(|n| **n == MISSING).count();
            assert_eq!(
                missing, expected,
                "for_compile {for_compile}: {source}{names:?}"
            );
            assert_eq!(names.len(), expected, "{source}{names:?}");
        }
        // Written as `super()`, both agree.
        let plain = source.replace("super.new()", "super()");
        for for_compile in [false, true] {
            let mode =
                diagnostics_in_mode(&plain, !for_compile, for_compile, AnalyzerReference::V3_6);
            let Some(found) = mode else { return };
            assert_eq!(code_names(&found).len(), for_compilers, "{plain}");
        }
    }
}

/// [`constant_diagnostics_of`] in the analyzer's mode (types keep their
/// decoration and the pattern flow applies, as in `dartforge analyze`).
fn analyzer_diagnostics_of(source: &str) -> Option<Vec<dartforge_diagnostics::Diagnostic>> {
    diagnostics_in_mode(source, true, false, AnalyzerReference::V3_6)
}

fn diagnostics_in_mode(
    source: &str,
    analyzer: bool,
    for_compile: bool,
    reference: AnalyzerReference,
) -> Option<Vec<dartforge_diagnostics::Diagnostic>> {
    let Some((_lib_dir, sdk)) = get_real_sdk() else {
        eprintln!("SDK 3.6.2 not available, skipping test.");
        return None;
    };
    let tmp = tempdir().unwrap();
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    fs::write(&main_dart, source).unwrap();
    let (mut prog, _) = load_lenient(&main_dart, &sdk, None, &mut interner);
    for unit in &mut prog.units {
        unit.reference = reference;
    }
    let mut table = TypeTable::new();
    table.preserve_decoration = analyzer;
    table.for_compile = for_compile;
    let core = CoreTypes::init(&mut table, &prog, &interner);
    let (mut outline, _) = resolve_outline(&prog, &interner, &mut table, &core);
    let entry = prog.entry.expect("the entry library");
    // As the native compiler: the entry library's bodies, with its locals.
    let (bodies, mut diags) = dartforge_types::infer_library_bodies_with_locals(
        &prog,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &[entry],
    );
    let constants = dartforge_types::const_eval::verify(
        &prog,
        &interner,
        &mut table,
        &core,
        &outline,
        &bodies,
        &[entry].into_iter().collect(),
        &[entry],
    );
    diags.extend(constants.into_iter().map(|(_, d)| d));
    Some(diags)
}

/// The names of the diagnostic codes in `diags`.
fn code_names(diags: &[dartforge_diagnostics::Diagnostic]) -> Vec<&'static str> {
    diags
        .iter()
        .filter_map(|d| d.code.map(|c| c.info().name))
        .collect()
}

#[test]
fn constant_is_test_selects_the_conditional_branch() {
    // `l is String ? l.length : d` with a list: the `is` is false and the
    // `length` read is not evaluated (tests/language/constants_2018).
    let source = "class T {
          final Object value;
          const T.length(dynamic l, int d) : value = l is String ? l.length : d;
          const T.length2(dynamic l, int d) : value = l is! String ? d : l.length;
        }
        void main() {
          const l = [1];
          print(const T.length(l, 42));
          print(const T.length2(l, 42));
          print(const T.length('s', 42));
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
    // The taken branch is still evaluated: `length` on a list is an error.
    let source = "class T {
          final Object value;
          const T.length(dynamic l, int d) : value = l is! String ? l.length : d;
        }
        void main() {
          const l = [1];
          print(const T.length(l, 42));
        }";
    let diags = constant_diagnostics_of(source).unwrap();
    assert!(
        code_names(&diags).contains(&"const_eval_property_access"),
        "{diags:?}"
    );
}

#[test]
fn constant_is_test_uses_the_constructor_type_arguments() {
    // `x is T ? x : null` in `C<num>`: `T` is `num`, and the field `T? t`
    // receives the `int` (tests/language/nnbd/const/potentially_constant_types).
    let source = "class C<T> {
          final T? t;
          final bool isListT;
          const C(dynamic x) : t = (x is T) ? x : null, isListT = x is List<T>;
        }
        void main() {
          print(const C<num>(0));
          print(const C<num>('hello'));
          print(const C<int>(<num>[0]));
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn typedef_type_literals_are_their_aliased_types() {
    // `Cint` is `C<int>` and `F` a generic function type: different keys
    // (tests/language/const/map5_test.dart); the same alias twice is still
    // a repeated key.
    let source = "class A {}
        class C<T> {}
        typedef F = T Function<T>();
        typedef Cint = C<int>;
        void main() {
          print(const {A: 42, F: 2, 'asdf': 'fdsa', Cint: 'foo'});
          print(const {A, 1, 'asdf', F, Cint});
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
    let source = "class C<T> {}
        typedef Cint = C<int>;
        void main() {
          print(const {Cint: 1, Cint: 2});
        }";
    let diags = constant_diagnostics_of(source).unwrap();
    assert!(
        code_names(&diags).contains(&"equal_keys_in_const_map"),
        "{diags:?}"
    );
}

#[test]
fn type_literals_with_arguments_have_their_own_value() {
    let source = "class C<T> {}
        class D<T> { final Type t; const D() : t = C<T>; }
        typedef Cint = C<int>;
        typedef Alias<T> = C<T>;
        extension type N<T extends num>(List<T> value) {}
        extension type M<T>(List<T> value) {}
        void main() {
          print(const {C<int>: 1, C<String>: 2, C<C<int>>: 3, C: 4});
          print(const {Alias<int>, Alias<num>, D<int>, D<num>});
          print(const {N: 1, M: 2, M<int>: 3, M<Object?>: 4});
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
    for repeated in [
        "C<int>, C<int>",
        "Cint, C<int>",
        "Alias<int>, C<int>",
        "C, C<dynamic>",
        "N, N<num>",
        "M<int>, List<int>",
    ] {
        let source = format!(
            "class C<T> {{}}
            typedef Cint = C<int>;
            typedef Alias<T> = C<T>;
            extension type N<T extends num>(List<T> value) {{}}
            extension type M<T>(List<T> value) {{}}
            void main() {{ print(const {{{repeated}}}); }}"
        );
        let diags = constant_diagnostics_of(&source).unwrap();
        assert!(
            code_names(&diags).contains(&"equal_elements_in_const_set"),
            "{repeated}: {diags:?}"
        );
    }
}

#[test]
fn a_constant_that_is_not_known_is_neither_equal_nor_different() {
    // The evaluator does not know the constants of the SDK (`Duration.zero`,
    // `utf8`): what depends on one of them stays open.
    let declarations = "import 'dart:convert';
        class W { final Object? a; const W(this.a); }
        enum Pace {
          none(Duration.zero), slow(Duration(seconds: 1));
          final Duration length;
          const Pace(this.length);
        }
        class Move {
          final Pace pace;
          const Move(this.pace) : assert(pace == Pace.none);
        }
        class Coded {
          final Object w;
          const Coded(this.w) : assert(identical(w, const W(utf8)));
        }
        class Listed {
          final Object w;
          const Listed(this.w) : assert(!identical(w, const [Duration.zero]));
        }";
    let accepted = format!(
        "{declarations}
        void main() {{
          print(const Move(Pace.none));
          print(const Coded(W(utf8)));
          print(const Listed([Duration(seconds: 1)]));
          print(const {{W(utf8), W(latin1), W(1), Pace.none, Pace.slow}});
          print(const {{utf8, latin1}});
        }}"
    );
    let Some(diags) = constant_diagnostics_of(&accepted) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
    for (refused, code) in [
        ("const Move(Pace.slow)", "const_eval_throws_exception"),
        ("const Coded(W(1))", "const_eval_throws_exception"),
        (
            "const {Pace.none, Pace.none}",
            "equal_elements_in_const_set",
        ),
        ("const {W(utf8), W(utf8)}", "equal_elements_in_const_set"),
        ("const {utf8, utf8}", "equal_elements_in_const_set"),
    ] {
        let source = format!("{declarations} void main() {{ print({refused}); }}");
        let diags = constant_diagnostics_of(&source).unwrap();
        assert!(code_names(&diags).contains(&code), "{refused}: {diags:?}");
    }
}

#[test]
fn local_annotation_arguments_are_implicit_constant_creations() {
    // `@C(C(42))` on a local: the argument is resolved as a creation in the
    // annotation's constant context, not a method invocation.
    let source = "class C {
          final Object x;
          const C(this.x);
        }
        void main() {
          @C(C(42))
          var foo = null;
          print(foo);
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn constant_creation_context_drops_type_variables() {
    // `const C(g)` with the context `C<T>`: the least closure `C<Never>`
    // (`isConst` in `setupGenericTypeInference`), so `g` is not instantiated
    // with `T` (tests/language/const/inference_test.dart).
    let source = "R g<T, R>(T _) => throw 0;
        class C<T> {
          final Object fn;
          const C(T Function(T) this.fn);
        }
        C<T> h<T>() => const C(g);
        void main() {
          print(h<int>());
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn constant_pattern_after_const_is_a_constant_context() {
    // `case const (C(42))`: the creation inside the parentheses is constant
    // without its own `const` (tests/language/implicit_creation).
    let source = "class C {
          final Object x;
          const C(this.x);
        }
        void main() {
          Object o = const C(42);
          switch (o) {
            case const (C(42)):
              print(1);
            case const (<int>[42]):
              print(2);
          }
        }";
    let Some(diags) = constant_diagnostics_of(source) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn pattern_schemas_write_types_flatten_and_call_tear_offs_like_analyzer() {
    // Checked against the oracle (analyzer 3.6.2): the schema of an assignment
    // pattern, `&&`, `!`, a list rest element and the values of a map pattern;
    // the write type of a static or extension setter written by its bare name;
    // `flatten` through the future type of a bound; `??=` with the type of the
    // implicit `call` tear-off, which is not inserted at the branches of a
    // cascade target; no override inference in an extension type.
    let Some(t) = types_with_sdk(
        "import 'dart:async';
T ctx<T>(Object? o) => o as T;
class A { A get x => this; A m(A v) => v; }
class C extends A { void call() {} }
class CallableClass<T> { T call() => throw ''; }
extension type SE(A _) implements A { get x => 1; m(v) => v; }
extension on String {
  String get p => '';
  set p(Object? v) {}
  void t() { p = ctx('p'); }
}
class S {
  static int get s => 0;
  static set s(num v) {}
  void t() { s = ctx(2); }
}
void k(void Function() f) {}
Future<void> g<X2 extends FutureOr<Object>, X3 extends Future<int>?>(X2 x2, X3 x3) async {
  print([await x2, await x3]);
}
void f(SE se, Function? fn, CallableClass<int> cc, bool b, C c, A a) {
  int i;
  (i) = ctx(1);
  var (void Function(int) x && void Function(double) y) = ctx(null);
  var ((int j)!) = ctx(3);
  var [...List<int> l] = ctx(<int>[]);
  var {1: void Function(int) m1, 2: void Function(double) m2} = {(1 as num): (n) {}, (2 as num): (n) {}};
  var r = (fn ??= cc);
  k((b ? c : a)..hashCode);
  print([i, x, y, j, l, m1, m2, r, se.x, se.m]);
}",
    ) else {
        return;
    };
    assert_eq!(type_of(&t, "ctx('p')", 0), "Object?");
    assert_eq!(type_of(&t, "ctx(2)", 0), "num");
    assert_eq!(type_of(&t, "await x2", 0), "Object");
    assert_eq!(type_of(&t, "await x3", 0), "int?");
    assert_eq!(type_of(&t, "ctx(1)", 0), "int");
    assert_eq!(type_of(&t, "ctx(null)", 0), "void Function(num)");
    assert_eq!(type_of(&t, "ctx(3)", 0), "int?");
    assert_eq!(type_of(&t, "ctx(<int>[])", 0), "List<int>");
    assert_eq!(type_of(&t, "(n) {}", 0), "void Function(num)");
    assert_eq!(type_of(&t, "fn ??= cc", 0), "Function");
    assert_eq!(type_of(&t, "b ? c : a", 0), "A");
    assert_eq!(type_of(&t, "se.x", 0), "dynamic");
    assert_eq!(type_of(&t, "se.m", 0), "dynamic Function(dynamic)");
}

/// A private extension type representation promotes like a final private field
/// (`tests/language/extension_type/field_promotion_representation_*`): its read,
/// a call of the promoted function and a cascade section on `this` see the
/// promoted type. The element model resolves the representation to its variable.
#[test]
fn extension_type_representation_promotes() {
    let Some(diags) = constant_diagnostics_of(
        r#"
extension type E(Object _f) {
  void a() {
    if (_f is int) print(_f.isEven);
    if (this._f is String) print(this._f.length);
    if (this._f is int Function()) this._f();
    if (_f is int Function()) _f();
    if (this._f is int Function()) this.._f();
  }
}

void main() => E(1).a();
"#,
    ) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn representation_lookup_uses_lexical_scope() {
    let Some(diags) = constant_diagnostics_of(
        r#"
const value = false;
extension type Base(String value) {
  String get local => value;
  bool shadow(bool value) => value;
}
extension type Child(String field) implements Base {
  String get inherited => this.value;
  bool get libraryValue => value;
}
void main() {}
"#,
    ) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// `Exactly<T>` of the SDK's `static_type_helper.dart`: a wrong static type is a
/// `type_argument_not_matching_bounds` on `expectStaticType`.
const STATIC_TYPE_HELPER: &str = r#"
typedef Exactly<T> = T Function(T);
extension StaticType<T> on T {
  T expectStaticType<R extends Exactly<T>>() => this;
}
"#;

/// The rule of `inference-update-3` follows the library's language version:
/// at `// @dart=3.3` the type of `??` and `?:` is UP of the branches, not the
/// context, while `inference-update-1` (2.18) still defers the function
/// literal argument (its write capture does not demote the next argument).
#[test]
fn inference_updates_follow_the_language_version() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"// @dart=3.3
{STATIC_TYPE_HELPER}
void f(Iterable<int>? a, List<num> b, bool c, int? i, void Function(void Function(), Object?) g) {{
  Object? o = [0];
  if (o is Iterable<num>) {{
    o = (a ?? b)..expectStaticType<Exactly<Object>>();
    o = (c ? a! : b)..expectStaticType<Exactly<Object>>();
  }}
  if (i != null) {{
    g(() {{ i = null; }}, i..expectStaticType<Exactly<int>>());
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// Horizontal inference as the analyzer's `_FunctionLiteralDependencies`: a
/// literal whose untyped parameters do not mention a type variable keeps the
/// downwards preliminary types (`fold(null, (int? x, y) => …)` is `int?`), the
/// literals of a dependency cycle share one stage, a literal waiting for
/// another's return sees it, and every function literal goes after the other
/// arguments, even in a non-generic call (`write_capture_deferral`).
#[test]
fn horizontal_inference_stages() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
void stages(
    List<int> list,
    Map<T, U> Function<T, U>(T Function(U), U Function(T)) cycle,
    V Function<T, U, V>(T Function(), U Function(T), V Function(U)) chain,
    int? i,
    void Function(void Function(), Object?) g) {{
  list.fold(null, (int? x, y) => (x ?? 0) + y).expectStaticType<Exactly<int?>>();
  list.fold(0, (a, b) => a + b).expectStaticType<Exactly<int>>();
  cycle((x) => [x], (y) => {{y}})
      .expectStaticType<Exactly<Map<List<Object?>, Set<Object?>>>>();
  chain(() => [0], (x) => x.single, (y) => {{y}}).expectStaticType<Exactly<Set<int>>>();
  if (i != null) {{
    g(() {{ i = null; }}, i..expectStaticType<Exactly<int>>());
    i.expectStaticType<Exactly<int?>>();
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// `x ??= e` with `x` a local: the context of `e` is the promoted type, but
/// `e` is not coerced to it (no implicit `call` tear-off for a promoted
/// `Function?`).
#[test]
fn if_null_assignment_context_of_a_promoted_local() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
T contextType<T>(Object? o) => o as T;
T context<T>(T x) => x;
class CallableClass<T> {{
  T call() => throw '';
}}

void f(CallableClass<int> callableClassInt) {{
  var numQuestion = null as num?;
  if (numQuestion is int?) {{
    numQuestion ??= contextType(0)..expectStaticType<Exactly<int?>>();
  }}
  Object? local1 = null as Object?;
  if (local1 is Function?) {{
    context<Object>((local1 ??= callableClassInt)..expectStaticType<Exactly<Object>>());
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// A condition variable keeps the condition that the join keeps: `b = true` on
/// a branch that throws does not hide `b = x != null` after the join.
#[test]
fn condition_variable_survives_a_write_on_a_branch_that_throws() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
void f(int? x, bool b2) {{
  bool b = x != null;
  if (b2) {{
    b = true;
    if (b) x.expectStaticType<Exactly<int?>>();
    throw 'foo';
  }}
  if (b) x.expectStaticType<Exactly<int>>();
  b2 ? [b = true, throw 'foo'] : null;
  if (b) x.expectStaticType<Exactly<int>>();
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// A read of a condition variable is a condition too (`bool b2 = b1;`), and an
/// expression whose type is bottom (`T extends Never`) ends the flow as `Never`
/// does.
#[test]
fn condition_variable_aliases_and_bottom_type_parameters() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
void aliases(int? x) {{
  bool b1 = x != null;
  bool b2 = b1;
  if (b2) x.expectStaticType<Exactly<int>>();
  final bool b3;
  b3 = b1;
  if (b3) x.expectStaticType<Exactly<int>>();
}}

class C<T extends Never> {{
  T get t => throw 'x';

  void test(Object x, bool b) {{
    if (x is! int) {{
      if (b) {{
        t;
      }} else {{
        return;
      }}
    }}
    x.isEven;
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// The condition of `c ? a : b` joins the conditions of its branches: `bool b
/// = x is int ? true : false;` promotes `x` in `if (b)`.
#[test]
fn conditional_expression_is_a_condition() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
void f(Object x) {{
  bool b = x is int ? true : false;
  if (b) {{
    x.expectStaticType<Exactly<int>>();
  }} else {{
    x.expectStaticType<Exactly<Object>>();
  }}
  if (x is String ? true : x is int) {{
    x.expectStaticType<Exactly<Object>>();
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// The cases of a `switch` promote the scrutinee as the first case resolved
/// it: after `case _ when second(c = c2, b)`, a later `case _ as int` does not
/// promote `c._o` of the new `c`.
#[test]
fn switch_cases_promote_the_first_scrutinee_reference() {
    let Some(diags) = constant_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
class C {{
  final Object? _o;
  C(this._o);
}}

T second<T>(dynamic x, T y) => y;

void f(C c, C c2, bool b) {{
  switch (c._o) {{
    case _ as num when b:
      c._o.expectStaticType<Exactly<num>>();
    case _ when second(c = c2, b):
      break;
    case _ as int:
      c._o.expectStaticType<Exactly<Object?>>();
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// Field promotion through the SSA nodes of the flow analysis: a join of two
/// writes keeps the properties promoted on both paths (`SsaNode._join`), the
/// `try`/`finally` rebases the `finally`'s promotions onto the `try`'s
/// (`attachFinally`, also for the properties of a variable written in the
/// `try`), an object pattern's property subpattern promotes `x._f` and sees its
/// promotion, and a cascade on a non-reference target keeps its temporary as
/// the reference of the whole cascade.
#[test]
fn field_promotion_through_joins_finally_patterns_and_cascades() {
    let Some(diags) = analyzer_diagnostics_of(&format!(
        r#"{STATIC_TYPE_HELPER}
class C {{
  final int? _i;
  C(this._i);
}}

class D {{
  final C _c;
  final Object? _o;
  D(this._c, this._o);
}}

class G {{
  D get d => D(C(null), null);
}}

void join(bool b, D d1, D d2) {{
  D d3;
  if (b) {{
    d3 = d1;
    if (d3._c._i == null) return;
  }} else {{
    d3 = d2;
    if (d3._c._i == null) return;
  }}
  d3._c._i.expectStaticType<Exactly<int>>();
}}

void assignedInTry(D d, D d2) {{
  try {{
    d = d2;
    d._o as num;
  }} finally {{
    d._o as int;
  }}
  d._o.expectStaticType<Exactly<int>>();
}}

void finallySupertype(D d) {{
  try {{
    d._o as int;
  }} finally {{
    d._o!;
  }}
  d._o.expectStaticType<Exactly<int>>();
}}

void objectPattern(D d) {{
  if (d case D(_c: C(_i: _?))) {{
    d._c._i.expectStaticType<Exactly<int>>();
  }}
  if (d._o != null) {{
    if (d case D(_o: var o)) {{
      o.expectStaticType<Exactly<Object>>();
    }}
  }}
}}

void cascade(G g) {{
  (g.d.._o!)._o.expectStaticType<Exactly<Object>>();
}}

void main() {{}}
"#
    )) else {
        return;
    };
    assert!(diags.is_empty(), "{diags:?}");
}

/// The null checks of `tryMarkNonNullable` and `_equalityCheck` (3.6):
/// a property or `this` reference has its unpromoted type, so `c._f != null`
/// after `c._f is int` appends `Object`, and `c._f == null` after
/// `c._f is Null` leaves both branches reachable; two `Null` operands are
/// certainly equal (`g().n == null` has an unreachable `else`); and `y is T`
/// with `T extends Never` is never true, like `y is Never`.
#[test]
fn null_checks_of_property_references_and_bottom_type_tests() {
    let Some(diags) = analyzer_diagnostics_of(&format!(
        r#"// @dart=3.6
{STATIC_TYPE_HELPER}
class C {{
  final Object? _f;
  C(this._f);

  void m(int? x, int? y) {{
    if (x == null || y == null) return;
    if (this is Null) {{
      if (this == null) {{
        x = null;
      }} else {{
        y = null;
      }}
    }}
    x.expectStaticType<Exactly<int?>>();
    y.expectStaticType<Exactly<int?>>();
  }}
}}

class D {{
  Null get n => null;
}}

void f(C c, int? x, int? y, D Function() g) {{
  if (c._f is int) {{
    if (c._f != null) {{
      c._f.expectStaticType<Exactly<Object>>();
    }}
  }}
  if (x == null || y == null) return;
  if (c._f is Null) {{
    if (c._f == null) {{
      x = null;
    }} else {{
      y = null;
    }}
  }}
  x.expectStaticType<Exactly<int?>>();
  y.expectStaticType<Exactly<int?>>();
  if (g().n == null) {{
    x = 0;
  }} else {{
    y = 0;
  }}
  y.expectStaticType<Exactly<int?>>();
}}

void bottom<T extends Never>(Object o, Object? y) {{
  if (o is! int) {{
    if (y is T) {{
    }} else {{
      return;
    }}
  }}
  o.expectStaticType<Exactly<int>>();
}}

void main() {{}}
"#
    )) else {
        return;
    };
    let errors: Vec<_> = diags
        .iter()
        .filter(|d| d.code.is_some() && d.severity == dartforge_diagnostics::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// Pattern and `switch` flow: a labeled case demotes only what the cases write
/// (`x = 0` in the scrutinee keeps `x` promoted); a list pattern may fail with
/// the right type, so `[]` against `List<Object?>?` leaves the list in the
/// `default`; `var (b) = x != null;` stores the condition in `b`; and the
/// split point of a pattern's joins is the top-level pattern's start (two
/// paths that die inside it are joined, one already dead there wins).
#[test]
fn pattern_flow_split_points_and_switch_labels() {
    let Some(diags) = analyzer_diagnostics_of(&format!(
        r#"// @dart=3.6
{STATIC_TYPE_HELPER}
void switchLabel(Object x) {{
  if (x is int) {{
    switch (x = 0) {{
      case 1:
        continue L;
      L:
      case 0:
        x.expectStaticType<Exactly<int>>();
        break;
    }}
  }}
}}

void listPattern(List<Object?>? x) {{
  switch (x) {{
    case []:
      x.expectStaticType<Exactly<List<Object?>>>();
    default:
      x.expectStaticType<Exactly<List<Object?>?>>();
  }}
}}

void declaration(int? x) {{
  var (b) = x != null;
  if (b) {{
    x.expectStaticType<Exactly<int>>();
  }}
}}

void guarded(int Function(Object) f, int? i) {{
  if (f(throw '') case int() when i == null) {{
  }} else {{
    i.expectStaticType<Exactly<int>>();
  }}
}}

void logicalOr((Null, Null, int?) x) {{
  if (x
      case ((!= null, _, _) && ((_, != null, _) || (_, _, _?))) &&
          (_, _, var y)) {{
    y.expectStaticType<Exactly<int?>>();
  }}
}}

void main() {{}}
"#
    )) else {
        return;
    };
    let errors: Vec<_> = diags
        .iter()
        .filter(|d| d.code.is_some() && d.severity == dartforge_diagnostics::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// Demotion and the contexts of 3.6.2 inference: inferred type arguments and
/// the inferred type of a local are demoted (`X & B` becomes `X`, and
/// `var z = x1;` is promoted to `X1 & int`); a `late` initializer promotes
/// like a write; a record literal infers its fields in source order with the
/// field schemas as they are; a generic literal takes nothing from a
/// non-generic context; an `Object` method on `dynamic` is static only when
/// the arguments fit it; and an `is` in a value context records no type of
/// interest.
#[test]
fn demotion_records_generic_literals_and_dynamic_object_methods() {
    let Some(diags) = analyzer_diagnostics_of(&format!(
        r#"// @dart=3.6
{STATIC_TYPE_HELPER}
extension E<T> on T {{
  T Function(T) get f => (_) => this;
}}

bool condition = true;

void demotion<X1, S extends num>(X1 x1, S s) {{
  if (x1 is int) {{
    var z = condition ? x1 : throw 0;
    z.expectStaticType<Exactly<X1>>();
    num n = z;
    if (condition) z = x1;
    n = z;
  }}
  if (s is int) {{
    S Function(S) g = s.f;
  }}
  late num? x = 3;
  x.expectStaticType<Exactly<num>>();
}}

void contextList<T>((List<T>,) x) {{}}

(Object, {{Object a}}) records(Object o1, Object o2) {{
  contextList(([1, 2],)..expectStaticType<Exactly<(List<int>,)>>());
  return (a: o1 as int, [o1..expectStaticType<Exactly<int>>(), o2 as int].first);
}}

void genericLiteral() {{
  dynamic d = (int x, int y) => x + y;
  (d as int Function(int, int))(1, 2);
  d = <S>(S x, S y) => x is String ? x : y;
}}

void dynamicCalls(dynamic n, dynamic o) {{
  n.noSuchMethod();
  n.noSuchMethod(37, x: 42);
  o.toString(42);
}}

void valueTests() {{
  dynamic f = (int n) => n + 1;
  print(f is Function);
  print(f is Object);
  f = 3;
  f(1);
}}

void main() {{}}
"#
    )) else {
        return;
    };
    let errors: Vec<_> = diags
        .iter()
        .filter(|d| d.code.is_some() && d.severity == dartforge_diagnostics::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// A type parameter with an explicit variance (`in`, `out`, `inout`, even
/// without the experiment) does not keep the type chosen from the context in
/// the preliminary phase (`_chooseTypes`: only `isLegacyCovariant` ones do):
/// `A<Object> a = A(3)` infers `A<int>`, and `B<int> b = B(<num>[])` infers
/// `B<num>`.
#[test]
fn explicit_variance_does_not_fix_the_context_type() {
    let Some(diags) = analyzer_diagnostics_of(
        r#"// @dart=3.6
class A<out T> {
  final T _x;
  A(T x) : _x = x;
  T get x => _x;
  void set x(Object? value) {}
}

class B<in T> {
  B(List<T> x);
  void set x(T val) {}
}

void main() {
  A<Object> a = new A(3)..x += 1;
  B<int> b = new B(<num>[])..x = 2.2;
  print([a, b]);
}
"#,
    ) else {
        return;
    };
    let errors: Vec<_> = diags
        .iter()
        .filter(|d| {
            d.severity == dartforge_diagnostics::Severity::Error
                && d.code
                    .is_some_and(|c| c.info().name != "experiment_not_enabled_off_by_default")
        })
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// A `dynamic` iterable is nullable, and the analyzer then says nothing of the
/// `const` (the CFE does: `emit_js/tests/rejection`).
#[test]
fn a_const_loop_variable_over_dynamic_is_not_reported() {
    let source = |t: &str| {
        format!("library test; import 'dart:core'; void f({t} xs) {{ for (const x in xs) {{}} }}")
    };
    let reported = |t: &str| {
        (diagnostics_of(&source(t)).iter()).any(|d| {
            d.message
                .contains("A for-in loop variable can't be a 'const'")
        })
    };
    assert!(!reported("dynamic"));
    assert!(reported("List<int>"));
}

/// `f.call` read with `f` of a type variable bounded by a function type has the type of `f`
/// for the front end of the compilers, and no generic function to instantiate (FE169).
#[test]
fn call_read_through_a_type_variable() {
    let Some((_, sdk)) = get_real_sdk() else {
        return;
    };
    let source = r#"
typedef Take = int Function(int Function(int));
typedef Pick = R Function<R>(R Function(int));
T id<T>(T x) => x;
int take(int Function(int) f) => f(1);
int r1<S extends Take>(S f) { final g = f.call; return g(id); }
S r2<S extends Take>(S f) => f.call;
S r3<S extends Function>(S f) => f.call;
S r4<S extends Take?>(S f) => f == null ? f : f.call;
int? r5<S extends Take?>(S f) => (f?.call)?.call(id);
num r6<S extends Pick>(S f) { final g = f.call; return g<num>((x) => x); }
int r7<S extends Take>(S f) => (f.call)(id);
Object? w1<S extends Take>(S f) { final g = f.call; return g(1); } // refused
Object? w2<S extends Take>(S f) { final g = f.call; return g(); } // refused
Object? w3<S extends Take>(S f) { final g = f.call; return g.foo; } // refused
Object? w4<S extends Take>(S f) { var g = f.call; g = take; return g; } // refused
String w5<S extends Take>(S f) { final g = f.call; return g(id); } // refused
int w6<S extends Take>(S f) => f.call; // refused
Object? w7<S extends Take?>(S f) => f.call; // refused
Object? w8<S extends Pick>(S f) => f.call<num>; // refused
Object? w9<S extends Pick>(S f) => f<num>; // refused
num Function(num Function(int)) w10<S extends Pick>(S f) => f.call; // refused
String w11<S extends Take>(S f) => (f.call)(id); // refused
"#;
    assert_refused_lines(source, &sdk);
}
