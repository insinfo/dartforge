//! Minimal cases of the rules ported in the 2026-09-30 parity round
//! (docs/ANALISADOR-PARIDADE-PLANO.md). Each case was checked against
//! `dart analyze` 3.6.2 with `examples/probe_files.rs --free`: the
//! expectation below is what the oracle reported (code, line, column,
//! length), and nothing beyond that may come out.

use dartforge_elements::generated::key;
use dartforge_parity::analysis::Engine;
use dartforge_parity::corpus::{self, Group};
use dartforge_parity::oracle::OracleSdk;
#[cfg(unix)]
use dartforge_parity::oracle::without_root;
use dartforge_parity::{Execution, filters, run_ours};
use std::path::PathBuf;

/// Keep an invalid explicit SDK override from silently selecting another installation.
fn engine() -> Engine {
    let result = match std::env::var_os("DARTFORGE_SDK_LIB") {
        Some(path) => Engine::new(&PathBuf::from(path)),
        None => Engine::discover(),
    };
    result.expect("Dart SDK sources required for analyzer parity tests")
}

type ExpectedDiagnostic = (&'static str, usize, usize, usize);
type AnalyzerCase = (&'static str, &'static str, &'static [ExpectedDiagnostic]);
const CASES: &[AnalyzerCase] = &[
    (
        "dup.dart",
        "class A {\n  static void foo() {}\n}\nclass A {\n  void foo() {}\n}\n",
        &[
            ("conflicting_static_and_instance", 2, 15, 3),
            ("duplicate_definition", 4, 7, 1),
        ],
    ),
    (
        "tipos.dart",
        "void f(Object x) {\n  if (x is Undef) {}\n  List<Undef2> l = [];\n  print(l);\n  try {} on Undef3 catch (_) {}\n  x as Undef4;\n}\n",
        &[
            ("type_test_with_undefined_name", 2, 12, 5),
            ("non_type_as_type_argument", 3, 8, 6),
            ("non_type_in_catch_clause", 5, 13, 6),
            ("cast_to_non_type", 6, 8, 6),
        ],
    ),
    (
        "fluxo.dart",
        "void f(int x, int? y) {\n  late final int a;\n  print(a);\n  final int b;\n  if (y == null) b = 1;\n  print(b);\n  print(x ?? 0);\n  print(x == null);\n  print(true ? 1 : 2);\n}\n",
        &[
            ("definitely_unassigned_late_local_variable", 3, 9, 1),
            ("read_potentially_unassigned_final", 6, 9, 1),
            ("dead_null_aware_expression", 7, 14, 1),
            ("unnecessary_null_comparison", 8, 11, 7),
            ("dead_code", 9, 20, 1),
        ],
    ),
    (
        "ext.dart",
        "class A {}\nextension E1 on A { int get p => 0; }\nextension E2 on A { int get p => 0; }\nint f(A a) => a.p;\n",
        &[("ambiguous_extension_member_access", 4, 17, 1)],
    ),
    (
        "anot.dart",
        "class A {\n  const A.named();\n}\n@A\nvoid f() {}\n@Undef\nvoid g() {}\n",
        &[
            ("invalid_annotation", 4, 1, 2),
            ("undefined_annotation", 6, 1, 6),
        ],
    ),
    (
        "padrao.dart",
        "final class A {}\nclass R {}\nvoid f(A x, int y) {\n  if (x case R _) {}\n  if (y case <int>[]) {}\n}\n",
        &[
            ("pattern_never_matches_value_type", 4, 14, 1),
            ("pattern_never_matches_value_type", 5, 14, 7),
        ],
    ),
    (
        "sup.dart",
        "abstract class A {\n  void foo();\n}\nclass B extends A {\n  void foo() => super.foo();\n  void bar() => super.baz();\n}\n",
        &[
            ("abstract_super_member_reference", 5, 23, 3),
            ("undefined_super_member", 6, 23, 3),
        ],
    ),
    // Second round (§7): exhaustiveness, `could_not_infer`, inferred bounds,
    // `typedef`/`Never?` aliases (C9) and unused optional parameters.
    (
        "exaustividade.dart",
        "enum E { a, b, c }\nsealed class S {}\nclass A extends S {}\nclass B extends S { final int x; B(this.x); }\nfinal class C implements S {}\nsealed class T<X> {}\nclass TI extends T<int> {}\nclass TG<X> extends T<X> {}\n\nint f1(E e) => switch (e) { E.a => 0, E.b => 1 };\nint f2(E? e) => switch (e) { E.a => 0, E.b => 1, E.c => 2 };\nint f3(bool b) => switch (b) { true => 0 };\nint f4(S s) => switch (s) { A() => 0, B(x: 1) => 1 };\nint f5(S s) => switch (s) { A() => 0, B() => 1, C() => 2, _ => 3 };\nint f6((bool, E) r) => switch (r) { (true, _) => 0, (false, E.a) => 1 };\nint f7(List<int> l) => switch (l) { [] => 0, [_] => 1 };\nint f8(S s) => switch (s) { A() => 0, A() => 1, B() => 2, C() => 3 };\nvoid f9(E e) {\n  switch (e) {\n    case E.a:\n      break;\n    case E.b:\n    case E.c:\n      break;\n    default:\n  }\n}\nvoid f10(S s) {\n  switch (s) {\n    case A():\n      print(1);\n  }\n}\nint f11(T<int> t) => switch (t) { TI() => 0 };\nint f12(Object o) => switch (o) { int() => 0 };\nint f13(Map<String, int> m) => switch (m) { {'a': 1} => 0 };\nint f14(int? i) => switch (i) { int() => 0 };\nint f15(S s) => switch (s) { A() || B() => 0 };\nint f16(bool? b) => switch (b) { true => 0, false => 1 };\nint f17((int, {String n}) r) => switch (r) { (1, n: 'x') => 0 };\nvoid main() {}\n",
        &[
            ("non_exhaustive_switch_expression", 10, 16, 6),
            ("non_exhaustive_switch_expression", 11, 17, 6),
            ("non_exhaustive_switch_expression", 12, 19, 6),
            ("non_exhaustive_switch_expression", 13, 16, 6),
            ("unreachable_switch_case", 14, 61, 2),
            ("non_exhaustive_switch_expression", 15, 24, 6),
            ("non_exhaustive_switch_expression", 16, 24, 6),
            ("unreachable_switch_case", 17, 43, 2),
            ("unreachable_switch_default", 25, 5, 7),
            ("non_exhaustive_switch_statement", 29, 3, 6),
            ("non_exhaustive_switch_expression", 34, 22, 6),
            ("non_exhaustive_switch_expression", 35, 22, 6),
            ("non_exhaustive_switch_expression", 36, 32, 6),
            ("non_exhaustive_switch_expression", 37, 20, 6),
            ("non_exhaustive_switch_expression", 38, 17, 6),
            ("non_exhaustive_switch_expression", 39, 21, 6),
            ("non_exhaustive_switch_expression", 40, 33, 6),
        ],
    ),
    (
        "inferencia.dart",
        "class A {}\nclass NotA {}\nclass C<T extends A> { C(T Function() f); }\nNotA myF() => NotA();\nT max2<T extends num>(T a, T b) => a;\nclass Foo<T> { U method<U extends T>(U u) => u; }\nvoid staticErrorIfNotNever<T extends Never>(T t) {}\ntypedef Fcon<X> = Function(X);\nclass CFcon<X extends Fcon<X>> {}\ntypedef F<T> = T Function();\nvoid g(F<int> a) { F<String> b = a; print(b); }\nvoid main() {\n  var x = C(myF);\n  print(x);\n  dynamic d = 1;\n  print(max2(d, 2.0));\n  new Foo<String>().method(42);\n  staticErrorIfNotNever(3);\n  CFcon<Fcon<Never?>>? x4;\n  print(x4);\n}\n",
        &[
            ("invalid_assignment", 11, 34, 1),
            ("could_not_infer", 13, 11, 1),
            ("type_argument_not_matching_bounds", 13, 11, 1),
            ("could_not_infer", 17, 21, 6),
            ("could_not_infer", 18, 3, 21),
            ("type_argument_not_matching_bounds", 19, 9, 12),
        ],
    ),
    (
        "parametros.dart",
        "class _A {\n  _A([int? x]);\n  void _m({int? y, int? z}) {}\n  void pub([int? w]) {}\n  static void s([int? q]) {}\n}\nvoid _f([int? a, int? b]) {}\nvoid main() {\n  _f(1);\n  _A()._m(y: 2);\n  _A.s();\n  _A().pub();\n}\n",
        &[
            ("unused_element", 2, 12, 1),
            ("unused_element", 3, 25, 1),
            ("unused_element", 5, 23, 1),
            ("unused_element", 7, 23, 1),
        ],
    ),
    (
        "parametros_usados.dart",
        "sealed class State {\n  final String label;\n  final String? since;\n  const State({required this.label, this.since});\n}\nclass DeprecatedState extends State {\n  final String? replacedBy;\n  const DeprecatedState({super.since, this.replacedBy}) : super(label: 'deprecated');\n}\nclass _P {\n  void _m([int? a]) {}\n}\nf() => _P()._m;\nclass _Q { _Q([int? z]) { print(z); } }\nvoid main() { _Q(); }\n",
        &[],
    ),
    // 2026-10-12 round (macOS): modifiers outside `MethodDeclaration`, a bare
    // name in a refutable pattern, annotation through a `typedef` alias in FFI,
    // directive annotations and `late` fields without a false cycle.
    (
        "metodo_modificador.dart",
        "class C {\n  const m1();\n  final m2();\n  abstract void m3();\n  covariant void m4();\n  var get m5;\n  late void m6();\n  required void m7();\n}\n",
        &[
            ("const_method", 2, 3, 5),
            ("concrete_class_with_abstract_member", 2, 9, 5),
            ("extraneous_modifier", 3, 3, 5),
            ("concrete_class_with_abstract_member", 3, 9, 5),
            ("abstract_class_member", 4, 3, 8),
            ("concrete_class_with_abstract_member", 4, 12, 10),
            ("covariant_member", 5, 3, 9),
            ("concrete_class_with_abstract_member", 5, 13, 10),
            ("var_return_type", 6, 3, 3),
            ("concrete_class_with_abstract_member", 6, 7, 7),
            ("extraneous_modifier", 7, 3, 4),
            ("concrete_class_with_abstract_member", 7, 8, 10),
            ("extraneous_modifier", 8, 3, 8),
            ("concrete_class_with_abstract_member", 8, 12, 10),
        ],
    ),
    (
        "padrao_privado.dart",
        "const _a = 10;\nconst _b = 92;\nconst _c = 93;\nconst _d = 94;\nvoid f(int c) {\n  switch (c) {\n    case _a:\n      print('a');\n  }\n  var x = switch (c) { _b => 1, _ => 2 };\n  if (c case _c) print(x);\n}\nvoid g(int c) {\n  for (var i = 0; i < 2; ++i) {\n    switch (c) {\n      case _d:\n        print('a');\n    }\n  }\n}\nclass K {\n  static const _s = 1;\n  static const _t = 2;\n  void m(int c) {\n    switch (c) { case _s: print(1); }\n  }\n}\nextension E on int {\n  static const _u = 3;\n  void n(int c) { if (c case _u) print(1); }\n}\n",
        &[("unused_field", 23, 16, 2)],
    ),
    (
        "ffi_alias.dart",
        "import 'dart:ffi';\ntypedef DWORD = Uint32;\ntypedef P = Packed;\nfinal class F extends Struct {\n  @DWORD()\n  external int x;\n  @Int8()\n  @DWORD()\n  external int y;\n  external int z;\n}\n",
        &[
            ("extra_annotation_on_struct_field", 8, 3, 8),
            ("missing_annotation_on_struct_field", 10, 12, 3),
        ],
    ),
    (
        "anotacao_diretiva.dart",
        "@A(Duratio(seconds: 180))\n@A(1 + 'a')\n@B()\nlibrary;\n\nclass A { final Object o; const A(this.o); }\n",
        &[
            ("undefined_function", 1, 4, 7),
            ("const_with_non_constant_argument", 1, 4, 21),
            ("const_eval_type_num", 2, 4, 7),
            ("argument_type_not_assignable", 2, 8, 3),
            ("undefined_annotation", 3, 1, 4),
        ],
    ),
    (
        "anotacao_import.dart",
        "@A(Duration(seconds: 180))\nimport 'dart:typed_data';\n\nclass A { final Object o; const A(this.o); }\nvoid main() { print(Uint8List(1)); }\n",
        &[],
    ),
    (
        "campo_tardio.dart",
        "class M {\n  late final c = f();\n  late final d = c.toString();\n  int f() => 0;\n}\nclass N {\n  late final c = this.g<int>();\n  late final d = c.isEven;\n  T g<T>() => throw 0;\n}\nvoid main() {\n  print(M().d);\n  print(N().d);\n}\n",
        &[],
    ),
    // Corpus positions (2026-10-12): dead code with a rewritten node (record) and
    // a collection `for` whose initialization does not complete, repeated `:var`,
    // `main` with a function parameter, `..complete()` and the flow of `for (x in e)`.
    (
        "campo_padrao.dart",
        "void f(x) {\n  switch (x) {\n    case (foo: 0, :var foo):\n      break;\n  }\n}\n",
        &[
            ("duplicate_pattern_field", 3, 19, 1),
            ("unused_local_variable", 3, 24, 3),
        ],
    ),
    (
        "cascata_completer.dart",
        "import 'dart:async';\nvoid f(Completer<int> c) {\n  c..complete();\n}\n",
        &[("null_argument_to_non_null_type", 3, 4, 12)],
    ),
    (
        "for_in_fluxo.dart",
        "void use(Object? o) {}\nvoid f(bool b) {\n  if (b) {\n    int x;\n    late int y;\n    for (x in []) {}\n    for (y in []) {}\n    use(x);\n    use(y);\n  }\n  if (b) {\n    int x;\n    late int y;\n    [for (x in []) 0];\n    [for (y in []) 0];\n    use(x);\n    use(y);\n  }\n}\n",
        &[
            (
                "not_assigned_potentially_non_nullable_local_variable",
                8,
                9,
                1,
            ),
            (
                "not_assigned_potentially_non_nullable_local_variable",
                16,
                9,
                1,
            ),
        ],
    ),
    (
        "main_funcao.dart",
        "void main(void args()) {}\n",
        &[("main_first_positional_parameter_type", 1, 11, 11)],
    ),
    (
        "morto_record.dart",
        "void f(({int x, int y}) p) {\n  true ? p.x : p.y;\n}\nvoid g(({bool b, }) r) {\n  if (true || r.b) {}\n}\nf2() => [for (var (i) = throw 0; true; 1) 0];\n",
        &[
            ("dead_code", 2, 16, 4),
            ("dead_code", 5, 12, 6),
            ("unused_local_variable", 7, 20, 1),
            ("dead_code", 7, 34, 7),
        ],
    ),
    // Corpus messages (2026-10-12): an alias in the extension type's `implements`,
    // `?` in a clause through an alias that is not a class, `p.f<T>` with `p`
    // undefined, a write through a nullable `this` and a wrong type-argument count.
    (
        "clausula_anulavel.dart",
        "typedef X1 = void Function();\ntypedef X2 = (int, String);\ntypedef X3 = Object;\nclass I {}\nextension type A1(int it) implements X1? {}\nextension type A2(int it) implements X2? {}\nextension type A3(int it) implements X3? {}\nextension type A4(int it) implements dynamic {}\nextension type A5(int it) implements Function? {}\nclass C1 implements X1? {}\nclass C2 implements X3? {}\nclass C3 extends X1? {}\nmixin M1 on X1? {}\nclass G<T> implements T? {}\nclass N1 implements Never? {}\nclass D1 implements dynamic? {}\nvar v = 1;\nclass V1 implements v? {}\n",
        &[
            ("extension_type_implements_disallowed_type", 5, 38, 3),
            ("nullable_type_in_implements_clause", 5, 38, 3),
            ("extension_type_implements_disallowed_type", 6, 38, 3),
            ("nullable_type_in_implements_clause", 6, 38, 3),
            ("nullable_type_in_implements_clause", 7, 38, 3),
            ("extension_type_implements_disallowed_type", 8, 38, 7),
            ("extension_type_implements_disallowed_type", 9, 38, 9),
            ("nullable_type_in_implements_clause", 9, 38, 9),
            ("implements_non_class", 10, 21, 2),
            ("nullable_type_in_implements_clause", 10, 21, 3),
            ("implements_super_class", 11, 21, 3),
            ("nullable_type_in_implements_clause", 11, 21, 3),
            ("extends_non_class", 12, 18, 2),
            ("nullable_type_in_extends_clause", 12, 18, 3),
            ("mixin_super_class_constraint_non_interface", 13, 13, 2),
            ("nullable_type_in_on_clause", 13, 13, 3),
            ("implements_non_class", 14, 23, 1),
            ("nullable_type_in_implements_clause", 14, 23, 2),
            ("implements_non_class", 15, 21, 5),
            ("nullable_type_in_implements_clause", 15, 21, 6),
            ("implements_non_class", 16, 21, 7),
            ("unnecessary_question_mark", 16, 28, 1),
            ("implements_non_class", 18, 21, 1),
        ],
    ),
    (
        "ffi_contagem.dart",
        "import 'dart:ffi';\nimport 'dart:math' as prefix;\nint f(int x) => x;\nvoid main() {\n  Pointer.fromFunction<Int32 Function(Int32), Int8>(f, 0);\n  Pointer.fromFunction<Void Function()>(prefix);\n}\n",
        &[
            ("wrong_number_of_type_arguments_method", 5, 23, 29),
            ("must_be_a_native_function_type", 5, 24, 21),
            ("must_be_a_subtype", 6, 41, 6),
            ("prefix_identifier_not_followed_by_dot", 6, 41, 6),
        ],
    ),
    (
        "implementa_alias.dart",
        "typedef X1 = void Function();\ntypedef X2 = (int, String);\ntypedef X3 = Function;\ntypedef X4 = Null;\ntypedef X5 = dynamic;\ntypedef X6 = Record;\ntypedef X7<T> = List<T> Function();\nextension type A1(int it) implements X1 {}\nextension type A2(int it) implements X2 {}\nextension type A3(int it) implements X3 {}\nextension type A4(int it) implements X4 {}\nextension type A5(int it) implements X5 {}\nextension type A6(int it) implements X6 {}\nextension type A7(int it) implements X7<int> {}\nextension type A8(int it) implements X1? {}\n",
        &[
            ("extension_type_implements_disallowed_type", 8, 38, 2),
            ("extension_type_implements_disallowed_type", 9, 38, 2),
            ("extension_type_implements_disallowed_type", 10, 38, 2),
            ("extension_type_implements_disallowed_type", 11, 38, 2),
            ("extension_type_implements_disallowed_type", 12, 38, 2),
            ("extension_type_implements_disallowed_type", 13, 38, 2),
            ("extension_type_implements_disallowed_type", 14, 38, 7),
            ("extension_type_implements_disallowed_type", 15, 38, 3),
            ("nullable_type_in_implements_clause", 15, 38, 3),
        ],
    ),
    (
        "referencia_prefixada.dart",
        "import 'dart:math' as m;\nf() {\n  unresolved.Class<int>.named();\n  unresolved.foo<int>;\n  var x = unresolved.bar<int>();\n  m.max<int>;\n  m.zzz<int>;\n}\nclass C {\n  void g() {\n    other.h<int>;\n  }\n}\nclass B { List<int> Function<T>() get foo => throw 0; }\nclass D extends B {\n  void g() {\n    foo.call<int>;\n    print(foo.call<int>);\n  }\n}\n",
        &[
            ("undefined_identifier", 3, 3, 10),
            ("undefined_identifier", 4, 3, 10),
            ("unused_local_variable", 5, 7, 1),
            ("undefined_identifier", 5, 11, 10),
            ("undefined_prefixed_name", 7, 5, 3),
            ("undefined_identifier", 11, 5, 5),
            ("undefined_identifier", 17, 5, 3),
            ("undefined_identifier", 18, 11, 3),
        ],
    ),
    (
        "this_anulavel_escrita.dart",
        "class A {\n  int foo = 0;\n  int get g => 0;\n  set s(int _) {}\n  void m() {}\n}\nextension E on A? {\n  void baz() {\n    foo = 0;\n    foo += 1;\n    foo++;\n    s = 1;\n    print(g);\n    m();\n    m;\n    foo ??= 1;\n  }\n}\n",
        &[
            ("unchecked_use_of_nullable_value", 9, 5, 3),
            ("unchecked_use_of_nullable_value", 10, 5, 3),
            ("unchecked_use_of_nullable_value", 11, 5, 3),
            ("unchecked_use_of_nullable_value", 12, 5, 1),
            ("unchecked_use_of_nullable_value", 13, 11, 1),
            ("unchecked_use_of_nullable_value", 14, 5, 1),
            ("unchecked_use_of_nullable_value", 15, 5, 1),
            ("unchecked_use_of_nullable_value", 16, 5, 3),
            ("dead_null_aware_expression", 16, 13, 1),
        ],
    ),
    // Corpus FNs (2026-10-12): `Enum` through a supertype, `Fn<int>.foo`,
    // `dart:_wasm`, interpolated `@docImport`, negative hexadecimal and `is Never?`.
    (
        "alias_funcao_acesso.dart",
        "import 'dart:core' as c;\ntypedef Fn<T> = void Function(T);\nvoid bar() {\n  Fn<c.int>.foo;\n  Fn<c.int>.foo = 7;\n  Fn<c.int>.foo += 1;\n  Fn<c.int>.foo();\n  (Fn<c.int>).foo;\n  Fn<c.int>.hashCode;\n}\nextension E on c.Type {\n  c.int get foo => 1;\n  set foo(c.int v) {}\n}\n",
        &[
            ("undefined_getter", 4, 13, 3),
            ("undefined_setter", 5, 13, 3),
            ("undefined_getter", 6, 13, 3),
            ("undefined_method", 7, 13, 3),
            ("undefined_getter", 9, 13, 8),
        ],
    ),
    (
        "doc_import_interpolado.dart",
        "/// @docImport '${'foo'}.dart';\nlibrary;\n",
        &[("uri_with_interpolation", 1, 16, 15)],
    ),
    (
        "enum_transitivo.dart",
        "mixin M {}\nabstract class A implements Enum {}\nclass B = Object with M implements A;\nclass C implements A {}\nclass D extends C {}\nabstract class E2 implements A {}\nmixin M2 implements A {}\nclass F with M2 {}\n",
        &[
            ("concrete_class_has_enum_superinterface", 3, 7, 1),
            ("concrete_class_has_enum_superinterface", 4, 7, 1),
            ("concrete_class_has_enum_superinterface", 5, 7, 1),
            ("concrete_class_has_enum_superinterface", 8, 7, 1),
        ],
    ),
    (
        "hex_negativo.dart",
        "var a = -0x8000000000000001;\nvar b = -0x8000000000000000;\nvar c = 0xFFFFFFFFFFFFFFFF;\nvar d = -0xFFFFFFFFFFFFFFFF;\nvoid f(Object? y) {\n  if (y is Never?) {}\n}\n",
        &[
            ("integer_literal_out_of_range", 1, 10, 18),
            ("integer_literal_out_of_range", 4, 10, 18),
            ("type_check_with_null", 6, 7, 11),
        ],
    ),
    (
        "wasm_interna.dart",
        "import 'dart:_wasm';\n",
        &[
            ("import_internal_library", 1, 8, 12),
            ("unused_import", 1, 8, 12),
        ],
    ),
    // Corpus FNs (2026-10-12, 2): `for (constant in …)`, `(_) && p`, inherited static
    // `m<T>`, repeated `[super._]` and the scope of each `if`/`while`/`do` branch.
    (
        "escopo_de_ramo.dart",
        "var x = 1;\nvoid f() {\n  while (false) var x = 0;\n  print(x);\n}\nvoid g(bool b) {\n  if (b) {} else var x = 0;\n  print(x);\n  do var x = 0; while (x > 0);\n  print(x);\n}\n",
        &[
            ("dead_code", 3, 17, 10),
            ("unused_local_variable", 3, 21, 1),
            ("unused_local_variable", 7, 22, 1),
            ("unused_local_variable", 9, 10, 1),
        ],
    ),
    (
        "estatico_instanciado.dart",
        "class A {\n  static void a<T>() {}\n  static T g<T>(T x) => x;\n}\nclass B extends A {\n  void b() {\n    a<int>;\n    a;\n    print(g<int>);\n  }\n  static void s() {\n    a<int>;\n  }\n}\n",
        &[
            ("unqualified_reference_to_non_local_static_member", 7, 5, 1),
            ("unqualified_reference_to_non_local_static_member", 9, 11, 1),
            ("unqualified_reference_to_non_local_static_member", 12, 5, 1),
        ],
    ),
    (
        "for_in_const.dart",
        "f(Object? o) {\n  const x = 0;\n  for (x in <int>[1, 2]) {\n    print(x);\n  }\n  if (o case (_) && 0) {}\n}\nclass A {\n  final int x, y;\n  A(this.x, [this.y = 0]);\n}\nclass C extends A {\n  final int c;\n  C(this.c, super._, [super._]);\n}\n",
        &[
            ("assignment_to_const", 3, 8, 1),
            ("unnecessary_wildcard_pattern", 6, 15, 1),
            ("duplicate_definition", 14, 29, 1),
            ("missing_default_value_for_parameter", 14, 29, 1),
        ],
    ),
    (
        "super_curinga.dart",
        "class A {\n  final int x, y;\n  A(this.x, [this.y = 0]);\n}\nclass C extends A {\n  C(super.x, [super._]);\n}\nclass D extends A {\n  D(super._, [super.y]);\n}\n",
        &[],
    ),
    // Packages and real projects (2026-10-12): capture only of variables from
    // outside the function, a guarded condition before 2.15, `/x.dart` in a
    // `lib/` library and a private constructor of another library.
    (
        "captura_local.dart",
        "void f(List<int> l) {\n  void g(Map<int, int>? m) {\n    m ??= {};\n    l.forEach((x) {\n      if (!m!.containsKey(x)) print(m.keys);\n    });\n  }\n  Map<int, int>? n;\n  l.forEach((x) {\n    if (n!.containsKey(x)) print(n.keys);\n  });\n  n = {};\n  g(null);\n}\n",
        &[],
    ),
    (
        "condicao_2_14.dart",
        "// @dart=2.14\nvoid f({List<String>? join}) {\n  final bool b = join != null;\n  if (b) print(join!.length);\n  var c = join != null;\n  if (c) print(join!.length);\n}\n",
        &[("unnecessary_non_null_assertion", 4, 20, 1)],
    ),
    (
        "lib/src/a.dart",
        "import '/z.dart';\nimport '/nao.dart';\nvoid f() {}\n",
        &[("unused_import", 1, 8, 9), ("uri_does_not_exist", 2, 8, 11)],
    ),
    ("lib/z.dart", "class Z {}\n", &[]),
    // A `:` after the first `/`, `?` or `#` is no scheme (3.6.2 and 3.14.5).
    (
        "uri_colon.dart",
        "export 'uri_colon.dart#x:y';\nexport './x:y.dart';\nexport 'uri_colon.dart?x:y';\n",
        &[
            ("uri_does_not_exist", 1, 8, 20),
            ("uri_does_not_exist", 2, 8, 12),
        ],
    ),
    // Constants through the primary constructor of an extension type, which is no element of
    // the model: as those of a class (3.6.2).
    (
        "primary_constants_lib.dart",
        "extension type const P(int v) {\n  const P.r(int a) : this.new(a);\n}\nextension type const G<T>(T v) {}\nextension type N(int v) {}\ntypedef AP = P;\n",
        &[],
    ),
    (
        "primary_constants.dart",
        "import 'primary_constants_lib.dart';\nimport 'primary_constants_lib.dart' as p;\nimport 'primary_constants_lib.dart' deferred as q;\nconst dynamic text = 's';\nconst dynamic number = 1;\nvar x = 1;\nconst a1 = P(number);\nconst a2 = P(text);\nconst a3 = p.P(text);\nconst a4 = const p.P(text);\nconst a5 = P.r(text);\nconst a6 = p.AP(text);\nconst a7 = p.P(x);\nconst a8 = const P(x);\nconst a9 = N(1);\nconst b1 = const p.N(1);\nconst b2 = q.P(1);\nconst b3 = q.P.new(1);\nconst b4 = q.G<int>(1);\nconst b5 = const q.P(1);\nconst b6 = q.P.r(1);\nconst b7 = const q.AP(1);\nconst b8 = {P(1), p.P(1)};\nconst b9 = {P(1): 1, 1: 2};\n@N(1)\n@q.P(1)\n@P(x)\nvoid f([P a = const P(1), P b = P(x)]) {\n  print(const P(x));\n  print(const [P(x)]);\n  const c = p.P(x);\n  const d = q.P(1);\n  const e = p.P(2);\n  print([c, d, e]);\n}\nclass C<T> {\n  f() => const G<T>(1 as dynamic);\n}\nvoid main() {}\n",
        &[
            ("const_eval_throws_exception", 8, 12, 7),
            ("const_eval_throws_exception", 9, 12, 9),
            ("const_eval_throws_exception", 10, 12, 15),
            ("const_eval_throws_exception", 11, 12, 9),
            ("const_eval_throws_exception", 12, 12, 10),
            ("const_initialized_with_non_constant_value", 13, 16, 1),
            ("const_with_non_constant_argument", 13, 16, 1),
            ("const_initialized_with_non_constant_value", 14, 20, 1),
            ("const_with_non_constant_argument", 14, 20, 1),
            ("const_initialized_with_non_constant_value", 15, 12, 4),
            ("const_with_non_const", 15, 12, 4),
            ("const_initialized_with_non_constant_value", 16, 12, 5),
            ("const_with_non_const", 16, 12, 5),
            ("const_deferred_class", 17, 12, 3),
            ("const_deferred_class", 18, 12, 7),
            ("const_deferred_class", 19, 12, 8),
            ("const_deferred_class", 20, 18, 3),
            ("const_deferred_class", 21, 12, 5),
            ("const_deferred_class", 22, 18, 4),
            ("equal_elements_in_const_set", 23, 19, 6),
            ("equal_keys_in_const_map", 24, 22, 1),
            ("non_constant_annotation_constructor", 25, 1, 5),
            ("invalid_annotation_from_deferred_library", 26, 2, 3),
            ("const_with_non_constant_argument", 27, 4, 1),
            ("non_constant_default_value", 28, 33, 4),
            ("const_with_non_constant_argument", 29, 17, 1),
            ("const_with_non_constant_argument", 30, 18, 1),
            ("non_constant_list_element", 30, 18, 1),
            ("const_initialized_with_non_constant_value", 31, 17, 1),
            ("const_with_non_constant_argument", 31, 17, 1),
            ("const_deferred_class", 32, 13, 3),
            ("const_eval_throws_exception", 37, 10, 24),
            ("const_with_type_parameters", 37, 18, 1),
        ],
    ),
    // The analyzer does not look at a deferred prefix before a constructor (3.6.2 and 3.14.5); the
    // front end does.
    (
        "deferred_tear_offs_lib.dart",
        "class K { const K(int x); const K.n(int x); }\nclass L<T> { const L(int x); }\nextension type const P(int v) {}\nextension type const G<T>(T v) {}\ntypedef AP = P;\n",
        &[],
    ),
    (
        "deferred_tear_offs.dart",
        "import 'deferred_tear_offs_lib.dart' deferred as q;\nconst a = [q.K.new];\nconst b = {1: q.K.n};\nconst c = (q.K.new, x: q.K.n);\nconst d = J(q.K.new);\nconst e = [q.P.new];\nconst f = {1: q.AP.new};\nconst g = (q.P.new, x: q.G<int>.new);\nconst h = J(q.P.new);\nconst i = q.K.new;\nconst j = q.G<int>.new;\nclass J {\n  const J(Object o);\n}\nclass H {\n  final Object o;\n  const H([this.o = q.K.new]);\n  const H.b([this.o = q.L<int>.new]);\n  const H.c([this.o = q.P.new]);\n}\n@J(q.K.new)\n@J(q.G<int>.new)\nvoid main() {\n  const k = q.K.new;\n  const l = q.P.new;\n  print(const [q.L<int>.new, q.G<int>.new]);\n  print([k, l]);\n}\n",
        &[],
    ),
    // `super.new(…)` in a constant runs the constructor of the superclass.
    (
        "assert_behind_super_new.dart",
        "class A { const A(int x) : assert(x > 0); }\nclass B extends A { const B() : super.new(-1); }\nconst b = B();\nvoid main() { print(b); }\n",
        &[("const_eval_throws_exception", 3, 11, 3)],
    ),
    (
        "cycle_through_super_new.dart",
        "class A { final Object o; const A() : o = const B(); }\nclass B extends A { const B() : super.new(); }\nvoid main() { const A(); }\n",
        &[
            ("recursive_constant_constructor", 1, 33, 1),
            ("recursive_constant_constructor", 2, 27, 1),
        ],
    ),
    // What is written, tested and unreachable around each construct (3.6.2 and 3.14.5).
    (
        "flow_analysis.dart",
        "import 'dart:async';\n\
         bool c() => true;\n\
         Null nul() => null;\n\
         void g(Object? o) {}\n\
         class C { final int? _f; final Object? _o; C(this._f, this._o); C? get n => null; C m(Object? a) => this; }\n\
         void a200(Object x) { Object o() => 's'; if (x is! int) return; try { g(0); } catch (e) { x = o(); rethrow; } finally { x.isEven; } }\n\
         void a201(Object x) { Object o() => 's'; if (x is! int) return; try { g(0); } catch (e) { (x, _) = (o(), 0); rethrow; } finally { x.isEven; } }\n\
         void a206(Object x) { Object o() => 's'; if (x is! int) return; try { g(0); } catch (e) { (() { x = o(); })(); rethrow; } finally { x.isEven; } }\n\
         void a207(Object x) { Object o() => 's'; if (x is! int) return; try { g(0); } catch (e) { late var z = (x = o()); g(z); rethrow; } finally { x.isEven; } }\n\
         void a211(Object x) { Object o() => 's'; if (x is! int) return; try { g(0); } catch (e) { g('${x = o()}'); rethrow; } finally { x.isEven; } }\n\
         void h7<T, N extends num, M extends num?>(Object o, T? t, N? nn, M? mm, FutureOr<int?> fo, dynamic dy) { FutureOr<int?> x = fo; if (x is! Future<int?>) { if (x != null) { x = Future<int?>.value(1); x = 3; x.isEven; } } }\n\
         void h8<T, N extends num, M extends num?>(Object o, T? t, N? nn, M? mm, FutureOr<int?> fo, dynamic dy) { FutureOr<int?> x = fo; if (x is! Future<int?>) { x!; x = Future<int?>.value(1); x = 3; x.isEven; } }\n\
         void i5(Object o, int? oq) { Object x = o; if (x is! int) return; try { g(0); } catch (e) { x = 's'; rethrow; } finally { x.isEven; } }\n\
         void i9(Object o, int? oq) { final int x; try { if (c()) { x = 1; throw 2; } } finally { if (c()) g(0); } x = 5; g(x); }\n\
         void i10(Object o, int? oq) { final int x; try { if (c()) { x = 1; throw 2; } } finally { g(c() && c()); } x = 5; g(x); }\n\
         void i11(Object o, int? oq) { final int x; try { if (c()) { x = 1; throw 2; } } finally { o.toString()?.length; } x = 5; g(x); }\n\
         void i12(Object o, int? oq) { final int x; try { if (c()) { x = 1; throw 2; } } finally { while (c()) {} } x = 5; g(x); }\n\
         void i16(Object o, int? oq) { final int x; try { if (c()) { x = 1; throw 2; } } finally { try { g(0); } catch (e) {} } x = 5; g(x); }\n\
         void i20(Object o, int? oq) { final int x; try { if (c()) { x = 1; throw 2; } } finally { assert(c()); } x = 5; g(x); }\n\
         void i39(Object o, int? oq) { Object x = o; while (c()) { if (x is int) x.isEven; late int y = (x = 's').hashCode; g(y); } }\n\
         void i40(Object o, int? oq) { Object x = o; var h = () { if (x is int) x.isEven; }; late int y = (x = 's').hashCode; g(y); h(); }\n\
         void i42(Object o, int? oq) { Object x = o; late final h = (x is int ? x.isEven : 0); late int y = (x = 's').hashCode; g(y); g(h); }\n\
         void i47(Object o, int? oq) { switch (o) { case var x: if (x is! int) return; var k = () => x.isEven; x = 's'; k(); } }\n\
         final j0 = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }();\n\
         final j2 = () { int? x = 1; final r = () { if (x != null) { x.isEven; } }; (() { x = null; })(); return r; }();\n\
         final j3 = () { int? x = 1; late final r = x.isEven; x = null; return r; }();\n\
         class J5 { static final j = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }(); }\n\
         class J6 { final j = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }(); }\n\
         class J7 { late final j = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }(); }\n\
         class J8 { final Object j; J8() : j = (() { int? x = 1; final r = () => x.isEven; x = null; return r(); })(); }\n\
         class J12 { final Object j, k; J12(int? x) : j = (x == null ? 0 : (() => x.isEven)()), k = (x = null) == 1; }\n\
         enum J16 { a; static final j = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }(); }\n\
         extension J17 on int { static final j = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }(); }\n\
         extension type J18(int i) { static final j = () { int? x = 1; final r = () => x.isEven; x = null; return r(); }(); }\n\
         void a203(Object x) { Object o() => 's'; if (x is! int) return; try { g(0); } catch (e) { for (x in [o()]) {} rethrow; } finally { x.isEven; } }\n\
         void a223(Object x) { Object o() => 's'; if (x is! int) return; try { for (x in [o()]) {} } catch (e) { g(0); } finally { x.isEven; } }\n\
         void a263(Object x) { Object o() => 's'; if (x is! int) return; late var k = x.isEven; for (x in [o()]) {} g(k); }\n\
         void d0(int? o, Object o2, List<int>? l) { int? x = o; g([for (; x == null;) x = 5]); x.isEven; }\n\
         void d1(int? o, Object o2, List<int>? l) { int? x = o; g([for (; x == null || c();) x = 5]); x.isEven; }\n\
         void d5(int? o, Object o2, List<int>? l) { int? x = o; g({for (; x == null;) 1: x = 5}); x.isEven; }\n\
         void d6(int? o, Object o2, List<int>? l) { int? x = o; g(<int?>{for (; x == null;) x = 5}); x.isEven; }\n\
         void d10(int? o, Object o2, List<int>? l) { int? x = o; g([if (c()) for (; x == null;) x = 5 else ...[x = 3]]); x.isEven; }\n\
         void d13(int? o, Object o2, List<int>? l) { Object x = o2; while (c()) { if (x is int) g(0); x = 's'; } x = 3; x.isEven; }\n\
         void d14(int? o, Object o2, List<int>? l) { Object x = o2; for (; c();) { if (x is int) g(0); x = 's'; } x = 3; x.isEven; }\n\
         void d16(int? o, Object o2, List<int>? l) { Object x = o2; for (; c(); x is int ? g(0) : g(1)) { } x = 3; x.isEven; }\n\
         void d19(int? o, Object o2, List<int>? l) { Object x = o2; while (c()) { if (x is int) g(0); return; } x = 3; x.isEven; }\n\
         void d20(int? o, Object o2, List<int>? l) { Object x = o2; while (c()) { if (x is int) continue; return; } x = 3; x.isEven; }\n\
         void d21(int? o, Object o2, List<int>? l) { Object x = o2; for (; c();) { if (x is int) continue; return; } x = 3; x.isEven; }\n\
         void d23(int? o, Object o2, List<int>? l) { Object x = o2; g([for (; c();) x is int ? 1 : 2]); x = 3; x.isEven; }\n\
         void d25(int? o, Object o2, List<int>? l) { Object x = o2; if (x is! num) return; while (c()) { if (x is int) g(0); } x = 3; x.isEven; }\n\
         void d34(int? o, Object o2, List<int>? l) { int? x = o; x?..compareTo(x.isEven ? 1 : 2); }\n\
         void d35(int? o, Object o2, List<int>? l) { int? x = o; x?..compareTo(1)..compareTo(x.isEven ? 1 : 2); }\n\
         void d36(int? o, Object o2, List<int>? l) { final k = C(1, 2); k._f?..compareTo(k._f.isEven ? 1 : 2); }\n\
         void e1(int? o, Object o2, C p) { late int k; final int q; final b = c() && (q = 1) == 1; if (b) q.isEven; }\n\
         void e2(int? o, Object o2, C p) { final int q; final b = c() || (q = 1) == 1; if (!b) q.isEven; }\n\
         void e5(int? o, Object o2, C p) { final k = C(1, 2); final b = c() && k._f != null; if (b) k._f.isEven; }\n\
         void e6(int? o, Object o2, C p) { final k = C(1, 2); final b = c() || k._f == null; if (!b) k._f.isEven; }\n\
         void e8(int? o, Object o2, C p) { final b = c() && p._f != null; if (b) p._f.isEven; }\n\
         void e9(int? o, Object o2, C p) { bool b; b = c() && p._f != null; if (b) p._f.isEven; }\n\
         void e10(int? o, Object o2, C p) { final b = p._f is int && p._o is int; if (b) { p._f.isEven; p._o.isEven; } }\n\
         void a1() { int q; nul() ?? (q = 1); g(q); }\n\
         void main() {}\n",
        &[
            ("undefined_getter", 6, 123, 6),
            ("undefined_getter", 7, 133, 6),
            ("undefined_getter", 8, 135, 6),
            ("undefined_getter", 9, 144, 6),
            ("undefined_getter", 10, 131, 6),
            ("unchecked_use_of_nullable_value", 11, 208, 6),
            ("unchecked_use_of_nullable_value", 12, 195, 6),
            ("undefined_getter", 13, 125, 6),
            ("assignment_to_final_local", 14, 107, 1),
            ("assignment_to_final_local", 15, 108, 1),
            ("invalid_null_aware_operator", 16, 103, 2),
            ("assignment_to_final_local", 16, 115, 1),
            ("assignment_to_final_local", 17, 108, 1),
            ("assignment_to_final_local", 18, 120, 1),
            ("assignment_to_final_local", 19, 106, 1),
            ("undefined_getter", 20, 75, 6),
            ("undefined_getter", 21, 74, 6),
            ("undefined_getter", 22, 74, 6),
            ("undefined_getter", 23, 95, 6),
            ("unchecked_use_of_nullable_value", 24, 47, 6),
            ("unchecked_use_of_nullable_value", 25, 63, 6),
            ("unchecked_use_of_nullable_value", 26, 46, 6),
            ("unchecked_use_of_nullable_value", 27, 64, 6),
            ("unchecked_use_of_nullable_value", 28, 57, 6),
            ("unchecked_use_of_nullable_value", 29, 62, 6),
            ("unchecked_use_of_nullable_value", 30, 75, 6),
            ("unchecked_use_of_nullable_value", 31, 76, 6),
            ("unchecked_use_of_nullable_value", 32, 67, 6),
            ("unchecked_use_of_nullable_value", 33, 76, 6),
            ("unchecked_use_of_nullable_value", 34, 81, 6),
            ("list_element_type_not_assignable", 35, 102, 3),
            ("undefined_getter", 35, 134, 6),
            ("list_element_type_not_assignable", 36, 82, 3),
            ("undefined_getter", 36, 125, 6),
            ("undefined_getter", 37, 80, 6),
            ("list_element_type_not_assignable", 37, 99, 3),
            ("unused_local_variable", 54, 44, 1),
        ],
    ),
    // Which statements of a `finally` change nothing, a `for`-`in` over a promoted
    // variable, and `this.x` in the initializer list (3.6.2 and 3.14.5).
    (
        "flow_analysis_of_finally.dart",
        "import 'dart:async';\n\
         class C { final int? _f = 1; final Object? _o = 1; int? get n => 1; void m() {} int? z; }\n\
         void g(Object? o) {}\n\
         void this_() {}\n\
         void A1(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c..n..n; } x = 5; g(x); }\n\
         void A2(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c..n; } x = 5; g(x); }\n\
         void A3(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c..m(); } x = 5; g(x); }\n\
         void A4(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c..z = 1; } x = 5; g(x); }\n\
         void A5(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.._f; } x = 5; g(x); }\n\
         void A6(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c..m()..m(); } x = 5; g(x); }\n\
         void A7(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { C()..m(); } x = 5; g(x); }\n\
         void A8(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(c..m()); } x = 5; g(x); }\n\
         void A9(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.n; } x = 5; g(x); }\n\
         void A10(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c?..m(); } x = 5; g(x); }\n\
         void A11(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { [c..m()]; } x = 5; g(x); }\n\
         void A12(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { void h() {} h(); } x = 5; g(x); }\n\
         void A13(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { void h() {} } x = 5; g(x); }\n\
         void A14(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { int h() => 1; h(); } x = 5; g(x); }\n\
         void A15(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { final h = () => 1; h(); } x = 5; g(x); }\n\
         void A16(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { [if (b) 1]; } x = 5; g(x); }\n\
         void A17(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { [if (true) 1]; } x = 5; g(x); }\n\
         void A18(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { [for (;b;) 1]; } x = 5; g(x); }\n\
         void A19(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { [...[1]]; } x = 5; g(x); }\n\
         void A20(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { [...?c.z == null ? null : [1]]; } x = 5; g(x); }\n\
         void A21(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b ? 1 : 2; } x = 5; g(x); }\n\
         void A22(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b || b; } x = 5; g(x); }\n\
         void A23(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b && b; } x = 5; g(x); }\n\
         void A24(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b; } x = 5; g(x); }\n\
         void A25(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.n ?? 1; } x = 5; g(x); }\n\
         void A26(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.z ??= 1; } x = 5; g(x); }\n\
         void A27(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.n?.abs(); } x = 5; g(x); }\n\
         void A28(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c?.m(); } x = 5; g(x); }\n\
         void A29(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { switch (1) { case 1: } } x = 5; g(x); }\n\
         void A30(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { switch (1) { default: } } x = 5; g(x); }\n\
         void A31(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { switch (1) { } } x = 5; g(x); }\n\
         void A32(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(switch (1) { _ => 1 }); } x = 5; g(x); }\n\
         void A33(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { try { } finally { } } x = 5; g(x); }\n\
         void A34(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { try { g(1); } finally { g(2); } } x = 5; g(x); }\n\
         void A35(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { try { g(1); } catch (_) { } } x = 5; g(x); }\n\
         void A36(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { L: { } } x = 5; g(x); }\n\
         void A37(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { L: g(1); } x = 5; g(x); }\n\
         void A38(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { L: { break L; } } x = 5; g(x); }\n\
         void A39(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { assert(b); } x = 5; g(x); }\n\
         void A40(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { { } } x = 5; g(x); }\n\
         void A41(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { { g(1); } } x = 5; g(x); }\n\
         void A42(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { if (b) { } } x = 5; g(x); }\n\
         void A43(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { if (b case true) { } } x = 5; g(x); }\n\
         void A44(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(b is bool); } x = 5; g(x); }\n\
         void A45(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(1 is int); } x = 5; g(x); }\n\
         void A46(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b is! bool; } x = 5; g(x); }\n\
         void A47(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b!; } x = 5; g(x); }\n\
         void A48(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b as bool; } x = 5; g(x); }\n\
         void A49(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b as Object; } x = 5; g(x); }\n\
         void A50(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { !b; } x = 5; g(x); }\n\
         void A51(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(!b); } x = 5; g(x); }\n\
         void A52(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b == b; } x = 5; g(x); }\n\
         void A53(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b != null; } x = 5; g(x); }\n\
         void A54(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(b != null); } x = 5; g(x); }\n\
         void A55(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { throw 1; } x = 5; g(x); }\n\
         void A56(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { return; } x = 5; g(x); }\n\
         void A57(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { for (;;) { } } x = 5; g(x); }\n\
         void A58(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { for (;;) { break; } } x = 5; g(x); }\n\
         void A59(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { do { } while (b); } x = 5; g(x); }\n\
         void A60(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { while (b) { } } x = 5; g(x); }\n\
         void A61(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { while (false) { } } x = 5; g(x); }\n\
         void A62(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { for (var i in [1]) { } } x = 5; g(x); }\n\
         void A63(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { for (final i in [1]) g(i); } x = 5; g(x); }\n\
         void A64(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { (1, 2); } x = 5; g(x); }\n\
         void A65(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g((a: 1)); } x = 5; g(x); }\n\
         void A66(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { '${b}'; } x = 5; g(x); }\n\
         void A67(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(() { }); } x = 5; g(x); }\n\
         void A68(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(() { b; }); } x = 5; g(x); }\n\
         void A69(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { late int y = 1; } x = 5; g(x); }\n\
         void A70(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { late int y; } x = 5; g(x); }\n\
         void A71(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c._f is int; } x = 5; g(x); }\n\
         void A72(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c._f != null; } x = 5; g(x); }\n\
         void A73(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c._f!; } x = 5; g(x); }\n\
         void A74(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c._o as int; } x = 5; g(x); }\n\
         void A75(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c._o as Object?; } x = 5; g(x); }\n\
         void A76(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { const k = 1; } x = 5; g(x); }\n\
         void A77(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { x; } x = 5; g(x); }\n\
         void A78(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { g(c.._f..m()); } x = 5; g(x); }\n\
         void A79(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { (b); } x = 5; g(x); }\n\
         void A80(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.toString(); } x = 5; g(x); }\n\
         void A81(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { b = b; } x = 5; g(x); }\n\
         void A82(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.z = 1; } x = 5; g(x); }\n\
         void A83(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { c.z = b ? 1 : 2; } x = 5; g(x); }\n\
         void A84(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { this_(); } x = 5; g(x); }\n\
         void A86(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { (_, _) = (1, 2); } x = 5; g(x); }\n\
         void A87(bool b, C c) { final int x; try { if (b) { x = 1; throw 2; } } finally { (b, _) = (true, 2); } x = 5; g(x); }\n\
         void bB1() { num x = 0; if (x is int) { for (x in [1.5]) {} } }\n\
         void bB3() { Object x = 0; if (x is int) { for (x in ['a']) {} } }\n\
         void bB6() async { num x = 0; if (x is int) { await for (x in Stream.fromIterable([1.5])) {} } }\n\
         void bB7() { num x = 0; if (x is int) { g([for (x in [1.5]) x]); } }\n\
         class bD1 { int? x; final int Function()? f; bD1(this.x) : f = (x == null ? null : () => x + 1) { x = 0; } }\n\
         class bD2 { int? x; final int Function()? f; bD2(this.x) : f = (x == null ? null : () => x + 1) { this.x = 0; } }\n\
         class bD3 { int? x; final int Function()? f; bD3(this.x) : f = (x == null ? null : () => x + 1) { { int x = 0; x = 1; g(x); } } }\n\
         class bD4 { final int Function()? f; bD4(int? x) : f = (x == null ? null : () => x + 1) { x = 0; } }\n\
         class bD6 { int? x; final int Function()? f; bD6(this.x) : f = (x == null ? null : () => x + 1) { () { x = 0; }(); } }\n\
         void main() {}\n",
        &[
            ("assignment_to_final_local", 5, 93, 1),
            ("assignment_to_final_local", 6, 90, 1),
            ("assignment_to_final_local", 7, 92, 1),
            ("assignment_to_final_local", 8, 94, 1),
            ("assignment_to_final_local", 9, 91, 1),
            ("assignment_to_final_local", 10, 97, 1),
            ("assignment_to_final_local", 11, 94, 1),
            ("assignment_to_final_local", 12, 95, 1),
            ("invalid_null_aware_operator", 14, 84, 3),
            ("assignment_to_final_local", 14, 94, 1),
            ("assignment_to_final_local", 15, 95, 1),
            ("unused_element", 17, 88, 1),
            ("assignment_to_final_local", 19, 109, 1),
            ("assignment_to_final_local", 20, 97, 1),
            ("assignment_to_final_local", 21, 100, 1),
            ("assignment_to_final_local", 22, 100, 1),
            ("assignment_to_final_local", 24, 117, 1),
            ("assignment_to_final_local", 25, 96, 1),
            ("assignment_to_final_local", 26, 93, 1),
            ("assignment_to_final_local", 27, 93, 1),
            ("assignment_to_final_local", 29, 95, 1),
            ("assignment_to_final_local", 30, 96, 1),
            ("assignment_to_final_local", 31, 97, 1),
            ("invalid_null_aware_operator", 32, 84, 2),
            ("assignment_to_final_local", 32, 93, 1),
            ("assignment_to_final_local", 33, 108, 1),
            ("assignment_to_final_local", 34, 109, 1),
            ("assignment_to_final_local", 35, 100, 1),
            ("assignment_to_final_local", 36, 111, 1),
            ("assignment_to_final_local", 39, 113, 1),
            ("unused_label", 40, 83, 2),
            ("assignment_to_final_local", 40, 92, 1),
            ("unused_label", 41, 83, 2),
            ("assignment_to_final_local", 41, 94, 1),
            ("assignment_to_final_local", 42, 101, 1),
            ("assignment_to_final_local", 43, 96, 1),
            ("assignment_to_final_local", 46, 96, 1),
            ("assignment_to_final_local", 47, 106, 1),
            ("unnecessary_type_check", 48, 85, 9),
            ("unnecessary_type_check", 49, 85, 8),
            ("unnecessary_type_check", 50, 83, 10),
            ("unnecessary_non_null_assertion", 51, 84, 1),
            ("unnecessary_cast", 52, 83, 9),
            ("unnecessary_null_comparison", 57, 85, 7),
            ("unnecessary_null_comparison", 58, 87, 7),
            ("assignment_to_final_local", 59, 94, 1),
            ("dead_code", 59, 94, 12),
            ("assignment_to_final_local", 60, 93, 1),
            ("dead_code", 60, 93, 12),
            ("assignment_to_final_local", 61, 98, 1),
            ("dead_code", 61, 98, 12),
            ("assignment_to_final_local", 62, 105, 1),
            ("assignment_to_final_local", 63, 103, 1),
            ("assignment_to_final_local", 64, 99, 1),
            ("dead_code", 65, 97, 3),
            ("assignment_to_final_local", 65, 103, 1),
            ("unused_local_variable", 66, 92, 1),
            ("assignment_to_final_local", 66, 108, 1),
            ("assignment_to_final_local", 67, 112, 1),
            ("unused_local_variable", 73, 92, 1),
            ("assignment_to_final_local", 73, 101, 1),
            ("unused_local_variable", 74, 92, 1),
            ("assignment_to_final_local", 74, 97, 1),
            ("assignment_to_final_local", 77, 92, 1),
            ("assignment_to_final_local", 78, 98, 1),
            ("unnecessary_cast", 79, 83, 15),
            ("unused_local_variable", 80, 89, 1),
            ("assignment_to_final_local", 80, 98, 1),
            ("read_potentially_unassigned_final", 81, 83, 1),
            ("assignment_to_final_local", 82, 100, 1),
            ("assignment_to_final_local", 85, 92, 1),
            ("assignment_to_final_local", 87, 102, 1),
            ("assignment_to_final_local", 89, 102, 1),
            ("assignment_to_final_local", 90, 105, 1),
            ("list_element_type_not_assignable", 91, 52, 3),
            ("list_element_type_not_assignable", 92, 55, 3),
            ("list_element_type_not_assignable", 93, 84, 3),
            ("list_element_type_not_assignable", 94, 55, 3),
            ("unchecked_use_of_nullable_value", 98, 84, 1),
        ],
    ),
    // The type arguments of the literal of a class (3.6.2 and 3.14.5).
    (
        "arguments_of_a_type_literal.dart",
        "class E<X> { const E(); }\nclass C<T> {\n  static Object? m() => [E<List<T>>, E<T Function()>, (E<T>).hashCode, E<int, T>];\n}\nenum D<T> { a; static final b = E<T>; }\nextension X<T> on List<T> { static final a = E<T>; }\nvoid main() => print([E<Foo>, E<main>, E<E<int, int>>, E<E<Foo>>, C.m(), D.b, X.a]);\n",
        &[
            ("type_parameter_referenced_by_static", 3, 33, 1),
            ("type_parameter_referenced_by_static", 3, 40, 1),
            ("type_parameter_referenced_by_static", 3, 58, 1),
            ("wrong_number_of_type_arguments", 3, 73, 8),
            ("type_parameter_referenced_by_static", 3, 79, 1),
            ("type_parameter_referenced_by_static", 5, 35, 1),
            ("type_parameter_referenced_by_static", 6, 48, 1),
            ("non_type_as_type_argument", 7, 25, 3),
            ("non_type_as_type_argument", 7, 33, 4),
            ("wrong_number_of_type_arguments", 7, 42, 11),
            ("non_type_as_type_argument", 7, 60, 3),
        ],
    ),
    // The constructors that a mixin application forwards are links of the graph (3.6.2 and 3.14.5).
    // A cycle that ends is an error too; for a compiler it is not (`cfe_3_6_2.txt`).
    (
        "cycle_through_a_forwarded_super.dart",
        "mixin M {}\nclass N = A with M;\nclass A { final Object? x; const A.n() : x = const B(); }\nclass B extends N { const B() : super.n(); }\nvoid main() => print(const B());\n",
        &[
            ("recursive_constant_constructor", 3, 34, 1),
            ("recursive_constant_constructor", 4, 27, 1),
        ],
    ),
    (
        "cycle_through_an_implicit_super.dart",
        "mixin M {}\nclass N = A with M;\nclass A { final Object? x; const A() : x = const B(); }\nclass B extends N { const B(); }\nvoid main() => print(const B());\n",
        &[
            ("recursive_constant_constructor", 3, 34, 1),
            ("recursive_constant_constructor", 4, 27, 1),
        ],
    ),
    (
        "cycle_through_a_factory.dart",
        "mixin M {}\nclass A { final Object? x; const A.n() : x = const I(); }\nclass N = A with M implements I;\nclass I { const factory I() = N.n; }\nvoid main() => print(const I());\n",
        &[("recursive_constant_constructor", 2, 34, 1)],
    ),
    (
        "cycle_through_a_factory_of_the_class.dart",
        "class A {\n  final Object? a;\n  const A() : a = const A.f();\n  const factory A.f() = A;\n}\nvoid main() => print(const A());\n",
        &[("recursive_constant_constructor", 3, 9, 1)],
    ),
    (
        "cycle_through_two_factories.dart",
        "class A { final Object? a; const A() : a = const B(); const factory A.f() = A; }\nabstract class B implements A { const factory B() = B.g; const factory B.g() = C; }\nclass C extends A implements B { const C(); }\nvoid main() => print([const A(), const B(), const A.f()]);\n",
        &[
            ("recursive_constant_constructor", 1, 34, 1),
            ("recursive_constant_constructor", 3, 40, 1),
        ],
    ),
    (
        "cycle_through_an_annotation.dart",
        "mixin M {}\nclass N = A with M;\nclass A { final Object? x; const A.n() : x = const N.n(); }\n@N.n()\nvoid main() => print(\"annotated\");\n",
        &[("recursive_constant_constructor", 3, 34, 1)],
    ),
    (
        "cycle_through_a_creation.dart",
        "mixin M {}\nclass N = A with M;\nclass A { final Object? x; const A.n() : x = const N.n(); }\nvoid main() => print(const N.n());\n",
        &[("recursive_constant_constructor", 3, 34, 1)],
    ),
    (
        "cycle_through_an_implicit_creation.dart",
        "mixin M {}\nclass N = A with M;\nclass A { final Object? x; const A.n() : x = k; }\nconst A k = N.n();\nvoid main() => print(k);\n",
        &[
            ("recursive_constant_constructor", 3, 34, 1),
            ("recursive_compile_time_constant", 4, 9, 1),
        ],
    ),
    (
        "cycle_that_ends.dart",
        "class A { final Object? x; const A(bool b) : x = b ? const A(false) : null; }\nclass Z { A f() => const A(true); }\nvoid main() => print(Z().f().x);\n",
        &[("recursive_constant_constructor", 1, 34, 1)],
    ),
    // What a deferred library holds is no constant, also behind the primary constructor of an
    // extension type and as the field of one (3.6.2 and 3.14.5).
    (
        "deferred_lib.dart",
        "extension type const E(int v) { static const zero = 0; }\nclass C { static const zero = 0; }\nextension type P._(int v) { P.new(int v) : this._(v); P.named(int v) : this._(v); }\nconst int value = 3;\n",
        &[],
    ),
    (
        "deferred.dart",
        "import 'deferred_lib.dart' deferred as q;\nconst a = q.E.zero;\nconst b = q.C.zero;\nconst c = q.P.new;\nconst d = q.P.named;\nconst e = P(q.value);\nconst f = C(q.value);\nconst g = [P(q.value)];\nconst h = [C(q.value)];\nconst i = P(1 + q.value);\nconst j = C(1 + q.value);\n@P(q.value)\n@C(q.value)\nvoid main() {}\nclass C { const C(int v); }\nextension type const P(int v) {}\n",
        &[
            (
                "const_initialized_with_non_constant_value_from_deferred_library",
                2,
                13,
                1,
            ),
            (
                "const_initialized_with_non_constant_value_from_deferred_library",
                3,
                13,
                1,
            ),
            ("const_initialized_with_non_constant_value", 6, 15, 5),
            ("collection_element_from_deferred_library", 6, 15, 5),
            ("const_initialized_with_non_constant_value", 7, 15, 5),
            ("collection_element_from_deferred_library", 7, 15, 5),
            ("const_initialized_with_non_constant_value", 8, 16, 5),
            ("collection_element_from_deferred_library", 8, 16, 5),
            ("non_constant_list_element", 8, 16, 5),
            ("const_initialized_with_non_constant_value", 9, 16, 5),
            ("collection_element_from_deferred_library", 9, 16, 5),
            ("non_constant_list_element", 9, 16, 5),
            ("const_initialized_with_non_constant_value", 10, 19, 5),
            ("collection_element_from_deferred_library", 10, 19, 5),
            ("const_initialized_with_non_constant_value", 11, 19, 5),
            ("collection_element_from_deferred_library", 11, 19, 5),
            (
                "invalid_annotation_constant_value_from_deferred_library",
                12,
                6,
                5,
            ),
            (
                "invalid_annotation_constant_value_from_deferred_library",
                13,
                6,
                5,
            ),
        ],
    ),
    // A constant factory that redirects to the primary constructor of an extension type checks
    // its argument, and a tear-off of one has no type parameter (3.6.2 and 3.14.5).
    (
        "primary_targets.dart",
        "extension type const E<T>(T value) {\n  const E.pass(dynamic x) : this(x);\n  const factory E.make(dynamic x) = E<T>.pass;\n  const factory E.direct(T x) = E<T>;\n}\nextension type const F(int value) {\n  const F.pass(dynamic x) : this(x);\n  const factory F.make(dynamic x) = F.pass;\n  const factory F.direct(int x) = F;\n}\nconst dynamic s = 's';\nconst Object? a = E<int>.make('s');\nconst b = F.make('s');\nconst Object? c = E<int>.direct(s);\nconst Object? d = F.direct(s);\nconst Object? e = E<String>.direct(s);\nclass G<T> {\n  f() => const [E<T>.new, E<T>.pass];\n}\nclass H<T> {\n  const H();\n  f() => const [H<T>.new];\n}\nvoid main() {}\n",
        &[
            ("const_eval_throws_exception", 12, 19, 16),
            ("const_eval_throws_exception", 13, 11, 11),
            ("const_eval_throws_exception", 14, 19, 16),
            ("const_eval_throws_exception", 15, 19, 11),
            ("const_with_type_parameters", 18, 19, 1),
            ("const_with_type_parameters", 18, 29, 1),
            ("const_with_type_parameters", 22, 19, 1),
        ],
    ),
    // A constant factory that redirects through an alias checks its argument, and the argument of
    // a named parameter that is no constant has the general code (3.6.2).
    (
        "aliased_targets.dart",
        "extension type const E(int v) {\n  const factory E.f(int x) = A;\n}\ntypedef A = E;\nclass C<T> {\n  const C(T v);\n  const C.named({required T v});\n  const factory C.f(T x) = B<T>;\n}\ntypedef B<X> = C<X>;\nconst dynamic text = 's';\nconst dynamic number = 3;\nvar y = 1;\nconst Object? a = E.f(text);\nconst Object? b = E.f(number);\nconst Object? c = C<int>.f(text);\nconst Object? d = C<int>.f(number);\nvoid main() {\n  final E e = const E(text);\n  final C f = const C.named(v: y);\n  print([a, b, c, d, e, f]);\n}\n",
        &[
            ("const_eval_throws_exception", 14, 19, 9),
            ("const_eval_throws_exception", 16, 19, 14),
            ("const_eval_throws_exception", 19, 15, 13),
            ("invalid_constant", 20, 32, 1),
        ],
    ),
    (
        "privado_lib.dart",
        "class Class {\n  Class._constructor();\n  Class();\n}\n",
        &[("unused_element", 2, 9, 12)],
    ),
    (
        "privado_uso.dart",
        "import 'privado_lib.dart';\nimport 'privado_lib.dart' as p;\nmain() {\n  new Class._constructor();\n  new p.Class._constructor();\n  Class();\n}\n",
        &[
            ("new_with_undefined_constructor", 4, 13, 12),
            ("new_with_undefined_constructor", 5, 15, 12),
        ],
    ),
    // Private static member of another library (2026-10-12).
    (
        "privado_estatico_lib.dart",
        "enum E2 { _A, b }\nclass C { static int _s = 0; static void _m() {} static int get pub => _s; }\n",
        &[("unused_field", 1, 11, 2), ("unused_element", 2, 42, 2)],
    ),
    (
        "privado_estatico_uso.dart",
        "import 'privado_estatico_lib.dart';\nvoid f() {\n  print(E2._A);\n  print(C._s);\n  C._m();\n  C._s = 1;\n  print(C.pub);\n}\nvoid g() {\n  C._s += 1;\n  C._s++;\n}\n",
        &[
            ("undefined_enum_constant", 3, 12, 2),
            ("undefined_getter", 4, 11, 2),
            ("undefined_method", 5, 5, 2),
            ("private_setter", 6, 5, 2),
            ("private_setter", 10, 5, 2),
            ("undefined_getter", 10, 5, 2),
            ("private_setter", 11, 5, 2),
            ("undefined_getter", 11, 5, 2),
        ],
    ),
    // `f.call` read with `f: Function` and the invocation of `Null`/`Never?` (2026-10-12).
    (
        "call_de_function.dart",
        "void f(Function a, void Function(int) b) {\n  var x = a.call;\n  var y = (a).call;\n  var z = b.call;\n  int i = x;\n  int j = y;\n  int k = z;\n  print([i, j, k]);\n}\nvoid g(Function a) {\n  var r = a.call();\n  int i = r;\n  a.call;\n  print(i);\n}\n",
        &[
            ("invalid_assignment", 5, 11, 1),
            ("invalid_assignment", 6, 11, 1),
            ("invalid_assignment", 7, 11, 1),
        ],
    ),
    (
        "invocacao_de_null.dart",
        "void f(Never? x, Null y, void Function()? z) {\n  x();\n  y();\n  z();\n  null();\n  y(1, 2);\n  print(1);\n}\n",
        &[
            ("unchecked_use_of_nullable_value", 2, 3, 1),
            ("invalid_use_of_null_value", 3, 3, 1),
            ("unchecked_use_of_nullable_value", 4, 3, 1),
            ("invalid_use_of_null_value", 5, 3, 4),
            ("invalid_use_of_null_value", 6, 3, 1),
        ],
    ),
    // `values` and the named primary constructor as members; unnamed `A.new(…)` (2026-10-12).
    (
        "conflito_variavel_de_tipo.dart",
        "enum E<values> { a }\nenum F<a> { a }\nextension type A<T>.T(int it) {}\nextension type B<U>.named(int it) {}\nextension type C<it>(int it) {}\n",
        &[
            ("conflicting_type_variable_and_member", 1, 8, 6),
            ("conflicting_type_variable_and_member", 2, 8, 1),
            ("conflicting_type_variable_and_member", 3, 18, 1),
            ("conflicting_type_variable_and_member", 5, 18, 2),
        ],
    ),
    (
        "primario_new.dart",
        "extension type A.new(int it) {\n  A(this.it);\n}\n",
        &[("duplicate_constructor", 2, 3, 1)],
    ),
    // A synthetic identifier is not an undefined name, so it does not
    // suppress the import warnings (2026-10-13).
    (
        "await_sintetico.dart",
        "import 'dart:async';\nget await => 4;\ntest1() async {\n  var y = await;\n}\n",
        &[
            ("unused_import", 1, 8, 12),
            ("unused_local_variable", 4, 7, 1),
            ("missing_identifier", 4, 16, 1),
        ],
    ),
    // `this` in an initializer has the class's type; `this?.m()` is read as
    // `this.<synthetic>?.m()` (2026-10-13).
    (
        "this_no_inicializador.dart",
        "class B {\n  int x = 0;\n  B();\n  B.n();\n  B.a() : this.foo;\n  B.b() : x = this.bar;\n  B.c() : this?.n();\n}\n",
        &[
            ("invalid_reference_to_this", 5, 11, 4),
            ("missing_assignment_in_initializer", 5, 11, 4),
            ("initializer_for_non_existent_field", 5, 11, 8),
            ("undefined_getter", 5, 16, 3),
            ("invalid_reference_to_this", 6, 15, 4),
            ("undefined_getter", 6, 20, 3),
            ("invalid_reference_to_this", 7, 11, 4),
            ("missing_assignment_in_initializer", 7, 11, 4),
            ("expected_token", 7, 15, 2),
            ("initializer_for_non_existent_field", 7, 11, 9),
        ],
    ),
    // Pub-cache FP of `unchecked_use_of_nullable_value` (2026-10-13): `T?`
    // promoted by `is R` to `T & R`; `r?.w(1)()` shorts the invocation too;
    // the assert message sees the condition's false branch.
    (
        "nulos_pub_cache.dart",
        "class R {\n  int get h => 1;\n  int Function() w(int x) => () => x;\n}\nvoid f<T>(T? d, R? r, String? s) {\n  if (d is R) print(d.h);\n  var x = r?.w(1)();\n  int y = r?.w(1)();\n  assert(s == null || s.isEmpty, s.length);\n  assert(true, s.length);\n  print([x, y]);\n}\n",
        &[
            ("invalid_assignment", 8, 11, 9),
            ("unchecked_use_of_nullable_value", 10, 18, 6),
        ],
    ),
    // `[m]` in a type's comment resolves `m` on the type, through the imported
    // extensions that apply to it (stream_transform; 2026-10-13).
    (
        "doc_ext_s.dart",
        "import 'doc_ext_e.dart';\nextension S<T> on Stream<T> {\n  /// See [expandIt].\n  Stream<T> sw() => this;\n}\n",
        &[],
    ),
    (
        "doc_ext_e.dart",
        "import 'doc_ext_s.dart';\nextension E<T> on Stream<T> {\n  /// See [sw].\n  Stream<T> expandIt() => this;\n}\n",
        &[],
    ),
    (
        "doc_ext_c.dart",
        "import 'doc_ext_e.dart';\nimport 'doc_ext_s.dart' as p;\nabstract class C<T> extends Stream<T> {\n  /// [expandIt] and [sw]\n  void m() {}\n}\n",
        &[],
    ),
    (
        "doc_ext_d.dart",
        "import 'doc_ext_e.dart';\nclass D {\n  /// [expandIt]\n  void m() {}\n}\n",
        &[("unused_import", 1, 8, 16)],
    ),
    // An `if (… case …)` in a case's body does not replace the `switch`'s
    // scrutinee: `case null` keeps promoting it for the later cases (sass;
    // 2026-10-13).
    (
        "caso_aninhado.dart",
        "int? peek() => null;\nvoid f() {\n  switch (peek()) {\n    case null:\n      return;\n    case 1:\n      if (peek() case int(isEven: true) || 3) {\n        print(0);\n      }\n    case >= 3 && <= 9:\n      print(1);\n  }\n  switch (peek()) {\n    case 1:\n      print([if (peek() case 4) 1]);\n    case > 3:\n      print(2);\n  }\n}\n",
        &[("unchecked_use_of_nullable_value", 16, 10, 1)],
    ),
    // `identical(x, null)` of `dart:core` promotes like `x == null`
    // (ngcompiler; 2026-10-13).
    (
        "identical_nulo.dart",
        "import 'dart:core' as core;\nimport 'dart:core';\nclass N { N? next; int v = 0; }\nvoid f(N? n, int? i) {\n  N? c = n;\n  while (!identical(c, null)) {\n    print(c.v);\n    c = c.next;\n  }\n  if (identical(null, i)) return;\n  print(i.isEven);\n  if (core.identical(n, null)) return;\n  print(n.v);\n}\nbool identical2(Object? a, Object? b) => true;\nvoid g(int? i) {\n  if (identical2(i, null)) return;\n  print(i.isEven);\n}\n",
        &[("unchecked_use_of_nullable_value", 18, 11, 6)],
    ),
    // A `const` redirecting factory passes its type arguments to the written
    // target (`Stream.empty() = _EmptyStream<T>`; http, sass, async; 2026-10-13).
    (
        "fabrica_redirecionada.dart",
        "import 'dart:async';\nfinal class BS extends StreamView<List<int>> {\n  const BS(super.stream);\n}\nconst x = BS(Stream.empty());\nconst y = Stream<int>.empty();\nconst z = StreamView<int>(Stream.empty());\n",
        &[],
    ),
    // A `late final` field without an initializer has a setter that a setter
    // with `@override` overrides (code_builder; 2026-10-13).
    (
        "late_final_setter.dart",
        "abstract class A {\n  late final String name;\n  late final int x = 1;\n  final int y = 2;\n}\nclass B extends A {\n  @override\n  set name(String v) {}\n  @override\n  set x(int v) {}\n  @override\n  set y(int v) {}\n}\nvoid f(A a) {\n  a.name = 's';\n}\nabstract class I { late final String q; }\nclass J implements I {\n  @override\n  String get q => '';\n  @override\n  set q(String v) {}\n}\nmixin M { late final int r; }\nclass K with M {\n  @override\n  set r(int v) {}\n}\n",
        &[
            ("override_on_non_overriding_member", 10, 7, 1),
            ("override_on_non_overriding_member", 12, 7, 1),
        ],
    ),
    // UP of an extension type that implements `Object` and a class is `Object`
    // (limitless_ui with package:web; 2026-10-13).
    (
        "up_tipo_de_extensao.dart",
        "class A {}\nclass B {}\nextension type E(B b) implements Object {}\nextension type G(B b) {}\nvoid f(E? x, A a, G? z) {\n  int i = x ?? a;\n  int l = z ?? a;\n  print([i, l]);\n}\n",
        &[
            ("invalid_assignment", 6, 11, 6),
            ("invalid_assignment", 7, 11, 6),
        ],
    ),
    // `List<int>? <# List<T>` constrains `T :> int`: the analyzer's gatherer
    // goes on after the `P0?` rule fails, and the interface rule ignores the
    // `?` (2026-10-13).
    (
        "argumento_anulavel_inferencia.dart",
        "class C5 {\n  List<int>? bad;\n  f<T>(List<T> x) {}\n}\nT? g<T>(List<T> x) => null;\nvoid h(C5 c, List<int>? l) {\n  c.f(c.bad);\n  List<int> y = g(l);\n  print(y);\n}\n",
        &[
            ("argument_type_not_assignable", 7, 7, 5),
            ("invalid_assignment", 8, 17, 4),
            ("argument_type_not_assignable", 8, 19, 1),
        ],
    ),
    // A plain `=` has no `readElement`: a deprecated getter does not count
    // when only the setter is written (analyzer's resolve_file.dart; 2026-10-13).
    (
        "obsoleto_so_setter.dart",
        "class C {\n  int _o = 0;\n  @Deprecated('use x')\n  int get o => _o;\n  set o(int v) => _o = v;\n  int _p = 0;\n  int get p => _p;\n  @Deprecated('use y')\n  set p(int v) => _p = v;\n}\nvoid f(C c) {\n  c.o = 1;\n  c.o += 1;\n  c.o ??= 2;\n  c.o++;\n  c.p = 1;\n  c.p += 1;\n  print(c.o);\n}\n",
        &[
            ("deprecated_member_use_from_same_package", 13, 5, 1),
            ("deprecated_member_use_from_same_package", 14, 5, 1),
            ("dead_null_aware_expression", 14, 11, 1),
            ("deprecated_member_use_from_same_package", 15, 3, 3),
            ("deprecated_member_use_from_same_package", 16, 5, 1),
            ("deprecated_member_use_from_same_package", 17, 5, 1),
            ("deprecated_member_use_from_same_package", 18, 11, 1),
        ],
    ),
    // A comment ending in `.` before a member is not the `.` of a recovered
    // constructor name (2026-10-13).
    (
        "comentario_antes_do_membro.dart",
        "class A2 {\n  // Intentionally abstract method.\n  method();\n}\nclass B {\n  B();\n  A.make() {}\n  method();\n}\n",
        &[
            ("concrete_class_with_abstract_member", 3, 3, 9),
            ("invalid_constructor_name", 7, 3, 1),
            ("concrete_class_with_abstract_member", 8, 3, 9),
        ],
    ),
    // A compound assignment does not use the operator of a generic extension
    // (`visitAssignmentExpression` keeps the substituted member; 2026-10-13).
    (
        "operador_de_extensao_generica.dart",
        "extension<T> on T Function(T) {\n  T Function(T) operator*(T Function(T) other) {\n    return (value) => this(other(value));\n  }\n}\nextension on int {\n  int operator %(int o) => 0;\n}\nextension<T> on List<T> {\n  List<T> operator -(int o) => this;\n}\nextension<T> on Set<T> {\n  Set<T> operator ~/(int o) => this;\n}\nvoid f() {\n  var g = (int i) => i + 1;\n  g *= (i) => i + 10;\n  print(g(0));\n  var x = 1;\n  x %= 2;\n  var l = [1];\n  l -= 1;\n  l = l - 1;\n  var s = {1};\n  s ~/= 2;\n  print([x, l, s]);\n}\n",
        &[
            ("unused_element", 2, 25, 1),
            ("unused_element", 7, 16, 1),
            ("unused_element", 13, 19, 2),
        ],
    ),
    // Only a non-nullable interface type tears off its `call` (2026-10-13).
    (
        "call_implicito_anulavel.dart",
        "class C {\n  void call(int a) {}\n}\nvoid f(C? c, Iterable<C?> cs) {\n  void Function(int) g = c;\n  print(g);\n  for (void Function(int) h in cs) { h; }\n  for (var h in cs) { void Function(int) k = h; print(k); }\n}\n",
        &[
            ("invalid_assignment", 5, 26, 1),
            ("for_in_of_invalid_element_type", 7, 32, 2),
            ("invalid_assignment", 8, 46, 1),
        ],
    ),
    // The `for-in` element passes by the tear-off of its `call` only when the
    // tear-off's type is assignable (2026-10-13).
    (
        "for_in_call_implicito.dart",
        "class C {\n  void call(int a) {}\n}\nvoid foo(Iterable<C> iterable) {\n  void Function(String) f;\n  for (f in iterable) {\n    f;\n  }\n  void Function(int) g;\n  for (g in iterable) {\n    g;\n  }\n  for (void Function(String) h in iterable) {\n    h;\n  }\n}\nclass D {}\nclass G { T call<T>(T x) => x; }\nvoid bar(Iterable<D> ds, Iterable<G> gs, Iterable<C?> cs) {\n  for (void Function(int) f in ds) { f; }\n  for (int Function(int) f in gs) { f; }\n  for (void Function(int) f in cs) { f; }\n}\n",
        &[
            ("for_in_of_invalid_element_type", 6, 13, 8),
            ("for_in_of_invalid_element_type", 13, 35, 8),
            ("for_in_of_invalid_element_type", 20, 32, 2),
            ("for_in_of_invalid_element_type", 22, 32, 2),
        ],
    ),
    // `"$"`: the scanner's synthetic identifier is interpolated, and in a
    // constant it is not a constant (2026-10-13).
    (
        "cifrao_sozinho.dart",
        "class A {\n  final String str;\n  const A(this.str);\n}\nconst d = const A(\"$\");\nvoid f() {\n  var x = \"a$\";\n  var y = 'b$ c';\n  print([x, y, \"$\"]);\n  const z = \"q$\";\n  print(z);\n}\n",
        &[
            ("invalid_constant", 5, 21, 0),
            ("missing_identifier", 5, 21, 1),
            ("missing_identifier", 7, 14, 1),
            ("missing_identifier", 8, 14, 1),
            ("missing_identifier", 9, 18, 1),
            ("const_initialized_with_non_constant_value", 10, 16, 0),
            ("missing_identifier", 10, 16, 1),
        ],
    ),
    // A reserved word as a local variable's name (2026-10-13).
    (
        "palavra_reservada_local.dart",
        "main() {\n  var enum;\n  var super;\n}\n",
        &[
            ("expected_identifier_but_got_keyword", 2, 7, 4),
            ("unused_local_variable", 2, 7, 4),
            ("expected_identifier_but_got_keyword", 3, 7, 5),
            ("unused_local_variable", 3, 7, 5),
        ],
    ),
    // The analyzer round of 2026-10-13 (afternoon).
    (
        "clause_void.dart",
        "mixin M on void {}\nclass C extends void {}\nclass D implements void {}\nclass E with void {}\nmixin M2 implements void {}\n",
        &[
            ("expected_type_name", 1, 12, 4),
            ("mixin_super_class_constraint_non_interface", 1, 12, 4),
            ("expected_type_name", 2, 17, 4),
            ("extends_non_class", 2, 17, 4),
            ("expected_type_name", 3, 20, 4),
            ("implements_non_class", 3, 20, 4),
            ("mixin_of_non_class", 4, 14, 4),
            ("expected_type_name", 5, 21, 4),
            ("implements_non_class", 5, 21, 4),
        ],
    ),
    (
        "clause_void2.dart",
        "mixin M0 {}\nclass X = void with M0;\nextension type ET(int i) implements void {}\nenum En with void { a }\nclass F extends void Function() {}\nclass G implements int, void {}\ntypedef V = void;\nclass H extends V {}\n",
        &[
            ("expected_type_name", 2, 11, 4),
            ("mixin_with_non_class_superclass", 2, 11, 4),
            ("expected_type_name", 3, 37, 4),
            ("extension_type_implements_disallowed_type", 3, 37, 4),
            ("mixin_of_non_class", 4, 14, 4),
            ("expected_named_type", 5, 17, 15),
            ("subtype_of_disallowed_type", 6, 20, 3),
            ("expected_type_name", 6, 25, 4),
            ("implements_non_class", 6, 25, 4),
            ("extends_non_class", 8, 17, 1),
        ],
    ),
    (
        "clause_named_type.dart",
        "mixin M1 {}\nclass A {}\nclass X1 = void Function() with M1;\nclass X2 = A with M1, (int, int);\nclass X3 extends (int, String) {}\nclass X4 implements A, int Function(), (int,) {}\nmixin X5 on A, void Function() {}\nenum X6 with M1, void Function() { a }\nextension type X7(int i) implements int, (int, int) {}\nclass X8 with M1, Function() {}\n",
        &[
            ("mixin_with_non_class_superclass", 3, 12, 0),
            ("expected_named_type", 3, 12, 15),
            ("expected_named_type", 4, 23, 10),
            ("expected_named_type", 5, 18, 13),
            ("expected_named_type", 6, 24, 14),
            ("expected_named_type", 6, 40, 6),
            ("expected_named_type", 7, 16, 15),
            ("expected_named_type", 8, 18, 15),
            ("expected_named_type", 9, 42, 10),
            ("expected_named_type", 10, 19, 10),
        ],
    ),
    (
        "member_annotation_scope.dart",
        "class Annotation {\n  const Annotation(Object obj);\n}\nclass Bar {}\nint baz = 0;\nclass Foo {\n  @Annotation(Bar)\n  set Bar(int value) {}\n  @Annotation(baz)\n  void m() { print(Bar); print(baz); }\n  set baz(int v) {}\n}\n",
        &[
            ("const_with_non_constant_argument", 7, 15, 3),
            ("undefined_identifier", 7, 15, 3),
            ("const_with_non_constant_argument", 9, 15, 3),
            ("undefined_identifier", 9, 15, 3),
            ("undefined_identifier", 10, 20, 3),
            ("undefined_identifier", 10, 32, 3),
        ],
    ),
    (
        "member_annotation_access.dart",
        "class A { const A(Object o); }\nclass C {\n  final int f = 3;\n  void meth() {}\n  @A(f)\n  static void s() {}\n  @A(f)\n  factory C.x() => C.y();\n  @A(f)\n  C.y();\n  @A(f)\n  static int sv = 1;\n  @A(f)\n  late int lf = 1;\n  @A(meth)\n  int g2 = 1;\n  @A(f)\n  abstract int ab;\n  @A(f)\n  external int ex;\n  @A(f)\n  static void s2() {}\n}\n",
        &[
            ("const_with_non_constant_argument", 5, 6, 1),
            ("instance_member_access_from_static", 5, 6, 1),
            ("const_with_non_constant_argument", 7, 6, 1),
            ("instance_member_access_from_factory", 7, 6, 1),
            ("const_with_non_constant_argument", 9, 6, 1),
            ("const_with_non_constant_argument", 11, 6, 1),
            ("implicit_this_reference_in_initializer", 11, 6, 1),
            ("const_with_non_constant_argument", 13, 6, 1),
            ("const_with_non_constant_argument", 15, 6, 4),
            ("implicit_this_reference_in_initializer", 15, 6, 4),
            ("concrete_class_with_abstract_member", 17, 3, 24),
            ("const_with_non_constant_argument", 17, 6, 1),
            ("implicit_this_reference_in_initializer", 17, 6, 1),
            ("const_with_non_constant_argument", 19, 6, 1),
            ("implicit_this_reference_in_initializer", 19, 6, 1),
            ("const_with_non_constant_argument", 21, 6, 1),
            ("instance_member_access_from_static", 21, 6, 1),
        ],
    ),
    (
        "member_annotation_names.dart",
        "const Bar = 1;\nconst top = 2;\nclass P { int get inh => 1; static const ps = 1; }\nclass C extends P {\n  @Bar\n  set Bar(int value) {}\n  @top\n  int top2 = 1;\n  @inh\n  void a() {}\n  @ps\n  void b() {}\n  @m\n  void m() {}\n  @g\n  int get g => 1;\n  @C.s\n  void c() {}\n  static const s = 1;\n}\nextension E on int {\n  @isEven\n  void x() {}\n  @y\n  void y() {}\n}\n",
        &[
            ("undefined_annotation", 5, 3, 4),
            ("undefined_annotation", 9, 3, 4),
            ("undefined_annotation", 11, 3, 3),
            ("invalid_annotation", 13, 3, 2),
            ("invalid_annotation", 15, 3, 2),
            ("undefined_annotation", 22, 3, 7),
            ("invalid_annotation", 24, 3, 2),
        ],
    ),
    (
        "const_tearoff_type_parameter.dart",
        "void f<T>(T a) {}\nclass A<U> {\n  const A();\n  final x = f<U>;\n}\nclass B<U> {\n  const B();\n  final x = f<List<U>>;\n}\nclass C<U> {\n  final Object x;\n  const C() : x = f<U>;\n}\nconst c = C<int>();\nclass D<U> {\n  const D();\n  final x = f<U?>;\n}\n",
        &[
            (
                "const_constructor_with_field_initialized_by_non_const",
                3,
                3,
                5,
            ),
            ("const_with_type_parameters", 4, 15, 1),
            ("const_with_type_parameters", 8, 20, 1),
            (
                "const_constructor_with_field_initialized_by_non_const",
                16,
                3,
                5,
            ),
            ("const_with_type_parameters", 17, 15, 2),
        ],
    ),
    (
        "const_context_tearoff.dart",
        "T id<T>(T x) => x;\nint len<T>(List<T> x) => x.length;\nclass C<T> {\n  final T Function(T) g;\n  const C({this.g = id});\n  static void s<U>({int Function(List<U>) h = len, List<U> l = const []}) {}\n  void m([List<T> l = const <Never>[], C<T>? c = const C(g: id)]) {}\n}\nvoid f<T>() {\n  const int Function(List<T>) k = len;\n  const List<T> x = [];\n  print([x, k]);\n}\n",
        &[
            ("const_with_type_parameters", 5, 21, 2),
            ("const_with_type_parameters", 6, 47, 3),
            ("const_with_type_parameters", 10, 35, 3),
        ],
    ),
    (
        "typed_data_supertypes_2_19.dart",
        "// @dart = 2.19\nimport 'dart:typed_data' as td;\ntypedef Alias = td.ByteBuffer;\ntypedef B1 = Alias;\ntypedef B2 = B1;\ntypedef B3 = B2;\ntypedef B4 = B3;\ntypedef B5 = B4;\ntypedef B6 = B5;\ntypedef B7 = B6;\ntypedef B8 = B7;\ntypedef B9 = B8;\ntypedef L<T> = td.Uint8List;\nabstract class A implements B9 {}\nabstract class B extends td.ByteBuffer {}\nmixin C on td.Endian {}\nabstract class D with td.ByteData {}\nabstract class E implements L<int> {}\nabstract class F = Object with td.TypedData;\nmixin G implements td.Float32x4List {}\nabstract class H implements td.TypedDataList<int> {}\nabstract class I implements td.BytesBuilder {}\nabstract class J implements List<int> {}\nextension K on td.ByteBuffer {}\nclass ByteBuffer {}\nclass M implements ByteBuffer {}\nvoid main() {}\n",
        &[
            ("subtype_of_disallowed_type", 14, 29, 2),
            ("subtype_of_disallowed_type", 15, 26, 13),
            ("subtype_of_disallowed_type", 16, 12, 9),
            ("subtype_of_disallowed_type", 17, 23, 11),
            ("subtype_of_disallowed_type", 18, 29, 6),
            ("subtype_of_disallowed_type", 19, 32, 12),
            ("subtype_of_disallowed_type", 20, 20, 16),
        ],
    ),
    (
        "typed_data_supertypes.dart",
        "// @dart = 3.6\nimport 'dart:typed_data' as td;\ntypedef Alias = td.ByteBuffer;\ntypedef B1 = Alias;\ntypedef B2 = B1;\ntypedef B3 = B2;\ntypedef B4 = B3;\ntypedef B5 = B4;\ntypedef B6 = B5;\ntypedef B7 = B6;\ntypedef B8 = B7;\ntypedef B9 = B8;\ntypedef L<T> = td.Uint8List;\nabstract class A implements B9 {}\nabstract class B extends td.ByteBuffer {}\nmixin C on td.Endian {}\nabstract class D with td.ByteData {}\nabstract class E implements L<int> {}\nabstract class F = Object with td.TypedData;\nmixin G implements td.Float32x4List {}\nabstract class H implements td.TypedDataList<int> {}\nabstract class I implements td.BytesBuilder {}\nextension type J(td.ByteData b) implements td.ByteData {}\nextension K on td.ByteBuffer {}\nclass ByteBuffer {}\nclass M implements ByteBuffer {}\nvoid main() {}\n",
        &[
            ("subtype_of_disallowed_type", 14, 29, 2),
            ("subtype_of_disallowed_type", 15, 26, 13),
            ("subtype_of_disallowed_type", 16, 12, 9),
            ("subtype_of_disallowed_type", 17, 23, 11),
            ("subtype_of_disallowed_type", 18, 29, 6),
            ("subtype_of_disallowed_type", 19, 32, 12),
            ("subtype_of_disallowed_type", 20, 20, 16),
            ("invalid_use_of_type_outside_library", 21, 29, 21),
        ],
    ),
    (
        "private_constructor_tearoff.dart",
        "void main() {\n  print(Duration._microseconds);\n}\n",
        &[("class_instantiation_access_to_member", 2, 9, 22)],
    ),
    (
        "private_constructor_forwarded.dart",
        "mixin M {}\nclass D = Duration with M;\nclass E extends D {\n  E() : super._microseconds(1);\n}\nvoid main() => print(E());\n",
        &[("undefined_constructor_in_initializer", 4, 9, 22)],
    ),
    (
        "this_without_name.dart",
        "class A { A({int? x}); A.p(int y); }\nclass B extends A { B({super.}); }\nclass C extends A { C.p(super.) : super.p(); }\nclass D { int? f; D(this., [this.]); D.n(this.=3); }\n",
        &[
            ("super_formal_parameter_without_associated_named", 2, 30, 0),
            ("missing_identifier", 2, 30, 1),
            ("missing_identifier", 3, 31, 1),
            ("initializing_formal_for_non_existent_field", 4, 21, 5),
            ("missing_identifier", 4, 26, 1),
            ("initializing_formal_for_non_existent_field", 4, 29, 5),
            ("missing_identifier", 4, 34, 1),
            ("initializing_formal_for_non_existent_field", 4, 42, 5),
            ("missing_identifier", 4, 47, 1),
            ("named_parameter_outside_group", 4, 47, 1),
        ],
    ),
    (
        "required_recovery.dart",
        "void f1({required required int i}) {}\nvoid f2({required final covariant int i}) {}\nvoid f3({required covariant int i}) {}\nclass C {\n  void m1({required covariant required int i}) {}\n  void m2({required covariant final int i}) {}\n  void m3({required final late int i}) {}\n  void m4({required var int i}) {}\n  void m5({covariant required int i}) {}\n}\nvoid f4(int Function({required required int i}) g) {}\nvoid f5([required required int i]) {}\nclass D { void m4({var int i}) {} void m6({final int i = 1}) {} void m7({required int i}) {} }\nvoid f6({covariant required int? i}) {}\n",
        &[
            ("extraneous_modifier", 1, 10, 8),
            ("duplicated_modifier", 1, 19, 8),
            ("extraneous_modifier", 2, 10, 8),
            ("extraneous_modifier", 2, 25, 9),
            ("modifier_out_of_order", 2, 25, 9),
            ("extraneous_modifier", 3, 10, 8),
            ("extraneous_modifier", 3, 19, 9),
            ("extraneous_modifier", 5, 12, 8),
            ("duplicated_modifier", 5, 31, 8),
            ("extraneous_modifier", 7, 12, 8),
            ("extraneous_modifier", 7, 27, 4),
            ("modifier_out_of_order", 7, 27, 4),
            ("var_and_type", 8, 21, 3),
            ("modifier_out_of_order", 9, 22, 8),
            ("missing_default_value_for_parameter", 9, 35, 1),
            ("extraneous_modifier", 11, 23, 8),
            ("duplicated_modifier", 11, 32, 8),
            ("extraneous_modifier", 12, 10, 8),
            ("duplicated_modifier", 12, 19, 8),
            ("missing_default_value_for_parameter", 12, 32, 1),
            ("var_and_type", 13, 20, 3),
            ("missing_default_value_for_parameter", 13, 28, 1),
            ("extraneous_modifier", 14, 10, 9),
            ("modifier_out_of_order", 14, 20, 8),
        ],
    ),
    (
        "var_and_type_parameter.dart",
        "void f1(var int i) {}\nvoid f2(var i()) {}\nvoid f3(final i()) {}\nvoid f4(var int i()) {}\nvoid f5(void Function(var int i) g) {}\nvoid f6(void Function(var i) g) {}\nclass C { int? x; C(var int this.x); C.a(var this.x); }\nvoid f7([var int i = 1]) {}\ntypedef void T1(var int i);\nvoid f8(var void Function() g) {}\n",
        &[
            ("var_and_type", 1, 9, 3),
            ("function_typed_parameter_var", 2, 9, 3),
            ("function_typed_parameter_var", 3, 9, 5),
            ("function_typed_parameter_var", 4, 9, 3),
            ("var_and_type", 4, 9, 3),
            ("function_typed_parameter_var", 5, 23, 3),
            ("var_and_type", 5, 23, 3),
            ("function_typed_parameter_var", 6, 23, 3),
            ("var_and_type", 6, 23, 3),
            ("undefined_class", 6, 27, 1),
            ("var_and_type", 7, 21, 3),
            ("var_and_type", 8, 10, 3),
            ("var_and_type", 9, 17, 3),
            ("var_and_type", 10, 9, 3),
        ],
    ),
    (
        "unused_super_parameter.dart",
        "class _A {\n  final int? e;\n  final int? f;\n  final int? g;\n  _A([this.e, this.f, this.g]);\n}\nclass _B extends _A {\n  _B(super.e, [super.f]);\n}\nclass _C extends _A {\n  _C(int x) : super(x);\n}\nvar b = _B(2);\nvar c = _C(1);\nclass _D { final int? n; final int? m; _D({this.n, this.m}); }\nclass _E extends _D { _E({required super.n}); }\nvar e = _E(n: 1);\n",
        &[
            ("unused_element", 5, 28, 1),
            ("unused_element", 8, 22, 1),
            ("unused_element", 15, 57, 1),
        ],
    ),
    (
        "dead_interpolation_assert.dart",
        "class A {\n  const A(int x): assert(x > 0, '${throw ''}');\n}\nclass B {\n  B(int x): assert(x > 0, '${throw ''}');\n}\nvoid f(int x) {\n  assert(x > 0, '${throw ''}');\n  print('a ${throw ''} b');\n}\nclass C {\n  int y;\n  C(int x): y = x, assert(x > 0, '${throw ''}x');\n}\n",
        &[
            ("const_constructor_throws_exception", 2, 36, 8),
            ("invalid_constant", 2, 36, 8),
            ("dead_code", 2, 45, 3),
            ("dead_code", 5, 39, 3),
            ("dead_code", 8, 29, 31),
            ("dead_code", 13, 46, 4),
        ],
    ),
    (
        "dead_interpolation.dart",
        "void f(int x) {\n  print('a ${throw ''} b');\n  print(1);\n}\nvoid g(int x) {\n  assert(x > 0, throw '');\n  print(2);\n}\nvoid h(int x) {\n  assert(x > 0, 'a' + (throw ''));\n  print(2);\n}\n",
        &[("dead_code", 2, 23, 17)],
    ),
    (
        "dead_for_element.dart",
        "void use(Object? o) {}\nvoid f(bool b) {\n  if (b) {\n    late int y;\n    [for (; ; y) 0];\n    print(1);\n  }\n  var l = [for (;;) 1, 2];\n  print(l);\n}\nvoid g() {\n  var m = {for (;;) 1: 2};\n  print(m);\n}\nvoid h(bool b) {\n  if (b) {\n    int x;\n    late int y;\n    var f = () {\n      use(x);\n      use(y);\n    };\n  }\n}\n",
        &[
            ("definitely_unassigned_late_local_variable", 5, 15, 1),
            ("dead_code", 6, 5, 9),
            ("dead_code", 8, 24, 15),
            ("dead_code", 13, 3, 9),
            ("unused_local_variable", 19, 9, 1),
            (
                "not_assigned_potentially_non_nullable_local_variable",
                20,
                11,
                1,
            ),
            ("definitely_unassigned_late_local_variable", 21, 11, 1),
        ],
    ),
    (
        "closure_write_by_declaration.dart",
        "void use(Object? o) {}\nvoid h(bool b) {\n  if (b) {\n    late int y;\n    var f = () {\n      y = 3;\n    };\n  }\n  if (b) {\n    late int y;\n    var f = () {\n      use(y);\n    };\n  }\n}\n",
        &[
            ("unused_local_variable", 4, 14, 1),
            ("unused_local_variable", 5, 9, 1),
            ("unused_local_variable", 11, 9, 1),
            ("definitely_unassigned_late_local_variable", 12, 11, 1),
        ],
    ),
    (
        "index_set_ambiguity.dart",
        "class C1<T> {}\nextension E1A<T> on C1<T> {\n  int operator [](int index) => 0;\n}\nextension E1B on C1<Object?> {\n  void operator []=(int index, int value) {}\n}\nvoid f(C1<Object?> c) {\n  c[0] = 0;\n}\n",
        &[("ambiguous_extension_member_access", 9, 3, 1)],
    ),
    (
        "null_check_pattern_join.dart",
        "void f(Object x) {\n  bool? y;\n  switch (x) {\n    case _?:\n      y = true;\n  }\n  y.toString();\n  bool z;\n  switch (x) {\n    case _?:\n      z = true;\n  }\n  print(z);\n}\n",
        &[
            ("unnecessary_null_check_pattern", 4, 11, 1),
            ("unnecessary_null_check_pattern", 10, 11, 1),
            (
                "not_assigned_potentially_non_nullable_local_variable",
                13,
                9,
                1,
            ),
        ],
    ),
    (
        "empty_representation.dart",
        "extension type E { E(); }\nextension type F() { F.n(); }\nextension type G([int x]) { G.n(); }\nextension type H { H.r() : this.s(); H.s(); factory H.f() => H.s(); }\n",
        &[
            ("missing_primary_constructor", 1, 16, 1),
            ("duplicate_constructor", 1, 20, 1),
            ("final_not_initialized_constructor", 1, 20, 1),
            ("expected_representation_field", 2, 18, 1),
            ("final_not_initialized_constructor", 2, 22, 1),
            ("expected_representation_field", 3, 18, 1),
            ("final_not_initialized_constructor", 3, 29, 1),
            ("missing_primary_constructor", 4, 16, 1),
            ("final_not_initialized_constructor", 4, 38, 1),
        ],
    ),
    (
        "undefined_constructor_type.dart",
        "import 'dart:async';\ntypedef T<X> = FutureOr<X>;\nclass C { C.a(); }\nint x1 = C.nope();\nint x2 = C();\nFutureOr<Null> x3 = T();\nT<Null> x4 = T<int>();\nabstract class D {\n  final T<Null> v7;\n  D() : v7 = T();\n}\nclass G<X extends num> {}\nG<int> g1 = G();\nList<int> g2 = G<int>();\nvar g3 = G();\nvoid main() { g3.foo; }\n",
        &[
            ("undefined_method", 4, 12, 4),
            ("new_with_undefined_constructor_default", 5, 10, 1),
            ("invalid_assignment", 5, 10, 3),
            ("new_with_undefined_constructor_default", 6, 21, 1),
            ("invalid_assignment", 6, 21, 3),
            ("new_with_undefined_constructor_default", 7, 14, 6),
            ("invalid_assignment", 7, 14, 8),
            ("new_with_undefined_constructor_default", 10, 14, 1),
            ("field_initializer_not_assignable", 10, 14, 3),
            ("invalid_assignment", 14, 16, 8),
            ("undefined_getter", 16, 18, 3),
        ],
    ),
    (
        "undefined_constructor_type2.dart",
        "class C { C.a(); }\nclass P<X> { P.a(); }\nint y1 = new C();\nint y2 = P<String>();\nint y3 = P();\nvoid f(int i) {}\nvoid main() { f(C()); f(new P<int>()); }\n",
        &[
            ("invalid_assignment", 3, 10, 7),
            ("new_with_undefined_constructor_default", 3, 14, 1),
            ("new_with_undefined_constructor_default", 4, 10, 9),
            ("invalid_assignment", 4, 10, 11),
            ("new_with_undefined_constructor_default", 5, 10, 1),
            ("invalid_assignment", 5, 10, 3),
            ("new_with_undefined_constructor_default", 7, 17, 1),
            ("argument_type_not_assignable", 7, 17, 3),
            ("argument_type_not_assignable", 7, 25, 12),
            ("new_with_undefined_constructor_default", 7, 29, 6),
        ],
    ),
    (
        "deprecated_annotations_and_docs.dart",
        "@Deprecated('old')\nclass Old {\n  @Deprecated('m')\n  void m() {}\n}\n@Deprecated('x')\nconst dep = 1;\n/// See [Old], [Old.m], [dep].\n@dep\nvoid a(@dep int p) {}\n/// [dep] is a parameter here.\nvoid b(int dep) {}\nabstract class Ref {\n  @Deprecated('no')\n  void detect() {}\n}\nabstract class View implements Ref {\n  /// Uses [detect] and [Ref.detect].\n  void build();\n}\nclass F {\n  @Deprecated('t')\n  final String? target;\n  F({String? target}) : target = target;\n}\n",
        &[
            ("deprecated_member_use_from_same_package", 8, 10, 3),
            ("deprecated_member_use_from_same_package", 8, 17, 3),
            ("deprecated_member_use_from_same_package", 8, 21, 1),
            ("deprecated_member_use_from_same_package", 8, 26, 3),
            ("deprecated_member_use_from_same_package", 9, 2, 3),
            ("deprecated_member_use_from_same_package", 10, 9, 3),
            ("deprecated_member_use_from_same_package", 18, 13, 6),
            ("deprecated_member_use_from_same_package", 18, 30, 6),
            ("deprecated_member_use_from_same_package", 24, 25, 6),
        ],
    ),
    (
        "implementation_conformance.dart",
        "class C { void m({int x = 0}) {} }\nabstract class I { void m({int x, int y}); }\nclass D extends C implements I {}\nclass G { foo(int x) => x; }\nclass H { foo(int x, {int? y}) => x; }\nclass K extends G implements H {\n  noSuchMethod(i) => 42;\n}\nabstract class P { var member; }\nabstract class Q { member() {} }\nabstract class B implements P, Q {}\nclass R extends B {}\n",
        &[
            ("invalid_implementation_override", 3, 7, 1),
            ("invalid_implementation_override", 6, 7, 1),
            ("inconsistent_inheritance_getter_and_method", 11, 16, 1),
            ("non_abstract_class_inherits_abstract_member", 12, 7, 1),
        ],
    ),
    (
        "wildcard_duplicates.dart",
        "void f(int _, int _) {}\nvoid g([int _ = 1, int _ = 2]) {}\nclass A<_, _> {\n  A(int _, int _);\n  void m(void _(), void _()) {}\n}\nvoid k(void cb(int _, int _)) {}\ntypedef T = void Function(int _, int _);\nvoid main() {\n  int _ = 1;\n  int _ = 2;\n  try {} catch (_, _) {}\n  var h = (int _, int _) {};\n  h(1, 2);\n}\n",
        &[
            ("duplicate_definition", 1, 19, 1),
            ("duplicate_definition", 2, 24, 1),
            ("duplicate_definition", 3, 12, 1),
            ("duplicate_definition", 4, 16, 1),
            ("duplicate_definition", 5, 25, 1),
            ("duplicate_definition", 7, 27, 1),
            ("duplicate_definition", 8, 38, 1),
            ("duplicate_definition", 11, 7, 1),
            ("duplicate_definition", 12, 20, 1),
            ("duplicate_definition", 13, 23, 1),
        ],
    ),
    (
        "call_through_bound.dart",
        "typedef F = T Function<T>(T);\nextension EB<T extends F> on T {\n  T get explicitCall => this.call;\n  T get implicitCall => call;\n}\nT viaBound<T extends void Function()>(T x) => x.call;\nT viaFunction<T extends Function>(T x) => x.call;\nS viaChain<T extends void Function(), S extends T>(S x) => x.call;\nT? nullAware<T extends void Function()>(T? x) => x?.call;\nvoid Function() direct(void Function() g) => g.call;\n",
        &[("return_of_invalid_type", 4, 25, 4)],
    ),
    (
        "function_type_bounds.dart",
        "typedef Exactly<T> = T Function(T);\nextension StaticType<T> on T {\n  T expectStaticType<R extends Exactly<T>>() => this;\n}\nclass C<T> {\n  C(T x);\n}\ntypedef Bounded<T extends num> = C<T>;\ntypedef Direct<T> = C<T>;\nT mn<T extends num>(T x, T y) => x;\nvoid tp(T minFn<T extends num>(T x, T y)) {}\nclass A<X> {}\ntypedef Fcon<X extends A<X>> = Function(X);\nclass E<T extends void Function(U), U> {}\nclass D<X extends Function(X)> {}\nvoid f(Fcon a, List<Fcon> b, E e, D d) {}\nvoid main() {\n  Bounded.new.expectStaticType<Exactly<C<T> Function<T extends num>(T)>>();\n  Direct.new.expectStaticType<Exactly<C<T> Function<T>(T)>>();\n  tp(mn);\n  String s = Bounded.new;\n  String fcon = (A<Never> x) {} as Fcon;\n  print([s, fcon]);\n}\n",
        &[
            ("invalid_assignment", 21, 14, 11),
            ("invalid_assignment", 22, 17, 23),
        ],
    ),
    (
        "default_types.dart",
        "typedef F<X> = void Function<Y extends X>();\nF<X> toF<X>(X x) => throw 0;\ntypedef Finv<X> = X Function(X);\ntypedef Fcon<X> = Function(X);\nclass Ainv<X extends Finv<Y>, Y> {}\nclass Acon<X extends Fcon<Y>, Y> {}\nclass Self<X extends Function(X)> {}\nvoid f(Ainv a, Acon b, Self c) {\n  F<Ainv<Finv<dynamic>, dynamic>> x = toF(a);\n  F<Acon<Fcon<Never>, dynamic>> y = toF(b);\n  F<Self<Function(Never)>> z = toF(c);\n  print([x, y, z]);\n}\nclass A<X> {}\nmixin B<X, Y extends Fcon<X>> on A<X> {}\nclass C<X> extends A<X> with B {}\n",
        &[("wrong_type_parameter_variance_in_superinterface", 16, 9, 1)],
    ),
    (
        "promoted_assignment_call.dart",
        "class B {\n  Object call() => 0;\n}\nvoid f() {\n  Object g() => 1;\n  Object x = g;\n  x as Object Function();\n  var y = x = B();\n  B b = y;\n  Object Function() h = x;\n  print([b, h]);\n}\n",
        &[("invalid_assignment", 10, 25, 1)],
    ),
    // The default constructor of a class that declares none, an abstract one
    // included (FE50): each use of it, and those of a missing constructor.
    (
        "construtor_padrao.dart",
        "abstract class A<T> { T? a; }\nsealed class S { int s = 1; }\nabstract class C1 { C1(); C1.n(this.v); int v = 0; }\nabstract class OnlyNamed { OnlyNamed.n(); }\nabstract class OnlyFactory { factory OnlyFactory() = Impl; factory OnlyFactory.f() = Impl; }\nclass Impl implements OnlyFactory {}\nabstract class PrivateOnly { PrivateOnly._(); }\nabstract class ConstOne { const ConstOne(); }\nmixin X { int? x; }\nmixin Y { int y = 2; }\nclass M<T> = A<T> with X;\nabstract class AM<T> = A<T> with X;\nclass N1 = M<int> with Y;\nclass MC = C1 with X;\nclass MP = PrivateOnly with X;\nclass K = ConstOne with Z;\nmixin Z {}\nclass Conc { int q = 3; }\ntypedef TA<T> = A<T>;\ntypedef TM<T> = M<T>;\nenum En { one }\nextension type E(int i) {}\nvoid f1() {\n  A<int>();\n}\nvoid f2() {\n  A();\n}\nvoid f3() {\n  new A<int>();\n}\nvoid f4() {\n  const A<int>();\n}\nvoid f5() {\n  A<int>.new;\n}\nvoid f6() {\n  A.new;\n}\nvoid f7() {\n  A<int>.new();\n}\nvoid f8() {\n  A<int>(1);\n}\nvoid f9() {\n  A<int>(z: 1);\n}\nvoid f10() {\n  new A<int>(1);\n}\nvoid f11() {\n  const A<int>(1);\n}\nvoid f12() {\n  A<int>.zz();\n}\nvoid f13() {\n  A.zz;\n}\nvoid f14() {\n  new A.zz();\n}\nvoid f15() {\n  const A.zz();\n}\nvoid f16() {\n  TA<int>();\n}\nvoid f17() {\n  TA<int>.new;\n}\nvoid f18() {\n  TA.new;\n}\nvoid f19() {\n  new TA<int>();\n}\nvoid f20() {\n  const TA<int>();\n}\nvoid f21() {\n  print([TM<int>()].runtimeType);\n}\nvoid f22() {\n  S();\n}\nvoid f23() {\n  new S();\n}\nvoid f24() {\n  const S();\n}\nvoid f25() {\n  S.new;\n}\nvoid f26() {\n  S(1);\n}\nvoid f27() {\n  AM<int>();\n}\nvoid f28() {\n  new AM<int>();\n}\nvoid f29() {\n  AM<int>.new;\n}\nvoid f30() {\n  const AM<int>();\n}\nvoid f31() {\n  AM<int>(1);\n}\nvoid f32() {\n  M<int> m = M<int>(); m.a = 1; m.x = 2;\n}\nvoid f33() {\n  var m = new M<int>(); m.zz;\n}\nvoid f34() {\n  M<int>().zz;\n}\nvoid f35() {\n  M<String> m = M<int>();\n}\nvoid f36() {\n  const M<int>();\n}\nvoid f37() {\n  M<int>(1);\n}\nvoid f38() {\n  M<int>.zz();\n}\nvoid f39() {\n  M<int> Function() f = M.new;\n}\nvoid f40() {\n  int f = M<int>.new;\n}\nvoid f41() {\n  M<int>().a = \"\";\n}\nvoid f42() {\n  N1 n = N1(); n.a = 2; n.y = 3;\n}\nvoid f43() {\n  N1().zz;\n}\nvoid f44() {\n  MC c = MC.n(1); c.zz;\n}\nvoid f45() {\n  MC().zz;\n}\nvoid f46() {\n  MP._().zz;\n}\nvoid f47() {\n  MP();\n}\nvoid f48() {\n  const K();\n}\nvoid f49() {\n  const Conc();\n}\nvoid f50() {\n  OnlyNamed();\n}\nvoid f51() {\n  OnlyNamed.n();\n}\nvoid f52() {\n  OnlyNamed.new;\n}\nvoid f53() {\n  new OnlyNamed();\n}\nvoid f54() {\n  OnlyFactory();\n}\nvoid f55() {\n  OnlyFactory.new;\n}\nvoid f56() {\n  C1();\n}\nvoid f57() {\n  C1.n(1);\n}\nvoid f58() {\n  C1.new;\n}\nvoid f59() {\n  C1(1);\n}\nvoid f60() {\n  X();\n}\nvoid f61() {\n  X.new;\n}\nvoid f62() {\n  new X();\n}\nvoid f63() {\n  En();\n}\nvoid f64() {\n  En.new;\n}\nvoid f65() {\n  new En();\n}\nvoid f66() {\n  const En();\n}\nvoid f67() {\n  E(1);\n}\nvoid f68() {\n  E.new;\n}\nvoid f69() {\n  Comparable<int>();\n}\nvoid f70() {\n  Comparable<int>.new;\n}\nvoid f71() {\n  new Comparable();\n}\nvoid f72() {\n  Pattern();\n}\nvoid f73() {\n  num();\n}\nvoid f74() {\n  num.new;\n}\nvoid f75() {\n  new Iterator<int>();\n}\nvoid f76() {\n  const Sink<int>();\n}\nvoid f77() {\n  Function();\n}\nvoid f78() {\n  Iterable<int>();\n}\nvoid f79() {\n  Enum();\n}\nvoid f80() {\n  Type();\n}\nvoid f81() {\n  StackTrace();\n}\nvoid f82() {\n  Match();\n}\nvoid f83() {\n  Record();\n}\nvoid f84() {\n  Null();\n}\nvoid f85() {\n  int();\n}\nvoid f86() {\n  bool();\n}\nvoid f87() {\n  String();\n}\nvoid f88() {\n  Invocation();\n}\n",
        &[
            ("instantiate_abstract_class", 24, 3, 6),
            ("instantiate_abstract_class", 27, 3, 1),
            ("instantiate_abstract_class", 30, 7, 6),
            ("const_with_non_const", 33, 3, 5),
            ("instantiate_abstract_class", 33, 9, 6),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                36,
                3,
                10,
            ),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                39,
                3,
                5,
            ),
            ("instantiate_abstract_class", 42, 3, 6),
            ("instantiate_abstract_class", 45, 3, 6),
            ("extra_positional_arguments", 45, 10, 1),
            ("instantiate_abstract_class", 48, 3, 6),
            ("undefined_named_parameter", 48, 10, 1),
            ("instantiate_abstract_class", 51, 7, 6),
            ("extra_positional_arguments", 51, 14, 1),
            ("const_with_non_const", 54, 3, 5),
            ("instantiate_abstract_class", 54, 9, 6),
            ("extra_positional_arguments", 54, 16, 1),
            ("new_with_undefined_constructor", 57, 10, 2),
            ("undefined_getter", 60, 5, 2),
            ("new_with_undefined_constructor", 63, 9, 2),
            ("const_with_undefined_constructor", 66, 11, 2),
            ("instantiate_abstract_class", 69, 3, 7),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                72,
                3,
                11,
            ),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                75,
                3,
                6,
            ),
            ("instantiate_abstract_class", 78, 7, 7),
            ("const_with_non_const", 81, 3, 5),
            ("instantiate_abstract_class", 81, 9, 7),
            ("instantiate_abstract_class", 87, 3, 1),
            ("instantiate_abstract_class", 90, 7, 1),
            ("const_with_non_const", 93, 3, 5),
            ("instantiate_abstract_class", 93, 9, 1),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                96,
                3,
                5,
            ),
            ("instantiate_abstract_class", 99, 3, 1),
            ("extra_positional_arguments", 99, 5, 1),
            ("instantiate_abstract_class", 102, 3, 7),
            ("instantiate_abstract_class", 105, 7, 7),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                108,
                3,
                11,
            ),
            ("const_with_non_const", 111, 3, 5),
            ("instantiate_abstract_class", 111, 9, 7),
            ("instantiate_abstract_class", 114, 3, 7),
            ("extra_positional_arguments", 114, 11, 1),
            ("undefined_getter", 120, 27, 2),
            ("undefined_getter", 123, 12, 2),
            ("unused_local_variable", 126, 13, 1),
            ("invalid_assignment", 126, 17, 8),
            ("const_with_non_const", 129, 3, 5),
            ("extra_positional_arguments", 132, 10, 1),
            ("new_with_undefined_constructor", 135, 10, 2),
            ("unused_local_variable", 138, 21, 1),
            ("unused_local_variable", 141, 7, 1),
            ("invalid_assignment", 141, 11, 10),
            ("invalid_assignment", 144, 16, 2),
            ("undefined_getter", 150, 8, 2),
            ("undefined_getter", 153, 21, 2),
            ("undefined_getter", 156, 8, 2),
            ("undefined_getter", 159, 10, 2),
            ("new_with_undefined_constructor_default", 162, 3, 2),
            ("const_with_non_const", 168, 3, 5),
            ("new_with_undefined_constructor_default", 171, 3, 9),
            ("instantiate_abstract_class", 174, 3, 9),
            ("undefined_getter", 177, 13, 3),
            ("new_with_undefined_constructor_default", 180, 7, 9),
            ("instantiate_abstract_class", 189, 3, 2),
            ("instantiate_abstract_class", 192, 3, 2),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                195,
                3,
                6,
            ),
            ("instantiate_abstract_class", 198, 3, 2),
            ("extra_positional_arguments", 198, 6, 1),
            ("mixin_instantiate", 201, 3, 1),
            ("undefined_getter", 204, 5, 3),
            ("mixin_instantiate", 207, 7, 1),
            (
                "invalid_reference_to_generative_enum_constructor",
                210,
                3,
                2,
            ),
            (
                "invalid_reference_to_generative_enum_constructor",
                213,
                3,
                6,
            ),
            (
                "invalid_reference_to_generative_enum_constructor",
                216,
                7,
                2,
            ),
            (
                "invalid_reference_to_generative_enum_constructor",
                219,
                9,
                2,
            ),
            ("instantiate_abstract_class", 228, 3, 15),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                231,
                3,
                19,
            ),
            ("instantiate_abstract_class", 234, 7, 10),
            ("instantiate_abstract_class", 237, 3, 7),
            ("instantiate_abstract_class", 240, 3, 3),
            (
                "tearoff_of_generative_constructor_of_abstract_class",
                243,
                3,
                7,
            ),
            ("instantiate_abstract_class", 246, 7, 13),
            ("const_with_non_const", 249, 3, 5),
            ("instantiate_abstract_class", 249, 9, 9),
            ("instantiate_abstract_class", 252, 3, 8),
            ("instantiate_abstract_class", 255, 3, 13),
            ("instantiate_abstract_class", 258, 3, 4),
            ("instantiate_abstract_class", 261, 3, 4),
            ("instantiate_abstract_class", 264, 3, 10),
            ("instantiate_abstract_class", 267, 3, 5),
            ("instantiate_abstract_class", 270, 3, 6),
            ("new_with_undefined_constructor_default", 273, 3, 4),
            ("new_with_undefined_constructor_default", 276, 3, 3),
            ("new_with_undefined_constructor_default", 279, 3, 4),
            ("new_with_undefined_constructor_default", 282, 3, 6),
            ("instantiate_abstract_class", 285, 3, 10),
        ],
    ),
    // A call and a tear-off of an unnamed constructor that is not there, of a
    // class, a mixin, an alias and an extension type (FE50).
    (
        "sem_construtor.dart",
        "class N { N.a(); static int s = 0; int i = 0; }\nclass G<T> { G.a(); }\nmixin X {}\nmixin Y<T> {}\nenum F { a; factory F.b() => a; }\ntypedef TN = N;\ntypedef TX = X;\ntypedef TG<T> = G<T>;\nextension type E.n(int i) {}\nvoid a() { N.new; }\nvoid b() { N.new(); }\nvoid c() { G<int>.new; }\nvoid d() { G<int>.new(); }\nvoid e() { G.new; }\nvoid f() { G.new(); }\nvoid g() { X.new; }\nvoid h() { X.new(); }\nvoid i() { X(); }\nvoid j() { Y<int>(); }\nvoid k() { Y<int>.new; }\nvoid l() { Y<int>.new(); }\nvoid m() { TN.new; }\nvoid n() { TN.new(); }\nvoid o() { TX(); }\nvoid p() { TX.new; }\nvoid q() { TG<int>.new; }\nvoid r() { TG<int>.new(); }\nvoid s() { var t = N.new; print(t); }\nvoid t() { E(1); }\nvoid u() { E.new; }\nvoid v() { E.new(1); }\nvoid w() { X.zz(); }\nvoid x() { X(1); }\nvoid y() { Y<int, int>(); }\nvoid z() { print(X()); }\nvoid a2() { X x = X(); print(x); }\nvoid b2() { N(); }\nvoid c2() { TN(); }\nvoid d2() { new X.zz(); const X(); }\nvoid e2() { N?.new; }\nvoid f2() { F.new(); }\nvoid g2() { F.new; }\nvoid h2() { N<int>(); }\nvoid i2() { G<int, int>(); }\nvoid j2() { G(); }\nvoid k2() { TG<int>(); }\nvoid l2() { TX.new(); }\nvoid m2() { X.new(1, a: 2); }\nvoid n2() { int i = N.new(); }\nvoid o2() { int i = X(); }\nvoid p2() { int i = E(1); }\nvoid q2() { TX.zz; }\nvoid r2() { E<int>(1); }\nvoid s2() { F(); }\nvoid t2() { const E(1); }\nvoid u2() { new E(1); }\nvoid v2() { new Y<int>.new(); }\nvoid w2() { X()..zz; }\nvoid x2() { X().zz; }\n",
        &[
            ("undefined_getter", 10, 14, 3),
            ("new_with_undefined_constructor_default", 11, 14, 3),
            ("class_instantiation_access_to_member", 12, 12, 10),
            ("new_with_undefined_constructor", 13, 19, 3),
            ("undefined_getter", 14, 14, 3),
            ("new_with_undefined_constructor_default", 15, 14, 3),
            ("undefined_getter", 16, 14, 3),
            ("new_with_undefined_constructor_default", 17, 14, 3),
            ("mixin_instantiate", 18, 12, 1),
            ("mixin_instantiate", 19, 12, 6),
            ("class_instantiation_access_to_member", 20, 12, 10),
            ("mixin_instantiate", 21, 12, 6),
            ("undefined_getter", 22, 15, 3),
            ("new_with_undefined_constructor_default", 23, 15, 3),
            ("mixin_instantiate", 24, 12, 2),
            ("undefined_getter", 25, 15, 3),
            ("class_instantiation_access_to_member", 26, 12, 11),
            ("new_with_undefined_constructor", 27, 20, 3),
            ("undefined_getter", 28, 22, 3),
            ("new_with_undefined_constructor_default", 29, 12, 1),
            ("undefined_getter", 30, 14, 3),
            ("new_with_undefined_constructor_default", 31, 14, 3),
            ("undefined_method", 32, 14, 2),
            ("mixin_instantiate", 33, 12, 1),
            ("mixin_instantiate", 34, 12, 11),
            ("wrong_number_of_type_arguments", 34, 12, 11),
            ("mixin_instantiate", 35, 18, 1),
            ("mixin_instantiate", 36, 19, 1),
            ("new_with_undefined_constructor_default", 37, 13, 1),
            ("new_with_undefined_constructor_default", 38, 13, 2),
            ("mixin_instantiate", 39, 17, 1),
            ("const_with_undefined_constructor_default", 39, 31, 1),
            ("mixin_instantiate", 39, 31, 1),
            ("invalid_null_aware_operator", 40, 14, 2),
            ("undefined_getter", 40, 16, 3),
            (
                "invalid_reference_to_generative_enum_constructor",
                41,
                13,
                5,
            ),
            (
                "invalid_reference_to_generative_enum_constructor",
                42,
                13,
                5,
            ),
            ("new_with_undefined_constructor_default", 43, 13, 6),
            ("wrong_number_of_type_arguments", 43, 13, 6),
            ("new_with_undefined_constructor_default", 44, 13, 11),
            ("wrong_number_of_type_arguments", 44, 13, 11),
            ("new_with_undefined_constructor_default", 45, 13, 1),
            ("new_with_undefined_constructor_default", 46, 13, 7),
            ("new_with_undefined_constructor_default", 47, 16, 3),
            ("new_with_undefined_constructor_default", 48, 15, 3),
            ("unused_local_variable", 49, 17, 1),
            ("new_with_undefined_constructor_default", 49, 23, 3),
            ("unused_local_variable", 50, 17, 1),
            ("invalid_assignment", 50, 21, 3),
            ("mixin_instantiate", 50, 21, 1),
            ("unused_local_variable", 51, 17, 1),
            ("invalid_assignment", 51, 21, 4),
            ("new_with_undefined_constructor_default", 51, 21, 1),
            ("undefined_getter", 52, 16, 2),
            ("new_with_undefined_constructor_default", 53, 13, 6),
            ("wrong_number_of_type_arguments", 53, 13, 6),
            (
                "invalid_reference_to_generative_enum_constructor",
                54,
                13,
                1,
            ),
            ("const_with_undefined_constructor_default", 55, 19, 1),
            ("new_with_undefined_constructor_default", 56, 17, 1),
            ("mixin_instantiate", 57, 17, 6),
            ("mixin_instantiate", 58, 13, 1),
            ("undefined_getter", 58, 18, 2),
            ("mixin_instantiate", 59, 13, 1),
            ("undefined_getter", 59, 17, 2),
        ],
    ),
    // Annotations that create with every kind of constructor: one that a mixin
    // application forwards, of an enum, of an extension type, of an abstract
    // class and through an alias (FE52).
    (
        "anotacoes_que_criam.dart",
        "abstract class C1 { const C1(); const C1.n(int a); static const v = 1; factory C1.f() = Impl; const factory C1.cf() = Impl; }\nclass Impl implements C1 { const Impl(); }\nmixin X { int? x; }\nmixin Z {}\nmixin ZS { static int s = 1; }\nclass K = C1 with Z;\nclass K2 = K with Z;\nclass KS = C1 with ZS;\nclass KF = C1 with X;\nclass KG<T> = C1 with Z;\nenum En { one; const En(); const En.n(int i); static const v = 1; }\nextension type E(int i) {}\nextension type const EC(int i) {}\nextension type const EN.n(int i) { static const v = 1; }\nextension type EF._(int i) { const factory EF.f(int i) = EF.g; const EF.g(this.i); }\ntypedef TX = X;\ntypedef TK = K;\ntypedef TC = C1;\ntypedef TI = Impl;\ntypedef TE = E;\ntypedef TEn = En;\ntypedef TKG = KG<int>;\ntypedef TG<T> = KG<T>;\ntypedef TF = void Function();\nint run = 1;\nenum E0 { one }\nenum EM { one(), two.n(2); const EM(); const EM.n(int i); }\nclass Box<T> { final T v; const Box(this.v); }\ntypedef TB<T> = Box<T>;\ntypedef TEC = EC;\nextension type const EG<T>(T v) {}\ntypedef TEG = EG<int>;\ntypedef TEGG<T> = EG<T>;\nsealed class S { const S(); factory S.n() = Sub; }\nclass Sub extends S {}\n@K void g1() {}\n@K() void g2() {}\n@K.n(1) void g3() {}\n@K.n void g4() {}\n@K.f() void g5() {}\n@K.cf() void g6() {}\n@K.zz() void g7() {}\n@K.new() void g8() {}\n@K(1) void g9() {}\n@K.n() void g10() {}\n@K.n(run) void g11() {}\n@K.n('a') void g12() {}\n@K2() void g13() {}\n@K2.n(1) void g14() {}\n@K2.n(run) void g15() {}\n@KS() void g16() {}\n@KF() void g17() {}\n@KF.n(1) void g18() {}\n@KG<int>() void g19() {}\n@KG() void g20() {}\n@KG<int>.n(2) void g21() {}\n@En void g22() {}\n@En() void g23() {}\n@En.n(1) void g24() {}\n@En.zz() void g25() {}\n@En.one void g26() {}\n@En.v void g27() {}\n@En.new() void g28() {}\n@E void g29() {}\n@E(1) void g30() {}\n@EC void g31() {}\n@EC(1) void g32() {}\n@EC.new(1) void g33() {}\n@EC.zz(1) void g34() {}\n@EC(run) void g35() {}\n@EN(1) void g36() {}\n@EN.n(1) void g37() {}\n@EN.v void g38() {}\n@EF(1) void g39() {}\n@EF.f(1) void g40() {}\n@EF.g(1) void g41() {}\n@X void g42() {}\n@X() void g43() {}\n@X.n() void g44() {}\n@Z() void g45() {}\n@ZS.s void g46() {}\n@TX() void g47() {}\n@TX void g48() {}\n@TK() void g49() {}\n@TK.n(1) void g50() {}\n@TK.n(run) void g51() {}\n@TK.zz() void g52() {}\n@TK void g53() {}\n@TC() void g54() {}\n@TC.cf() void g55() {}\n@TC.f() void g56() {}\n@TC.v void g57() {}\n@TC.n void g58() {}\n@TI() void g59() {}\n@TI void g60() {}\n@TI(1) void g61() {}\n@TE(1) void g62() {}\n@TEn() void g63() {}\n@TEn.one void g64() {}\n@TKG() void g65() {}\n@TG<int>() void g66() {}\n@TF() void g67() {}\n@TF void g68() {}\n@C1 void g69() {}\n@C1.n void g70() {}\n@C1.zz() void g71() {}\n@C1.zz void g72() {}\n@C1.f void g73() {}\n@C1(1) void g74() {}\n@C1() void g75() {}\n@Impl(1) void g76() {}\n@Impl.zz() void g77() {}\n@List() void g78() {}\n@int() void g79() {}\n@Deprecated('a') void g80() {}\n@E0() void g81() {}\n@E0 void g82() {}\n@E0.n() void g83() {}\n@EM() void g84() {}\n@EM.n(1) void g85() {}\n@C1.zz(run) void g96() {}\n@TKG(1) void g97() {}\n@TG<int>.n(1) void g98() {}\n@TG<int>.n('a') void g99() {}\n@TG<int, int>() void g100() {}\n@TKG<int>() void g101() {}\n@TB<int>(1) void g102() {}\n@TB(1) void g103() {}\n@TB<String>(1) void g104() {}\n@TB.new(1) void g105() {}\n@TB<int>(run) void g106() {}\n@TEC(1) void g107() {}\n@TEC(run) void g108() {}\n@TEC('a') void g109() {}\n@TEC void g110() {}\n@EG<int>(1) void g111() {}\n@EG(1) void g112() {}\n@EG<String>(1) void g113() {}\n@TEG(1) void g114() {}\n@EG<int, int>(1) void g115() {}\n@C1.new() void g116() {}\n@Impl.new() void g117() {}\n@TC.new() void g118() {}\n@TK.new() void g119() {}\n@K.zz(run) void g120() {}\n@S() void g121() {}\n@S.n() void g122() {}\n@EC('a') void g123() {}\n@EG<String>(run) void g124() {}\n@TEGG<String>(1) void g125() {}\n@TEGG<int>(run) void g126() {}\n@TEGG(1) void g127() {}\n@EG<num>.new(1) void g128() {}\n@Box<String>(1) void g129() {}\n@Box<int, int>(1) void g130() {}\n@K<int>() void g131() {}\n@EC<int>(1) void g132() {}\n@EG(run) void g134() {}\nclass Q1 { @C1() int f = 1; @K() int g = 1; }\nclass Q2 { @C1() void m() {} @K.n(2) void n() {} }\nvoid q3(@C1() int p, @K() int q) {}\nvoid q4() { @K() var l = 1; @K.n(1) void h() {} print(l); h(); }\nvoid q5() { @C1() var l = 1; print(l); }\nenum Q6 { @K() one, @En.one two }\n@C1() class Q7<@K() T> {}\n@K() extension Q8 on int { @KG<int>() int get twice => 2 * this; }\n@En() typedef Q9 = int;\n@K() @TK.n(1) @EC(1) mixin Q10 {}\nvoid main() {}\n",
        &[
            ("no_annotation_constructor_arguments", 36, 1, 2),
            ("no_annotation_constructor_arguments", 39, 1, 4),
            ("invalid_annotation", 40, 1, 6),
            ("invalid_annotation", 41, 1, 7),
            ("invalid_annotation", 42, 1, 7),
            ("extra_positional_arguments", 44, 4, 1),
            ("not_enough_positional_arguments", 45, 6, 1),
            ("const_with_non_constant_argument", 46, 6, 3),
            ("argument_type_not_assignable", 47, 6, 3),
            ("const_with_non_constant_argument", 50, 7, 3),
            ("non_constant_annotation_constructor", 51, 1, 5),
            ("non_constant_annotation_constructor", 52, 1, 5),
            ("non_constant_annotation_constructor", 53, 1, 8),
            ("no_annotation_constructor_arguments", 57, 1, 3),
            ("invalid_annotation", 60, 1, 8),
            ("non_constant_annotation_constructor", 64, 1, 2),
            ("non_constant_annotation_constructor", 65, 1, 5),
            ("no_annotation_constructor_arguments", 66, 1, 3),
            ("invalid_annotation", 69, 1, 9),
            ("const_with_non_constant_argument", 70, 5, 3),
            ("invalid_annotation", 71, 1, 6),
            ("invalid_annotation", 74, 1, 6),
            ("invalid_annotation", 77, 1, 2),
            ("invalid_annotation", 78, 1, 4),
            ("invalid_annotation", 79, 1, 6),
            ("invalid_annotation", 80, 1, 4),
            ("invalid_annotation", 81, 1, 5),
            ("invalid_annotation", 82, 1, 5),
            ("invalid_annotation", 83, 1, 3),
            ("const_with_non_constant_argument", 86, 7, 3),
            ("invalid_annotation", 87, 1, 8),
            ("invalid_annotation", 88, 1, 3),
            ("non_constant_annotation_constructor", 91, 1, 7),
            ("invalid_annotation", 93, 1, 5),
            ("invalid_annotation", 95, 1, 3),
            ("extra_positional_arguments", 96, 5, 1),
            ("non_constant_annotation_constructor", 97, 1, 6),
            ("invalid_annotation", 102, 1, 5),
            ("invalid_annotation", 103, 1, 3),
            ("no_annotation_constructor_arguments", 104, 1, 3),
            ("no_annotation_constructor_arguments", 105, 1, 5),
            ("invalid_annotation", 106, 1, 8),
            ("invalid_annotation", 107, 1, 6),
            ("non_constant_annotation_constructor", 108, 1, 5),
            ("extra_positional_arguments", 109, 5, 1),
            ("extra_positional_arguments", 111, 7, 1),
            ("invalid_annotation", 112, 1, 10),
            ("invalid_annotation", 113, 1, 7),
            ("invalid_annotation", 114, 1, 6),
            ("no_annotation_constructor_arguments", 117, 1, 3),
            ("invalid_annotation", 118, 1, 7),
            ("invalid_annotation", 121, 1, 11),
            ("extra_positional_arguments", 122, 6, 1),
            ("argument_type_not_assignable", 124, 12, 3),
            ("wrong_number_of_type_arguments", 125, 4, 10),
            ("wrong_number_of_type_arguments", 126, 5, 5),
            ("argument_type_not_assignable", 129, 13, 1),
            ("const_with_non_constant_argument", 131, 10, 3),
            ("const_with_non_constant_argument", 133, 6, 3),
            ("argument_type_not_assignable", 134, 6, 3),
            ("invalid_annotation", 135, 1, 4),
            ("invalid_annotation", 145, 1, 10),
            ("non_constant_annotation_constructor", 147, 1, 6),
            ("const_with_non_constant_argument", 149, 13, 3),
            ("argument_type_not_assignable", 150, 15, 1),
            ("const_with_non_constant_argument", 151, 12, 3),
            ("argument_type_not_assignable", 154, 14, 1),
            ("wrong_number_of_type_arguments", 155, 5, 10),
            ("wrong_number_of_type_arguments", 156, 3, 5),
            ("const_with_non_constant_argument", 158, 5, 3),
        ],
    ),
    // The same through an import prefix: the name after it is the class.
    (
        "anotacoes_com_prefixo.dart",
        "import 'anotacoes_com_prefixo.dart' as p;\nclass C { const C(int a); const C.n(int a); C.m(int a); }\nmixin Z {}\nclass K = C with Z;\ntypedef TK = K;\nextension type const EC(int i) { const EC.n(this.i); }\nclass Box<T> { final T v; const Box(this.v); const Box.n(this.v); }\nint run = 1;\n@p.C(1) void g1() {}\n@p.C(run) void g2() {}\n@p.C.n(1) void g3() {}\n@p.C.n(run) void g4() {}\n@p.C.new(run) void g5() {}\n@p.C.m(run) void g6() {}\n@p.C.zz(run) void g7() {}\n@p.K(run) void g8() {}\n@p.K.n(run) void g9() {}\n@p.K.zz(run) void g10() {}\n@p.TK(run) void g11() {}\n@p.TK.n(run) void g12() {}\n@p.EC(run) void g13() {}\n@p.EC.n(run) void g14() {}\n@p.Box<int>(run) void g15() {}\n@p.Box(run) void g16() {}\n@p.Box<int>.n(run) void g17() {}\n@p.C void g18() {}\n@p.C.n void g19() {}\n@p.K() void g20() {}\n@p.C('a') void g21() {}\n@p.K.n('a') void g22() {}\n@p.run void g23() {}\nvoid main() {}\n",
        &[
            ("const_with_non_constant_argument", 10, 6, 3),
            ("const_with_non_constant_argument", 12, 8, 3),
            ("const_with_non_constant_argument", 13, 10, 3),
            ("non_constant_annotation_constructor", 14, 1, 11),
            ("invalid_annotation", 15, 1, 12),
            ("const_with_non_constant_argument", 16, 6, 3),
            ("const_with_non_constant_argument", 17, 8, 3),
            ("invalid_annotation", 18, 1, 12),
            ("const_with_non_constant_argument", 19, 7, 3),
            ("const_with_non_constant_argument", 20, 9, 3),
            ("const_with_non_constant_argument", 21, 7, 3),
            ("const_with_non_constant_argument", 22, 9, 3),
            ("const_with_non_constant_argument", 23, 13, 3),
            ("const_with_non_constant_argument", 24, 8, 3),
            ("const_with_non_constant_argument", 25, 15, 3),
            ("no_annotation_constructor_arguments", 26, 1, 4),
            ("no_annotation_constructor_arguments", 27, 1, 6),
            ("not_enough_positional_arguments", 28, 6, 1),
            ("argument_type_not_assignable", 29, 6, 3),
            ("argument_type_not_assignable", 30, 8, 3),
            ("invalid_annotation", 31, 1, 6),
        ],
    ),
    (
        "iterator_of_a_dynamic_bound.dart",
        "Future<void> f<T extends dynamic>(T a, T? b) async {\n  for (final e in a) {\n    print(e);\n  }\n  for (int e in b) {\n    print(e);\n  }\n  await for (final e in a) {\n    print(e);\n  }\n  print([for (final e in a) e]);\n}\n",
        &[
            ("unchecked_use_of_nullable_value", 2, 19, 1),
            ("unchecked_use_of_nullable_value", 5, 17, 1),
            ("unchecked_use_of_nullable_value", 8, 25, 1),
            ("unchecked_use_of_nullable_value", 11, 26, 1),
        ],
    ),
    // A type parameter without a value in an `is` or an `as` of a constant is an error at the type,
    // `T` or `T?`. A constructor tear-off in a static member may name one (3.6.2).
    (
        "types_tested_in_constants.dart",
        "class E<X> {\n  const E();\n}\ntypedef Q<X> = int;\nclass C<T> {\n  final Object? v;\n  const C() : v = const [1 is T];\n  Object? a([Object? o = 1 is T, Object? p = 1 as T?]) => [o, p];\n  Object? b() => const [1 is! T, null as T, 1 is Q<T>, 1 is List<T>, E<T>, '${1 is T}'];\n}\nclass F<T> {\n  const F();\n  final Object? v = 1 is T;\n}\nclass G<T> {\n  final Object? v;\n  const G() : v = 1 is T;\n  const G.cast() : v = 1 as T;\n}\nenum N<T> {\n  a<int>();\n  final Object? v = (E<T>, 1 is T);\n}\nvoid f<T extends Object>() {\n  const a = 1 is T?;\n  const b = <Object>[if (1 is T) 2];\n  print([a, b, const G<int>(), const G<num>.cast()]);\n}\nenum S<T> {\n  a<int>();\n  static final x = E<T>.new;\n  static final y = List<T>.filled;\n  static final z = E<T>;\n}\nextension X<T> on List<T> {\n  static final x = E<T>.new;\n  static Object? m() => [List<T>.filled, E<T>];\n}\nvoid main() {}\n",
        &[
            ("const_type_parameter", 7, 31, 1),
            ("const_type_parameter", 8, 31, 1),
            ("const_type_parameter", 8, 51, 2),
            ("const_type_parameter", 9, 31, 1),
            ("const_type_parameter", 9, 42, 1),
            ("unnecessary_type_check", 9, 45, 9),
            ("const_type_parameter", 9, 84, 1),
            (
                "const_constructor_with_field_initialized_by_non_const",
                12,
                3,
                5,
            ),
            ("const_type_parameter", 13, 26, 1),
            ("const_type_parameter", 22, 33, 1),
            ("const_type_parameter", 25, 18, 2),
            ("const_type_parameter", 26, 31, 1),
            ("type_parameter_referenced_by_static", 33, 22, 1),
            ("type_parameter_referenced_by_static", 37, 44, 1),
        ],
    ),
];

