//! Long chains in valid programs (FE111): named mixin applications, aliases of
//! `void`, bounds of type parameters and nested lists, each longer than the
//! fixed depth it used to have. `analyze` reports what `dart analyze` 3.6.2 and
//! 3.14.5 report on the same programs: nothing, except the nullable iterator of
//! the chain bounded by `dynamic`, the `switch` without `case false` and the
//! invalid programs at the end, which both report. The lists nested 300 deep
//! are what 3.6.2 reports; 3.14.5 refuses them (UP253).
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A reduced `dart:core`: the classes the programs name.
const CORE: &str = "library dart.core;
class Object {
  const Object();
  bool operator ==(Object other) => true;
  external int get hashCode;
}
class Null {}
class bool {}
abstract class num {}
abstract class int extends num {}
abstract class double extends num {}
abstract class String {}
abstract class Function {}
abstract class Iterable<E> {
  int get length;
}
abstract class List<E> implements Iterable<E> {}
";

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(files: &[(&str, String)]) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/analyze-long-chains-tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
        std::fs::create_dir_all(root.join("sdk/lib/core")).unwrap();
        std::fs::write(
            root.join("sdk/lib/libraries.json"),
            r#"{"dartdevc":{"libraries":{"core":{"uri":"core/core.dart","patches":[]}}}}"#,
        )
        .unwrap();
        std::fs::write(root.join("sdk/lib/core/core.dart"), CORE).unwrap();
        std::fs::write(
            root.join("pubspec.yaml"),
            "name: chains_fixture\nenvironment:\n  sdk: ^3.6.0\n",
        )
        .unwrap();
        for (name, text) in files {
            std::fs::write(root.join(name), text).unwrap();
        }
        Self { root }
    }

    fn analyze(&self, all: bool) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge"));
        command
            .args(["analyze", "--format=json", "--sdk-path"])
            .arg(self.root.join("sdk"));
        if all {
            command.arg("--all");
        }
        command
            .arg(self.root.join("main.dart"))
            .env("TMPDIR", &self.root)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The codes of the report, sorted.
fn codes(output: &Output) -> Vec<String> {
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let mut codes: Vec<String> = report["diagnostics"]
        .as_array()
        .unwrap_or_else(|| panic!("no diagnostics: {report}"))
        .iter()
        .map(|d| d["code"].as_str().unwrap_or("").to_string())
        .collect();
    codes.sort();
    codes
}

/// `mixin M {}` and the named applications `A1` to `An`, each over the one
/// before it, from `A0`.
fn applications(n: usize) -> String {
    let mut text = String::from("mixin M {}\n");
    for i in 1..=n {
        text.push_str(&format!("class A{i} = A{} with M;\n", i - 1));
    }
    text
}

/// `class A0<T>` with a constructor taking a `T`, `mixin M {}`, the named
/// application `A1` of `A0<int>`, and `A2` to `An`, each over the one before.
fn generic_applications(n: usize) -> String {
    let mut text = String::from(
        "class A0<T> { final T x; A0(this.x); }\nmixin M {}\nclass A1 = A0<int> with M;\n",
    );
    for i in 2..=n {
        text.push_str(&format!("class A{i} = A{} with M;\n", i - 1));
    }
    text
}

/// The type parameters `X0 extends first` to `X(n-1)`, each bounded by the
/// one before it.
fn bounds(first: &str, n: usize) -> String {
    let mut text = format!("X0 extends {first}");
    for i in 1..n {
        text.push_str(&format!(", X{i} extends X{}", i - 1));
    }
    text
}

/// `typedef V0 = void;` and the aliases `V1` to `Vn`, each of the one before.
fn void_aliases(n: usize) -> String {
    let mut text = String::from("typedef V0 = void;\n");
    for i in 1..=n {
        text.push_str(&format!("typedef V{i} = V{};\n", i - 1));
    }
    text
}

/// `typedef {p}0 = List<{inner}>;` and the aliases `{p}1` to `{p}n`, each a list
/// of the one before.
fn nested_lists(p: &str, inner: &str, n: usize) -> String {
    let mut text = format!("typedef {p}0 = List<{inner}>;\n");
    for i in 1..=n {
        text.push_str(&format!("typedef {p}{i} = List<{p}{}>;\n", i - 1));
    }
    text
}