#[test]
fn ported_rules_give_what_analyzer_3_6_2_gives() {
    let engine = engine();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-agent/regras-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("pubspec.yaml"),
        "name: regras\npublish_to: none\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    let g = Group {
        sdk: OracleSdk::V362,
        packages: Vec::new(),
        origin: String::new(),
    };
    let cfg = corpus::prepare(&root, "regras", &g).unwrap();
    let mut sources = Vec::new();
    for (name, text, _) in CASES {
        std::fs::create_dir_all(root.join(name).parent().unwrap()).unwrap();
        std::fs::write(root.join(name), text).unwrap();
        sources.push(root.join(name));
    }
    let ex = Execution {
        workers: 1,
        batch_size: sources.len(),
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let r = run_ours(
        &engine,
        &root,
        &sources,
        Some(&cfg),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        r.panics.is_empty(),
        "analyzer parity panics: {:?}",
        r.panics
    );
    let expected_total: usize = CASES.iter().map(|(_, _, records)| records.len()).sum();
    assert_eq!(
        r.records.len(),
        expected_total,
        "unexpected diagnostic count"
    );
    for (name, _, expected) in CASES {
        let mut found: Vec<(String, usize, usize, usize)> = r
            .records
            .iter()
            .filter(|x| x.file == *name)
            .map(|x| (x.code.clone(), x.line, x.column, x.length))
            .collect();
        found.sort();
        let mut exp: Vec<(String, usize, usize, usize)> = expected
            .iter()
            .map(|&(c, l, k, n)| (c.to_string(), l, k, n))
            .collect();
        exp.sort();
        assert_eq!(found, exp, "{name}");
    }
}