/// A program, its files, the exit code and the codes of `analyze`.
type Case = (
    &'static str,
    Vec<(&'static str, String)>,
    i32,
    Vec<&'static str>,
);

#[test]
fn long_chains_in_valid_programs_give_no_false_error() {
    let cases: Vec<Case> = vec![
        (
            "70 named mixin applications to the constructor",
            vec![(
                "main.dart",
                format!(
                    "class A0 {{ final int v; A0(this.v); }}\n{}void main() {{ A70(7); }}\n",
                    applications(70)
                ),
            )],
            0,
            vec![],
        ),
        (
            "implicit constructor over 17 named applications",
            vec![(
                "main.dart",
                format!(
                    "class A0 {{}}\n{}class C extends A17 {{}}\nvoid main() {{ C(); }}\n",
                    applications(17)
                ),
            )],
            0,
            vec![],
        ),
        (
            "super parameter over 17 named applications",
            vec![(
                "main.dart",
                format!(
                    "class A0 {{ final int x; A0(this.x); }}\n{}class C extends A17 {{ C(super.x); }}\nvoid main() {{ C(4); }}\n",
                    applications(17)
                ),
            )],
            0,
            vec![],
        ),
        (
            "setter typed by 11 aliases of void",
            vec![(
                "main.dart",
                format!(
                    "{}class K {{ V11 set value(int v) {{}} }}\nvoid main() {{ K().value = 3; }}\n",
                    void_aliases(11)
                ),
            )],
            0,
            vec![],
        ),
        (
            "operator typed by two aliases of void",
            vec![(
                "main.dart",
                format!(
                    "{}class K {{ V1 operator []=(int i, int v) {{}} }}\nvoid main() {{ K()[0] = 1; }}\n",
                    void_aliases(1)
                ),
            )],
            0,
            vec![],
        ),
        (
            "operator typed by an imported alias of void",
            vec![
                ("a.dart", "typedef V = void;\n".to_string()),
                (
                    "main.dart",
                    "import 'a.dart';\nclass K { V operator []=(int i, int v) {} }\nvoid main() { K()[0] = 1; }\n"
                        .to_string(),
                ),
            ],
            0,
            vec![],
        ),
        (
            "pattern for-in over 17 bounds",
            vec![(
                "main.dart",
                format!(
                    "void f<{}>(X16 x) {{ for (var (a) in x) {{ a; }} }}\nvoid main() {{}}\n",
                    bounds("List<int>", 17)
                ),
            )],
            0,
            vec![],
        ),
        (
            "for-in over 18 bounds to dynamic",
            vec![(
                "main.dart",
                format!(
                    "void f<{}>(X17 x) {{ for (var a in x) {{ a; }} }}\nvoid main() {{}}\n",
                    bounds("dynamic", 18)
                ),
            )],
            3,
            vec!["unchecked_use_of_nullable_value"],
        ),
        (
            "member over 18 bounds to dynamic",
            vec![(
                "main.dart",
                format!(
                    "Object? f<{}>(X17 x) => x.length;\nvoid main() {{}}\n",
                    bounds("dynamic", 18)
                ),
            )],
            0,
            vec![],
        ),
        (
            "implicit call over 17 bounds to an extension type",
            vec![(
                "main.dart",
                format!(
                    "extension type E(int _) {{ int call() => 1; }}\nint f<{}>(X16 x) => x();\nvoid main() {{}}\n",
                    bounds("E", 17)
                ),
            )],
            0,
            vec![],
        ),
        // FE138: the associated parameter is `T` of `A0`, seen with the
        // arguments of the applications.
        (
            "typed super parameter over a named application of a generic class",
            vec![(
                "main.dart",
                format!(
                    "{}class C extends A1 {{ C(int super.x); }}\nvoid main() {{ C(4); }}\n",
                    generic_applications(1)
                ),
            )],
            0,
            vec![],
        ),
        (
            "typed super parameter over 17 named applications of a generic class",
            vec![(
                "main.dart",
                format!(
                    "{}class C extends A17 {{ C(int super.x); }}\nvoid main() {{ C(4); }}\n",
                    generic_applications(17)
                ),
            )],
            0,
            vec![],
        ),
        (
            "typed super parameters over generic named applications",
            vec![(
                "main.dart",
                format!(
                    "{}class B1<U> = A0<U> with M;\nclass B2<V> = B1<List<V>> with M;\nclass E extends B2<String> {{ E(List<String> super.x); }}\nclass F<W> extends B2<W> {{ F(List<W> super.x); }}\nvoid main() {{ E([]); F<int>([]); }}\n",
                    generic_applications(1)
                ),
            )],
            0,
            vec![],
        ),
        (
            "wider super parameter over a named application of a generic class",
            vec![(
                "main.dart",
                format!(
                    "{}class C extends A1 {{ C(num super.x); }}\nvoid main() {{ C(4); }}\n",
                    generic_applications(1)
                ),
            )],
            3,
            vec!["super_formal_parameter_type_is_not_subtype_of_associated"],
        ),
        // A type variable at the end of 600 bounds on `bool` is always
        // exhaustive, as `bool` is: the `switch` needs no `default`, and one
        // without `case false` is not exhaustive.
        (
            "switch over 600 bounds to bool",
            vec![(
                "main.dart",
                format!(
                    "class C<{}> {{ int go(X599 x) {{ switch (x) {{ case true: return 1; case false: return 2; }} }} }}\nvoid main() {{}}\n",
                    bounds("bool", 600)
                ),
            )],
            0,
            vec![],
        ),
        (
            "switch over 600 bounds to bool without a case",
            vec![(
                "main.dart",
                format!(
                    "class C<{}> {{ void go(X599 x) {{ switch (x) {{ case true: return; }} }} }}\nvoid main() {{}}\n",
                    bounds("bool", 600)
                ),
            )],
            3,
            vec!["non_exhaustive_switch_statement"],
        ),
        // A mixin with a field under 70 named applications: the constructor
        // that they forward is not `const`.
        (
            "const through 70 named applications over a mixin with a field",
            vec![(
                "main.dart",
                format!(
                    "class B {{ const B(); }}\nmixin MF {{ int x = 0; }}\nclass A0 = B with MF;\n{}const c = A70();\nvoid main() {{}}\n",
                    applications(70)
                ),
            )],
            3,
            vec![
                "const_initialized_with_non_constant_value",
                "const_with_non_const",
            ],
        ),
        // The upper bound of two lists nested 300 deep, of `int` and of
        // `double`, is the list nested as deep of `num`.
        (
            "conditional of two lists nested 300 deep",
            vec![(
                "main.dart",
                format!(
                    "{}{}{}N300 f(bool b, I300 x, D300 y) {{ var z = b ? x : y; return z; }}\nvoid main() {{}}\n",
                    nested_lists("I", "int", 300),
                    nested_lists("D", "double", 300),
                    nested_lists("N", "num", 300)
                ),
            )],
            0,
            vec![],
        ),
        // A subclass of a sealed class through 60 mixins is one of its
        // direct subtypes: a `switch` without it is not exhaustive.
        (
            "switch over a sealed class with a subclass through 60 mixins",
            vec![(
                "main.dart",
                format!(
                    "sealed class S {{}}\nclass A extends S {{}}\n{}class D extends S with {} {{}}\nint f(S s) => switch (s) {{ A() => 1 }};\nvoid main() {{}}\n",
                    (1..=60).map(|i| format!("mixin M{i} {{}}\n")).collect::<String>(),
                    (1..=60).map(|i| format!("M{i}")).collect::<Vec<_>>().join(", ")
                ),
            )],
            3,
            vec!["non_exhaustive_switch_expression"],
        ),
    ];
    for (name, files, exit, want) in cases {
        let f = Fixture::new(&files);
        for all in [false, true] {
            let output = f.analyze(all);
            assert_eq!(codes(&output), want, "{name}, all={all}");
            assert_eq!(output.status.code(), Some(exit), "{name}, all={all}");
        }
    }
}