/// A class below `NativeFieldWrapperClass1` through 600 superclasses passes
/// as a `Pointer` to a `@Native` function, parameter or receiver, as one ten
/// levels below does (FE111): `dart analyze` 3.6.2 and 3.14.5 report nothing
/// on either file.
#[test]
fn native_field_wrappers_at_any_depth() {
    let engine = engine();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-agent/nfwc1-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("pubspec.yaml"),
        "name: regras\npublish_to: none\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    let g = Group {
        sdk: OracleSdk::V362,
        packages: Vec::new(),
        origin: String::new(),
    };
    let cfg = corpus::prepare(&root, "regras", &g).unwrap();
    let mut sources = Vec::new();
    for n in [10usize, 600] {
        let mut text = String::from(
            "import 'dart:ffi';\nimport 'dart:nativewrappers';\n\nbase class W0 extends NativeFieldWrapperClass1 {}\n",
        );
        for i in 1..n {
            text.push_str(&format!("base class W{i} extends W{} {{}}\n", i - 1));
        }
        let last = n - 1;
        text.push_str(&format!(
            "\nbase class M extends W{last} {{\n  @Native<Void Function(Pointer<Void>)>(symbol: 'm')\n  external void m();\n}}\n\n@Native<Void Function(Pointer<Void>)>(symbol: 'g')\nexternal void g(W{last} w);\n\nvoid main() {{\n  if (DateTime.now().year < 0) {{\n    g(W{last}());\n    M().m();\n  }}\n  print('ok');\n}}\n"
        ));
        let path = root.join(format!("chain{n}.dart"));
        std::fs::write(&path, text).unwrap();
        sources.push(path);
    }
    let ex = Execution {
        workers: 1,
        batch_size: sources.len(),
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let r = run_ours(
        &engine,
        &root,
        &sources,
        Some(&cfg),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        r.panics.is_empty(),
        "analyzer parity panics: {:?}",
        r.panics
    );
    let found: Vec<(String, String, usize)> = (r.records.iter())
        .map(|x| (x.file.clone(), x.code.clone(), x.line))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

/// The root and the files reached through another spelling of the same
/// directory (a link here; a different case on macOS or Windows, where the
/// file system ignores it): the loading canonicalizes the paths, and the
/// reports still come back at the paths as given, with "same package" judged
/// on the canonical root (`deprecated_member_use_from_same_package`, not
/// `deprecated_member_use`).
#[cfg(unix)]
#[test]
fn root_spelled_differently_from_the_file_system() {
    let engine = engine();
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-agent/grafia-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    let real = base.join("real");
    std::fs::create_dir_all(real.join("lib")).unwrap();
    std::fs::create_dir_all(real.join("bin")).unwrap();
    std::fs::write(
        real.join("pubspec.yaml"),
        "name: grafia\npublish_to: none\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    std::fs::write(
        real.join("lib/a.dart"),
        "@Deprecated('no')\nvoid old() {}\n",
    )
    .unwrap();
    std::fs::write(
        real.join("bin/main.dart"),
        "import 'package:corpus_grafia/a.dart';\nvoid main() => old();\n",
    )
    .unwrap();
    let g = Group {
        sdk: OracleSdk::V362,
        packages: Vec::new(),
        origin: String::new(),
    };
    let cfg = corpus::prepare(&real, "grafia", &g).unwrap();
    let link = base.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let sources = vec![link.join("bin/main.dart")];
    let ex = Execution {
        workers: 1,
        batch_size: 1,
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let cfg_link = link.join(cfg.strip_prefix(&real).unwrap());
    let r = run_ours(
        &engine,
        &link,
        &sources,
        Some(&cfg_link),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&base);
    let found: Vec<(String, String, usize)> = r
        .records
        .iter()
        .map(|x| (x.file.clone(), x.code.clone(), x.line))
        .collect();
    assert_eq!(
        found,
        vec![(
            "bin/main.dart".to_string(),
            "deprecated_member_use_from_same_package".to_string(),
            2
        )]
    );
}

/// `@internal` is the getter of `package:meta`: a package's own
/// `const internal = …` does not make an export invalid (image; checked
/// against `dart analyze` 3.6.2, 2026-10-13).
#[test]
fn internal_is_the_meta_getter() {
    let engine = engine();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join(format!("target/tmp-agent/interno-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("lib/src")).unwrap();
    std::fs::create_dir_all(root.join(".dart_tool")).unwrap();
    std::fs::write(
        root.join("pubspec.yaml"),
        "name: interno\npublish_to: none\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    let cfg = serde_json::json!({ "configVersion": 2, "packages": [
        { "name": "interno", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.6" },
        { "name": "meta", "rootUri": "../../../../corpus/diagnostics/pacotes/meta/", "packageUri": "lib/", "languageVersion": "2.12" },
    ]});
    std::fs::write(root.join(".dart_tool/package_config.json"), cfg.to_string()).unwrap();
    std::fs::write(
        root.join("lib/src/i.dart"),
        "class _I { const _I(); }\nconst internal = _I();\n",
    )
    .unwrap();
    std::fs::write(
        root.join("lib/src/a.dart"),
        "import 'i.dart';\nimport 'package:meta/meta.dart' as meta;\n@internal\nclass A {}\n@meta.internal\nclass B {}\n",
    )
    .unwrap();
    std::fs::write(root.join("lib/p.dart"), "export 'src/a.dart';\n").unwrap();
    let sources = vec![root.join("lib/p.dart")];
    let ex = Execution {
        workers: 1,
        batch_size: 1,
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let r = run_ours(
        &engine,
        &root,
        &sources,
        Some(&root.join(".dart_tool/package_config.json")),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&root);
    let found: Vec<(String, String, usize)> = r
        .records
        .iter()
        .map(|x| (x.file.clone(), x.code.clone(), x.line))
        .collect();
    assert_eq!(
        found,
        vec![(
            "lib/p.dart".to_string(),
            "invalid_export_of_internal_element".to_string(),
            1
        )]
    );
    assert!(
        r.records[0].problem_message.contains("'B'"),
        "{}",
        r.records[0].problem_message
    );
}

/// A `@literal` constructor called without `const` in a constant context is
/// already `const` (`InstanceCreationExpression.isConst`; ngrouter's
/// `const routerModule = Module(...)`; checked against `dart analyze` 3.6.2,
/// 2026-10-13).
#[test]
fn literal_constructor_in_a_constant_context() {
    let engine = engine();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join(format!("target/tmp-agent/literal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("lib")).unwrap();
    std::fs::create_dir_all(root.join(".dart_tool")).unwrap();
    std::fs::write(
        root.join("pubspec.yaml"),
        "name: literal\npublish_to: none\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    let cfg = serde_json::json!({ "configVersion": 2, "packages": [
        { "name": "literal", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.6" },
        { "name": "meta", "rootUri": "../../../../corpus/diagnostics/pacotes/meta/", "packageUri": "lib/", "languageVersion": "2.12" },
    ]});
    std::fs::write(root.join(".dart_tool/package_config.json"), cfg.to_string()).unwrap();
    std::fs::write(
        root.join("lib/a.dart"),
        "import 'package:meta/meta.dart';\nclass M {\n  @literal\n  const M();\n}\nconst m = M();\nfinal n = M();\nvar l = const [M()];\nfinal o = [M()];\n",
    )
    .unwrap();
    let sources = vec![root.join("lib/a.dart")];
    let ex = Execution {
        workers: 1,
        batch_size: 1,
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let r = run_ours(
        &engine,
        &root,
        &sources,
        Some(&root.join(".dart_tool/package_config.json")),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&root);
    let found: Vec<(String, usize, usize)> = r
        .records
        .iter()
        .map(|x| (x.code.clone(), x.line, x.column))
        .collect();
    let code = "non_const_call_to_literal_constructor".to_string();
    assert_eq!(found, vec![(code.clone(), 7, 11), (code, 9, 12)]);
}

/// Every spelling of the address of a directive, in `lib/` and outside it, as
/// `dart analyze` 3.14.5 answers for a `part` (3.6.2 is equal). Each line of the table
/// has the folder, the address, the answer and the address of the message; `/HERE` is the
/// package, and `SELF` the file with the directive. An `import` and an `export` of the
/// same address have the same answer with the text as written.
#[test]
#[cfg(unix)]
fn directive_addresses() {
    let engine = engine();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join(format!("target/tmp-agent/spellings-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".dart_tool")).unwrap();
    // The messages have the canonical path.
    let root = std::fs::canonicalize(&root).unwrap();
    let place = root.to_str().unwrap();
    let write = |name: &str, text: &str| {
        let file = root.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write("pubspec.yaml", "name: py\nenvironment:\n  sdk: ^3.6.0\n");
    write(
        ".dart_tool/package_config.json",
        r#"{"configVersion":2,"packages":[{"name":"py","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    );
    write("lib/c.dart", "");
    write("lib/c.g.dart", "");
    write("bin/c.dart", "");
    write("lib/part.dart", "part of 'nobody.dart';\n");
    write("bin/part.dart", "part of 'nobody.dart';\n");
    let mut sources = Vec::new();
    let mut expected = Vec::new();
    for (n, line) in include_str!("directive_addresses.txt").lines().enumerate() {
        let [folder, address, answer, shown] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let literal = address.replace("/HERE", place).replace('\\', r"\\");
        let part = format!("{folder}/part{n}.dart");
        write(&part, &format!("library l;\npart '{literal}';\n"));
        sources.push(root.join(&part));
        let code = match answer {
            "part" => None,
            "library" => Some("part_of_non_part"),
            "missing" => Some("uri_does_not_exist"),
            "generated" => Some("uri_has_not_been_generated"),
            "invalid" => Some("invalid_uri"),
            _ => panic!("{line}"),
        };
        if let Some(code) = code {
            let shown = shown
                .replace("/HERE", place)
                .replace("SELF", &format!("part{n}.dart"));
            expected.push((part, code.to_string(), Some(shown)));
        }
        for directive in ["import", "export"] {
            let file = format!("{folder}/{directive}{n}.dart");
            write(&file, &format!("{directive} '{literal}';\n"));
            sources.push(root.join(&file));
            let text = address.replace("/HERE", place);
            expected.extend(match code {
                Some("part_of_non_part") | None => None,
                Some(_) if address.starts_with("dart-ext:") => {
                    Some((file, "use_of_native_extension".to_string(), None))
                }
                Some(code) => Some((file, code.to_string(), Some(text))),
            });
        }
    }
    let ex = Execution {
        workers: 1,
        batch_size: 1000,
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let r = run_ours(
        &engine,
        &root,
        &sources,
        Some(&root.join(".dart_tool/package_config.json")),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&root);
    let codes = [
        "part_of_non_part",
        "uri_does_not_exist",
        "uri_has_not_been_generated",
        "invalid_uri",
        "use_of_native_extension",
    ];
    let mut found: Vec<(String, String, Option<String>)> = r
        .records
        .iter()
        .filter(|x| codes.contains(&x.code.as_str()))
        .map(|x| {
            // The address is between the first ` '` and the last quote.
            let message = x.problem_message.as_str();
            let shown = message.find(" '").and_then(|at| {
                let rest = &message[at + 2..];
                Some(rest[..rest.rfind('\'')?].to_string())
            });
            (x.file.clone(), x.code.clone(), shown)
        })
        .collect();
    // A record has no path of this machine.
    for (_, _, shown) in &mut expected {
        *shown = shown.as_deref().map(|s| without_root(s, &root));
    }
    found.sort();
    expected.sort();
    assert_eq!(found, expected);
}

/// The program that the analysis reads has the files that its diagnostics name: with a
/// query, an empty fragment, a host or escapes in the address, and with an open document
/// that is not on the disk (`dart analyze` 3.6.2 and 3.14.5).
#[test]
#[cfg(unix)]
fn names_through_the_address_of_a_directive() {
    let engine = engine();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join(format!("target/tmp-agent/names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = std::fs::canonicalize(&root).unwrap();
    let files = [
        ("lib/c.dart", "int c() => 1;\n"),
        ("lib/fragment.dart", "import 'c.dart#f';\nint y() => c();\n"),
        (
            "lib/host.dart",
            "import '//a/py/c.dart';\nint y() => c();\n",
        ),
        ("lib/escape.dart", "export '%63.dart?q';\n"),
        ("bin/c.dart", "int c() => 1;\nint d = 'c';\n"),
        (
            "bin/query.dart",
            "import 'c.dart?q';\nvoid main() => print(c());\n",
        ),
        (
            "bin/empty.dart",
            "import 'c.dart#';\nvoid main() => print(c());\n",
        ),
        (
            "bin/slash.dart",
            "import 'package:/py/c.dart';\nvoid main() => print(c());\n",
        ),
        (
            "bin/scheme.dart",
            "import 'FILE:///HERE/bin/c.dart#';\nvoid main() => print(c());\n",
        ),
        (
            "bin/zone.dart",
            "import 'package:py/escape.dart';\n\
             import '//[fe80::1%25en0]/HERE/bin/c.dart' as z;\n\
             void main() => print(c() + z.c());\n",
        ),
        (
            "bin/whole.dart",
            "part 'p.dart?q';\nvoid main() => print(v);\n",
        ),
        (
            "bin/p.dart",
            "part of 'whole.dart#';\nfinal v = 1;\nint w = 'p';\n",
        ),
        (
            "bin/a b/whole.dart",
            "part 'x%20y.dart';\nvoid main() => print(v);\n",
        ),
        (
            "bin/a b/x y.dart",
            "part of 'whole.dart?q';\nfinal v = 1;\nint w = 'x';\n",
        ),
    ];
    let write = |name: &str, text: &str| {
        let file = root.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        file
    };
    let sources: Vec<PathBuf> = files
        .iter()
        .map(|(name, text)| write(name, &text.replace("/HERE", root.to_str().unwrap())))
        .collect();
    let open = write(
        "open.dart",
        "import 'new.dart?q';\npart 'new_part.dart#';\nvoid main() => print(n() + v);\n",
    );
    let config = write(
        ".dart_tool/package_config.json",
        r#"{"configVersion":2,"packages":[{"name":"py","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    );
    let ex = Execution {
        workers: 1,
        batch_size: 100,
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let options = filters::AnalysisOptions::default();
    let r = run_ours(&engine, &root, &sources, Some(&config), &options, &ex);
    let texts = [
        ("new.dart", "int n() => 1;\n"),
        ("new_part.dart", "part of 'open.dart?q';\nfinal v = 1;\n"),
    ]
    .map(|(name, text)| (key(&root.join(name)), text.to_string()));
    let batch = std::slice::from_ref(&open);
    let unsaved = engine.analyze_with(&root, batch, Some(&config), &texts.into(), &|| false);
    let _ = std::fs::remove_dir_all(&root);
    let mut found: Vec<(&str, usize, &str)> = r
        .records
        .iter()
        .map(|x| (x.file.as_str(), x.line, x.code.as_str()))
        .collect();
    found.sort();
    let expected = [
        ("bin/a b/x y.dart", 3, "invalid_assignment"),
        ("bin/c.dart", 2, "invalid_assignment"),
        ("bin/p.dart", 3, "invalid_assignment"),
        ("lib/fragment.dart", 1, "uri_does_not_exist"),
        ("lib/fragment.dart", 2, "undefined_function"),
    ];
    assert_eq!(found, expected);
    let unsaved = unsaved.unwrap();
    assert!(unsaved.files[&key(&open)].diags.is_empty());
}

/// A relative address in a package's `lib/`: `..` stops at its root, `%20` is
/// a space, and the error of a `part` shows the `package:` address, whether
/// the file exists outside `lib/` or not (`dart analyze` 3.6.2 and 3.14.5).
#[test]
fn relative_addresses_in_a_package() {
    let engine = engine();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join(format!("target/tmp-agent/addresses-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let files = [
        ("pubspec.yaml", "name: p2\nenvironment:\n  sdk: ^3.6.0\n"),
        ("out.dart", "int o = 1;\n"),
        ("outpart.dart", "part of 'lib/src/u.dart';\n"),
        ("lib/c.dart", "int c = 1;\n"),
        ("lib/a b/s.dart", "int s = 1;\n"),
        ("lib/inpart.dart", "part of 'src/u.dart';\n"),
        (
            "lib/src/u.dart",
            "import '../../../c.dart';\nimport '../../out.dart';\nimport 'a%20b/s.dart';\n\
             import '../a%20b/s.dart';\npart '../../inpart.dart';\npart '../../outpart.dart';\n\
             part 'none.dart';\nint x = c + s;\n",
        ),
        (
            "test/t.dart",
            "import '../lib/c.dart';\nimport '../out.dart';\nint y = c + o;\n",
        ),
    ];
    for (name, text) in files {
        let file = root.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let config = root.join(".dart_tool/package_config.json");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        r#"{"configVersion":2,"packages":[{"name":"p2","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    let ex = Execution {
        workers: 1,
        batch_size: 1,
        progress: false,
        isolate: None,
        max_time: std::time::Duration::from_secs(600),
    };
    let r = run_ours(
        &engine,
        &root,
        &[root.join("lib/src/u.dart"), root.join("test/t.dart")],
        Some(&config),
        &filters::AnalysisOptions::default(),
        &ex,
    );
    let _ = std::fs::remove_dir_all(&root);
    let found: Vec<(&str, usize, &str)> = r
        .records
        .iter()
        .filter(|x| x.code == "uri_does_not_exist")
        .map(|x| (x.file.as_str(), x.line, x.problem_message.as_str()))
        .collect();
    let missing = |uri: &str| format!("Target of URI doesn't exist: '{uri}'.");
    let expected = [
        (2, missing("../../out.dart")),
        (3, missing("a%20b/s.dart")),
        (6, missing("package:p2/outpart.dart")),
        (7, missing("package:p2/src/none.dart")),
    ];
    assert_eq!(
        found,
        expected
            .iter()
            .map(|(line, message)| ("lib/src/u.dart", *line, message.as_str()))
            .collect::<Vec<_>>()
    );
    assert!(r.records.iter().all(|x| x.code != "undefined_identifier"));
}
