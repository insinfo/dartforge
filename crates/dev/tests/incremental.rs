//! Every revision of a long session gives what a compilation from scratch
//! gives: the same files, byte for byte, or the same errors.
//!
//! Each scenario aims at something a session keeps between edits (the program
//! with its types, the API of each library, the text of each class) and at an
//! edit that would show it stale.

use dartforge_dev::Session;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const CORE: &str = r#"
library dart.core;
class Object {
  const Object();
  external bool operator ==(Object other);
  String toString() => "";
  external dynamic noSuchMethod(Invocation i);
}
class num extends Object {}
class int extends num { int operator +(int o) => this; }
class double extends num {}
class String extends Object { int get length => 0; }
class bool extends Object {}
class Null extends Object {}
class Function extends Object {}
class Record extends Object {}
class Iterable<E> extends Object {}
class List<E> extends Object implements Iterable<E> {}
class Map<K, V> extends Object {}
class Set<E> extends Object implements Iterable<E> {}
class Type extends Object {}
class Symbol extends Object {}
class Enum extends Object {}
class StackTrace extends Object {}
class Invocation extends Object {}
class Comparable<T> extends Object {}
const Object override = Object();
void print(Object? o) {}
"#;

const INTEROP: &str = r#"
library dart.js_interop;
class JS { final String? name; const JS([this.name]); }
class _StaticInterop { const _StaticInterop(); }
const _StaticInterop staticInterop = _StaticInterop();
"#;

/// What a compilation must do with a revision.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Expect {
    /// Compile from the kept program.
    Kept,
    /// Compile after a load.
    Loaded,
    Refused,
}
use Expect::{Kept, Loaded, Refused};

struct Project {
    tmp: tempfile::TempDir,
    dir: PathBuf,
}

impl Project {
    fn new() -> Project {
        let tmp = tempfile::tempdir().unwrap();
        let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
        std::fs::create_dir_all(dir.join("sdk/lib/core")).unwrap();
        std::fs::write(
            dir.join("sdk/lib/libraries.json"),
            r#"{"dartdevc":{"libraries":{
                "core":{"uri":"core/core.dart","patches":[]},
                "js_interop":{"uri":"js_interop/js_interop.dart","patches":[]}
            }}}"#,
        )
        .unwrap();
        std::fs::write(dir.join("sdk/lib/core/core.dart"), CORE).unwrap();
        std::fs::create_dir_all(dir.join("sdk/lib/js_interop")).unwrap();
        std::fs::write(dir.join("sdk/lib/js_interop/js_interop.dart"), INTEROP).unwrap();
        Project { tmp, dir }
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn session(&self, output: &Path) -> Session {
        let sdk = self.dir.join("sdk/lib");
        Session::new(&self.dir.join("main.dart"), Some(&sdk), None, output).unwrap()
    }
}

/// The files written, or the errors.
type Outcome = Result<BTreeMap<String, String>, Vec<String>>;

fn outcome(session: &mut Session, output: &Path) -> (Outcome, bool) {
    match session.compile() {
        Ok(report) => {
            let mut files = BTreeMap::new();
            read_all(output, output, &mut files);
            (Ok(files), report.outline.is_zero())
        }
        Err(f) => (Err(f.errors.iter().map(|e| e.headline()).collect()), false),
    }
}

fn read_all(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            read_all(root, &p, out);
        } else {
            let name = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            out.insert(name, std::fs::read_to_string(&p).unwrap());
        }
    }
}

/// Runs the revisions (files to write, what must happen) in one session, and
/// each one from scratch too.
fn scenario(revisions: &[(&[(&str, &str)], Expect)]) {
    let p = Project::new();
    let output = p.dir.join("session");
    let mut session = None;
    for (n, (files, expect)) in revisions.iter().enumerate() {
        for (name, text) in *files {
            p.write(name, text);
        }
        let s = session.get_or_insert_with(|| p.session(&output));
        for (name, _) in *files {
            s.file_changed(&p.dir.join(name));
        }
        let (got, kept) = outcome(s, &output);
        let clean = p.dir.join(format!("clean{n}"));
        let (want, _) = outcome(&mut p.session(&clean), &clean);
        let did = match (&got, kept) {
            (Err(_), _) => Refused,
            (Ok(_), true) => Kept,
            (Ok(_), false) => Loaded,
        };
        assert_eq!(did, *expect, "revision {n}: {:?}", got.as_ref().err());
        match (&got, &want) {
            (Ok(a), Ok(b)) => {
                assert_eq!(
                    a.keys().collect::<Vec<_>>(),
                    b.keys().collect::<Vec<_>>(),
                    "revision {n}: the files"
                );
                for (name, text) in b {
                    assert!(
                        a[name] == *text,
                        "revision {n}: {name}\nsession:\n{}\nclean:\n{text}",
                        a[name]
                    );
                }
            }
            _ => assert_eq!(got, want, "revision {n}"),
        }
    }
    drop(p.tmp);
}

#[test]
fn bodies_are_replaced_in_the_kept_program() {
    let main = |body: &str| {
        format!("import 'a.dart';\nvoid main() {{ {body} }}\nclass M {{ int m(int x) => x; }}\n")
    };
    let a = "class A { List<int>? f; int g() { return 1; } }\nint typed = 1;\n";
    scenario(&[
        (
            &[("main.dart", &main("print(A().g());")), ("a.dart", a)],
            Loaded,
        ),
        // More and fewer types in a body: the ids of the signatures' types move.
        (
            &[(
                "main.dart",
                &main("List<Map<int, String>>? x; print(x); M().m(2);"),
            )],
            Kept,
        ),
        (
            &[(
                "a.dart",
                &a.replace("return 1", "Set<int>? s; print(s); return 2"),
            )],
            Kept,
        ),
        (
            &[("a.dart", &a.replace("typed = 1", "typed = 1 + 1"))],
            Kept,
        ),
        (&[("main.dart", &main(""))], Kept),
        // Nothing changed.
        (&[], Kept),
        // A type error leaves the kept program in use.
        (&[("a.dart", &a.replace("return 1", "return 'a'"))], Refused),
        (&[("main.dart", &main("int y = 'a'; print(y);"))], Refused),
        (&[("a.dart", a)], Refused),
        (&[("main.dart", &main("print(3);"))], Kept),
        // A syntax error in a body, and the fix.
        (&[("main.dart", &main("print(;"))], Refused),
        (&[("main.dart", &main("print(4);"))], Loaded),
        (&[("main.dart", &main("print(5);"))], Kept),
    ]);
}

/// The text of a class is cached by its number in the program: a class before it
/// shifts the number.
#[test]
fn a_new_class_shifts_the_cached_ones() {
    let c = |n: u32| {
        format!(
            "import 'd.dart';\nclass C1 {{ int c1() => {n}; }}\nclass C2 extends D {{ int c2() => 2; }}\n"
        )
    };
    let d = "import 'c.dart';\nclass D { int d() => 1; }\nclass D2 { C1? c; }\nclass D3 {}\n";
    let main = "import 'a.dart';\nimport 'c.dart';\nimport 'd.dart';\nvoid main() { print(A()); print(C2().d()); print(D2().c); }\n";
    scenario(&[
        (
            &[
                ("main.dart", main),
                ("a.dart", "class A {}\n"),
                ("c.dart", &c(1)),
                ("d.dart", d),
            ],
            Loaded,
        ),
        (
            &[("a.dart", "class New { int n() => 7; }\nclass A {}\n")],
            Loaded,
        ),
        (&[("c.dart", &c(2))], Kept),
        // In the cycle itself, and private: no dependent sees it.
        (
            &[(
                "c.dart",
                &c(3).replace("class C1", "class _P { int p() => 8; }\nclass C1"),
            )],
            Loaded,
        ),
        (&[("c.dart", &c(4))], Loaded),
    ]);
}

#[test]
fn the_imports_move_the_modules() {
    let imports = "import 'a.dart';\nimport 'b.dart';\n";
    let main = |imports: &str| {
        format!(
            "{imports}import 'c.dart';\nvoid main() {{ print(a()); print(b()); print(sum()); }}\n"
        )
    };
    let a = "int a() => 1;\n";
    let b = "import 'a.dart';\nint b() => a();\n";
    let c = format!("{imports}int sum() => a() + b();\n");
    scenario(&[
        (
            &[
                ("main.dart", &main(imports)),
                ("a.dart", a),
                ("b.dart", b),
                ("c.dart", &c),
            ],
            Loaded,
        ),
        // A cycle: both libraries in one module; then not anymore.
        (
            &[(
                "a.dart",
                "import 'b.dart';\nint a() => 1;\nint d() => b();\n",
            )],
            Loaded,
        ),
        (&[("a.dart", a)], Loaded),
        // The same libraries in another order, which `c.dart` follows.
        (&[("b.dart", "int b() => 1;\n")], Loaded),
        (
            &[("main.dart", &main("import 'b.dart';\nimport 'a.dart';\n"))],
            Loaded,
        ),
        (&[("b.dart", "int b() => 2;\n")], Kept),
    ]);
}

/// What a dependent sees without a written type or with no public name.
#[test]
fn dependents_follow_what_they_see() {
    let main = "import 'a.dart';\nvoid main() { int x = inferred; int y = through; print(x); print(y); }\n";
    let a = |x: &str, f: &str| {
        format!("var inferred = {x};\nvar through = _f();\n{f}\nint _unseen(int x) => x;\n")
    };
    scenario(&[
        (
            &[
                ("main.dart", main),
                ("a.dart", &a("1", "int _f() => throw 1;")),
            ],
            Loaded,
        ),
        (&[("a.dart", &a("'a'", "int _f() => throw 1;"))], Refused),
        (&[("a.dart", &a("2", "int _f() => throw 1;"))], Kept),
        (&[("a.dart", &a("2", "String _f() => throw 1;"))], Refused),
        (&[("a.dart", &a("2", "int _f() => throw 2;"))], Kept),
        (&[("a.dart", &a("2", "int _f() => throw 3;"))], Kept),
    ]);
    let main = "import 'a.dart';\nabstract class Z extends B with M {}\nclass D extends Base { D({super.x}); }\nclass N implements Base { dynamic noSuchMethod(Invocation i) => 1; }\nconst c = Value(other);\nvoid main() { Z? z; print(z); print(c); print(D().x); print(N()); }\n";
    let a = |mixin: &str, default: &str, value: &str| {
        format!(
            "abstract class B {{ String s(); }}\nmixin M on B {{ String m() => {mixin}; }}\nclass Value {{ final bool ok; const Value(this.ok) : assert(ok); }}\nclass Base {{ final int x; Base({{this.x = 1}}); int q([int v = {default}]) => v; }}\nconst _value = {value};\nconst bool other = _value;\nint body() => 1;\n"
        )
    };
    scenario(&[
        (
            &[("main.dart", main), ("a.dart", &a("'m'", "1", "true"))],
            Loaded,
        ),
        // The forwarder of `N.q` repeats the default value.
        (&[("a.dart", &a("'m'", "2", "true"))], Kept),
        // The value fails the `assert` of a constant of the dependent.
        (&[("a.dart", &a("'m'", "2", "false"))], Refused),
        (&[("a.dart", &a("super.toString()", "2", "true"))], Kept),
        // `B.s` is abstract: whoever mixes `M` in must have an `s`.
        (&[("a.dart", &a("super.s()", "2", "true"))], Refused),
        (&[("a.dart", &a("'n'", "2", "true"))], Kept),
    ]);
}

/// The text of a library depends on the classes of others that mix its classes in
/// or implement them: the private fields that an application overrides, the
/// initializer of a class used as a mixin, the covariant fields of a class
/// implemented outside its prototype chain.
#[test]
fn a_library_follows_who_uses_its_classes() {
    let a = "class A { int _p = 1; covariant int q = 2; int get a => _p; }\nmixin M { int _p = 3; int get m => _p; }\nmixin N { int _p = 4; int get n => _p; }\nmixin class P { int _p = 5; late int _l; int get p => _p; }\nmixin class Q = Object with M;\ntypedef TA = A;\ntypedef TM = M;\n";
    let mains = [
        "class C extends A {}",
        "class C extends A with M {}",
        "class C extends A {}\nclass D with M {}",
        "class C extends A {}\nclass D with M, N {}",
        "class C extends A {}\nclass D with N, M {}",
        "class C extends TA with TM {}",
        "class C extends A {}\nclass D with M implements A { int get a => 1; int q = 1; }",
        "class C extends A {}\nclass D implements A { dynamic noSuchMethod(Invocation i) => 1; }",
        "abstract class D implements A {}\nclass C extends A {}",
        "class E extends P {}\nclass C extends A {}",
        "class E with P {}\nclass C extends A {}",
        "class E extends P with P {}\nclass C extends A {}",
        "class E extends P {}\nclass C extends E with P {}",
        "class E extends Q {}\nclass C extends A {}",
        "class E extends Q with M {}\nclass C extends A {}",
        "class E extends Q {}\nclass C extends E with Q {}",
        "class C extends A {}",
    ]
    .map(|classes| format!("import 'a.dart';\n{classes}\nvoid main() {{ print(C()); }}\n"));
    let revisions: Vec<[(&str, &str); 1]> =
        mains.iter().map(|m| [("main.dart", m.as_str())]).collect();
    let first = [("main.dart", mains[0].as_str()), ("a.dart", a)];
    let mut all: Vec<(&[(&str, &str)], Expect)> = vec![(&first, Loaded)];
    all.extend(revisions[1..].iter().map(|r| (r.as_slice(), Loaded)));
    scenario(&all);
}

/// A constant of another library is judged by its value.
#[test]
fn cited_constants_have_their_values() {
    let a = "import 'b.dart';\nclass P { final bool ok; const P(this.ok) : assert(ok); }\nconst good = yes;\n";
    let b = "const yes = true;\nconst no = false;\n";
    let main = |v: &str| {
        format!(
            "import 'a.dart';\nimport 'b.dart';\nvoid main() {{ const p = P({v}); print(p); }}\n"
        )
    };
    scenario(&[
        (
            &[("main.dart", &main("good")), ("a.dart", a), ("b.dart", b)],
            Loaded,
        ),
        (&[("main.dart", &main("yes"))], Kept),
        (&[("main.dart", &main("no"))], Refused),
        (&[("main.dart", &main("good"))], Kept),
    ]);
}

/// The value comes from a third library, through each piece of the second one
/// that a constant is made of.
#[test]
fn constants_are_followed_across_libraries() {
    let c = "const yes = true;\nconst no = false;\n";
    let a = |pieces: [&str; 5]| {
        let [field, default, argument, target, constant] = pieces;
        format!(
            "import 'c.dart';\n\
             class Check {{ final bool ok; const Check(this.ok) : assert(ok); }}\n\
             class Base {{ final check = const [{field}]; final bool ok; const Base([this.ok = {default}]) : assert(ok); }}\n\
             class Derived extends Base {{ const Derived(); }}\n\
             abstract class Shape {{ const factory Shape() = _Square; }}\n\
             class _Square implements Shape {{ final bool ok; const _Square() : ok = {target}, assert({target}); }}\n\
             enum Color {{ red({argument}); final bool ok; const Color(this.ok) : assert(ok); }}\n\
             const check = Check({constant});\n"
        )
    };
    let main = |v: &str| format!("import 'a.dart';\nvoid main() {{ const p = {v}; print(p); }}\n");
    let good = a(["yes", "yes", "yes", "yes", "yes"]);
    scenario(&[
        (
            &[("main.dart", &main("1")), ("a.dart", &good), ("c.dart", c)],
            Loaded,
        ),
        (&[("main.dart", &main("Derived()"))], Kept),
        (&[("main.dart", &main("Shape()"))], Kept),
        (&[("main.dart", &main("Color.values"))], Kept),
        (&[("main.dart", &main("[Color.red, check]"))], Kept),
        // The failing value is there before the edit that reads it.
        (
            &[
                ("main.dart", &main("1")),
                ("a.dart", &a(["yes", "no", "yes", "yes", "yes"])),
            ],
            Kept,
        ),
        (&[("main.dart", &main("Shape()"))], Kept),
        (&[("main.dart", &main("Derived()"))], Refused),
        (
            &[
                ("main.dart", &main("1")),
                ("a.dart", &a(["yes", "yes", "yes", "no", "yes"])),
            ],
            Kept,
        ),
        (&[("main.dart", &main("Derived()"))], Kept),
        (&[("main.dart", &main("Shape()"))], Refused),
    ]);
}

/// The JavaScript name of a function comes from constants of a library that does not
/// compile again, or that its caller does not import.
#[test]
fn interop_annotations_have_the_values_of_their_constants() {
    let names = |part: &str, whole: &str| {
        format!(
            "import 'dart:js_interop';\n\
             const part = '{part}';\n\
             const Object whole = {whole};\n\
             const tag = whole;\n"
        )
    };
    let a = "import 'dart:js_interop';\nimport 'names.dart';\n\
             @JS('one.$part') external int first();\n@tag external int second();\n";
    let main = |more: &str| {
        format!("import 'a.dart';\nvoid main() {{ print(first()); print(second()); }}\n{more}")
    };
    scenario(&[
        (
            &[
                ("main.dart", &main("int n() { return 1; }\n")),
                ("a.dart", a),
                ("names.dart", &names("two", "JS('three')")),
            ],
            Loaded,
        ),
        (&[("main.dart", &main("int n() { return 2; }\n"))], Kept),
        (&[("main.dart", &main("int m() { return 2; }\n"))], Kept),
        (&[("names.dart", &names("zwei", "JS('three')"))], Kept),
        (&[("names.dart", &names("zwei", "JS('drei')"))], Kept),
        (&[("main.dart", &main("int k() { return 3; }\n"))], Kept),
        // Without the annotation, `second` is an external function of nobody.
        (&[("names.dart", &names("zwei", "1"))], Refused),
        (&[("names.dart", &names("two", "JS('three')"))], Kept),
    ]);
}

/// An annotation that an extension type makes: the name comes from its constructor, which
/// is in a library that the caller does not import.
#[test]
fn an_interop_annotation_is_what_an_extension_type_is_made_of() {
    let marks = |name: &str| {
        format!(
            "import 'dart:js_interop';\n\
             extension type const Mark(JS value) {{\n\
             const Mark.fixed() : value = const JS('{name}'); }}\n"
        )
    };
    let a = |name: &str| {
        format!(
            "import 'dart:js_interop';\nimport 'marks.dart';\n\
             @Mark(JS('{name}')) external int first();\n\
             @Mark.fixed() external int second();\n"
        )
    };
    let main = |value: u32| {
        format!(
            "import 'a.dart';\nvoid main() {{ print(first()); print(second()); print({value}); }}\n"
        )
    };
    scenario(&[
        (
            &[
                ("main.dart", &main(1)),
                ("a.dart", &a("one")),
                ("marks.dart", &marks("two")),
            ],
            Loaded,
        ),
        (&[("main.dart", &main(2))], Kept),
        (&[("a.dart", &a("eins"))], Kept),
        (&[("marks.dart", &marks("zwei"))], Kept),
        (&[("main.dart", &main(3))], Kept),
    ]);
}

/// The `override` of an annotated member is the constant of its class.
#[test]
fn a_constant_of_the_class_hides_the_annotation_of_the_sdk() {
    let a = |annotation: &str| {
        format!(
            "import 'dart:js_interop';\n\
             @JS() @staticInterop class A {{ static const override = JS('length');\n\
             {annotation} external static int count(); }}\n"
        )
    };
    let main = "import 'a.dart';\nvoid main() { print(A.count()); }\n";
    scenario(&[
        (&[("main.dart", main), ("a.dart", &a("@override"))], Loaded),
        (&[("a.dart", &a(""))], Kept),
        (&[("a.dart", &a("@override"))], Kept),
    ]);
}

/// A constant that comes back to itself is refused or not by what was evaluated before it
/// (FE109): an edit of `main.dart` makes an error in `c.dart`, which did not change.
#[test]
fn a_cycle_is_judged_in_the_whole_program() {
    let r = |value: &str| {
        format!(
            "class B {{ final Object? y; const B(bool b) : y = b ? {value} : null; }}\n\
             const k = B(false);\n"
        )
    };
    let (cycle, line) = (r("k"), r("1"));
    let c = "import 'r.dart';\nObject u() => const B(true);\n";
    let main = |v: &str| {
        format!("import 'c.dart';\nimport 'r.dart';\nvoid main() {{ print({v}); print(u()); }}\n")
    };
    let (reads, skips) = (main("k"), main("1"));
    scenario(&[
        (
            &[("main.dart", &reads), ("c.dart", c), ("r.dart", &cycle)],
            Loaded,
        ),
        (&[("main.dart", &skips)], Refused),
        (&[("main.dart", &reads)], Kept),
        (&[("main.dart", &skips), ("r.dart", &line)], Kept),
        // The cycle is new, and the library that it refuses is not.
        (&[("r.dart", &cycle)], Refused),
        (&[("main.dart", &reads)], Kept),
    ]);
}

/// The default value that a `super.x` takes is in another library, and has a
/// private name and a type that only the body of that one gives.
#[test]
fn defaults_of_super_parameters_are_followed_across_libraries() {
    let a = |value: &str| {
        format!(
            "import 'c.dart';\n\
             const _own = {value};\n\
             class _Mark {{ const _Mark(); }}\n\
             class Base {{ final Object? x; final Object? y; final Object? z;\n\
             Base([this.x = _own, this.y = const _Mark(), this.z = shared]); }}\n"
        )
    };
    let b =
        "import 'a.dart';\nclass Middle extends Base { Middle([super.x, super.y, super.z]); }\n";
    let c = "const shared = 7;\n";
    let main = |v: &str| {
        format!(
            "import 'b.dart';\n\
             class Low extends Middle {{ Low([int? super.x, super.y, int? super.z]); }}\n\
             void main() {{ print(Low().x); print({v}); }}\n"
        )
    };
    scenario(&[
        (
            &[
                ("main.dart", &main("1")),
                ("a.dart", &a("5")),
                ("b.dart", b),
                ("c.dart", c),
            ],
            Loaded,
        ),
        (&[("main.dart", &main("2"))], Kept),
        // It is no longer an `int`.
        (&[("a.dart", &a("'text'"))], Kept),
        (&[("main.dart", &main("3"))], Kept),
        (&[("c.dart", "const shared = true;\n")], Kept),
        (&[("b.dart", &format!("{b}// Again.\n"))], Kept),
        (&[("main.dart", &main("4")), ("a.dart", &a("6"))], Kept),
    ]);
}

/// A constant made by a constructor that a mixin application forwards reads the
/// superclass, two libraries away.
#[test]
fn constants_of_forwarded_constructors_are_followed_across_libraries() {
    let a = "import 'c.dart';\n\
             class Base { final Object? x; const Base([this.x]) : assert(allowed);\n\
             const Base.named() : x = 1, assert(allowed); }\n";
    let b = "import 'a.dart';\nmixin M {}\nclass First = Base with M;\n\
             class Second = First with M;\ntypedef Alias = Second;\n";
    let c = |allowed: &str| format!("const allowed = {allowed};\n");
    for constant in [
        "Second(1)",
        "const Second(1)",
        "Second.named()",
        "const Second.named()",
        "p.First()",
        "const p.First.named()",
        "Alias()",
        "const Alias()",
        "const Alias.named()",
    ] {
        let main = |made: &str| {
            format!(
                "import 'b.dart';\nimport 'b.dart' as p;\nconst made = {made};\n\
                 void main() {{ print(made); print(Second); print(p.First); }}\n"
            )
        };
        scenario(&[
            // The failing value is there before the edit that reads it, which
            // compiles only `main.dart`.
            (
                &[
                    ("main.dart", &main("1")),
                    ("a.dart", a),
                    ("b.dart", b),
                    ("c.dart", &c("1 == 2")),
                ],
                Loaded,
            ),
            (&[("main.dart", &main(constant))], Refused),
            (&[("c.dart", &c("true"))], Kept),
            (&[("main.dart", &main("2"))], Kept),
            (&[("main.dart", &main(constant))], Kept),
        ]);
    }
}

/// A revision with more expressions than the last one: the types of the last ones
/// decide the code.
#[test]
fn a_longer_body_keeps_the_types_after_it() {
    let main = |body: &str| {
        format!(
            "void main() {{ {body} }}\nconst a = 1;\nconst int b = a;\nint last(int x) => x + b;\n"
        )
    };
    scenario(&[
        (&[("main.dart", &main("print(1);"))], Loaded),
        (&[("main.dart", &main("print(2);"))], Kept),
        (
            &[("main.dart", &main(&"print(last(1 + 2 + 3));".repeat(20)))],
            Kept,
        ),
        (&[("main.dart", &main(""))], Kept),
        (&[("main.dart", &main("print(last(b));"))], Kept),
    ]);
}

/// Members and top-level functions and variables come and go without a load.
#[test]
fn members_are_declared_again_in_the_kept_program() {
    let main = "import 'b.dart';\nimport 'a.dart' as p;\nexport 'a.dart' show top;\n\
        class Sub extends C { @override String name() => 'sub'; }\n\
        class Mock implements C { dynamic noSuchMethod(Invocation i) => 1; }\n\
        void main() { print(C().name()); print(Sub()); print(Mock()); print(p.top()); print(E.a); }\n";
    let b =
        "export 'a.dart' hide top;\nimport 'a.dart';\nint other() => top();\nC make() => C();\n";
    let a = |members: &str, top: &str| {
        format!(
            "int top() => 1;\n{top}\n\
             class C {{ int x = 1; {members} String name() => 'c'; }}\n\
             enum E {{ a, b; int get twice => 2; }}\n\
             mixin M {{ int m() => 1; }}\n\
             extension X on C {{ int ext() => x; }}\n\
             typedef F = int Function(C);\n\
             class D extends C with M {{ F? f; int d() => ext() + m(); }}\n"
        )
    };
    scenario(&[
        (
            &[("main.dart", main), ("b.dart", b), ("a.dart", &a("", ""))],
            Loaded,
        ),
        // Private ones: the classes under `C` in other libraries follow.
        (
            &[("a.dart", &a("final _f = 'a'; String _g(int x) => _f;", ""))],
            Kept,
        ),
        (
            &[("a.dart", &a("final _f = 2; int _g([int x = 3]) => _f;", ""))],
            Kept,
        ),
        (&[("b.dart", &b.replace("C()", "D()"))], Kept),
        // Public ones.
        (
            &[("a.dart", &a("int get y => x; set y(int v) { x = v; }", ""))],
            Kept,
        ),
        (
            &[(
                "a.dart",
                &a("static int count = 0; C(); C.named(this.x);", ""),
            )],
            Kept,
        ),
        (
            &[(
                "a.dart",
                &a(
                    "",
                    "final list = [1, 2];\nvoid helper<T>(T t) { print(t); }",
                ),
            )],
            Kept,
        ),
        (
            &[(
                "a.dart",
                &a("List<int> get l => list;", "final list = [1, 2];"),
            )],
            Kept,
        ),
        // An override of a dependent that no longer is one, and an error there.
        (
            &[(
                "a.dart",
                &a("", "").replace("String name() =>", "Object? name() =>"),
            )],
            Kept,
        ),
        (
            &[(
                "a.dart",
                &a("", "").replace("String name() => 'c'", "int name() => 1"),
            )],
            Refused,
        ),
        (
            &[(
                "a.dart",
                &a("", "")
                    .replace("int top()", "String top()")
                    .replace("=> 1;\n", "=> 'x';\n"),
            )],
            Refused,
        ),
        (&[("a.dart", &a("int z = 1;", ""))], Kept),
        // A name that hides a type of a dependent's headers or of `dart:core`.
        (&[("a.dart", &a("int z = 1;", "int Map() => 1;"))], Loaded),
        (&[("a.dart", &a("", ""))], Loaded),
        // A body after it all.
        (&[("a.dart", &a("", "").replace("'c'", "'d'"))], Kept),
        (&[("main.dart", &main.replace("'sub'", "'s'"))], Kept),
        // The same name twice, then once.
        (&[("a.dart", &a("", "int top() => 2;"))], Refused),
        (&[("a.dart", &a("", "int more() => 2;"))], Loaded),
    ]);
}

/// The omitted types of an override, the types of variables without one and the
/// constants of a library declared again.
#[test]
fn what_is_inferred_from_a_library_declared_again() {
    let a = |body: &str| {
        format!(
            "import 'c.dart';\nclass A {{ num f(num x) => x; {body} }}\nconst k = limit;\nvar v = A().f(1);\n"
        )
    };
    let b = "import 'a.dart';\nclass B extends A { f(x) => x; final got = v; }\nclass G<T extends A> { T? t; R r<R extends T>(R x) => x; }\n";
    let main = |x: &str| {
        format!(
            "import 'a.dart';\nimport 'b.dart';\nvoid main() {{ print(B().f(2)); print(G<B>()); const c = [k]; print(c); {x} }}\n"
        )
    };
    let c = "const limit = 3;\n";
    scenario(&[
        (
            &[
                ("main.dart", &main("")),
                ("a.dart", &a("")),
                ("b.dart", b),
                ("c.dart", c),
            ],
            Loaded,
        ),
        (&[("a.dart", &a("num g() => 2; int _h = 1;"))], Kept),
        (
            &[(
                "a.dart",
                &a("").replace("num x", "int x").replace("num f", "int f"),
            )],
            Kept,
        ),
        (&[("main.dart", &main("int n = B().f(1); print(n);"))], Kept),
        (&[("a.dart", &a(""))], Refused),
        (&[("main.dart", &main("num n = B().got; print(n);"))], Kept),
        (
            &[("b.dart", &b.replace("f(x) => x;", "f(x) => x; get g => 1;"))],
            Kept,
        ),
        (&[("a.dart", &a("List<String> get g => [];"))], Refused),
        (&[("a.dart", &a("int get g => 4;"))], Kept),
        (&[("c.dart", "const limit = 'a';\nint unused = 1;\n")], Kept),
    ]);
}

/// The storage of a private field depends on the classes of other libraries: a
/// mixin applied over a class that declares the name, a check that a supertype
/// asks for, a class that answers with a thrower. An edit of those classes writes
/// the library of the field again.
#[test]
fn classes_of_other_libraries_change_the_storage_of_private_fields() {
    let lib = |value: &str| {
        format!(
            "class Base {{ covariant num _x = {value}; void put(num v) {{ _x = v; }} num get x => _x; }}\nmixin Narrow {{ int _x = 2; }}\nmixin Again on Base {{ num _x = 5; }}\nmixin Getter {{ int get _x => 6; }}\nclass Other {{ num _x = 7; num get y => _x; }}\nabstract class Asks {{ int get _x; }}\n"
        )
    };
    let forwarder = "dynamic noSuchMethod(Invocation i) => 1;";
    let main = |class: &str| {
        format!("import 'a.dart';\n{class}\nvoid main() {{ print(K()); print(Base().x); }}\n")
    };
    let value = lib("1");
    let plain = main("class K extends Base {}");
    scenario(&[
        (&[("main.dart", &plain), ("a.dart", &value)], Loaded),
        (
            &[("main.dart", &main("class K extends Base with Narrow {}"))],
            Loaded,
        ),
        (&[("a.dart", &lib("3"))], Kept),
        (
            &[(
                "main.dart",
                &main("class K extends Base implements Asks {}"),
            )],
            Loaded,
        ),
        (&[("a.dart", &lib("4"))], Kept),
        (&[("main.dart", &plain)], Loaded),
        (
            &[("main.dart", &main("class K extends Base with Again {}"))],
            Loaded,
        ),
        (
            &[("main.dart", &main("class K extends Base with Getter {}"))],
            Loaded,
        ),
        (
            &[(
                "main.dart",
                &main("class K extends Base with Getter {}\nclass L extends Other with Getter {}"),
            )],
            Loaded,
        ),
        (
            &[(
                "main.dart",
                &main(&format!("class K implements Base {{ {forwarder} }}")),
            )],
            Loaded,
        ),
        (&[("main.dart", &plain)], Loaded),
    ]);
}

/// The warnings of a declaration (a deferred type that only the analyzer refuses)
/// and of a body are printed again only when their library is compiled again.
#[test]
fn the_warnings_are_those_of_the_libraries_compiled_again() {
    let p = Project::new();
    let output = p.dir.join("session");
    let main = "import 'a.dart';\nvoid main() { print(f(1)); }\n";
    let a = "import 'b.dart' deferred as p;\ntypedef T = p.B;\nint f(int x) { if (x == null) { return 1; } return x; }\n";
    let write = |name: &str, text: &str| std::fs::write(p.dir.join(name), text).unwrap();
    write("main.dart", main);
    write("a.dart", a);
    write("b.dart", "class B {}\n");
    let mut session = p.session(&output);
    let mut warnings = |name: &str, text: &str| {
        write(name, text);
        session.file_changed(&p.dir.join(name));
        let report = session.compile();
        let report = report.unwrap_or_else(|f| panic!("{:?}", f.errors));
        report.type_warnings
    };
    let all = warnings("main.dart", main);
    assert!(all >= 2, "{all}");
    assert_eq!(warnings("main.dart", &main.replace("f(1)", "f(2)")), 0);
    let edited = a.replace("return 1", "return 2");
    assert_eq!(warnings("a.dart", &edited), all);
    assert_eq!(warnings("main.dart", main), 0);
}

/// A file of a package by its `package:` URI and by its path is two libraries,
/// each in its module, and an edit of the file reaches both (FE66).
#[test]
fn an_edit_reaches_the_two_libraries_of_a_file() {
    let main = "import 'package:p/a.dart' as a;\nimport 'lib/a.dart' as b;\n\
                import 'lib/user.dart' as c;\n\
                void main() { print(a.f()); print(b.f()); print(c.g()); }\n";
    let files: &[(&str, &str)] = &[
        (
            ".dart_tool/package_config.json",
            r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
        ),
        ("main.dart", main),
        (
            "lib/a.dart",
            "class C {}\nint n = 0;\nString f() => 'text one';\n",
        ),
        ("lib/user.dart", "import 'a.dart';\nString g() => f();\n"),
    ];
    scenario(&[
        (files, Loaded),
        (
            &[(
                "lib/a.dart",
                "class C {}\nint n = 0;\nString f() => 'text two';\n",
            )],
            Kept,
        ),
        (
            &[(
                "lib/a.dart",
                "class C { int m() => 1; }\nint n = 0;\nString f() => 'third';\nString h() => f();\n",
            )],
            Kept,
        ),
        (
            &[(
                "lib/a.dart",
                "import 'user.dart';\nString f() => 'x';\nString h() => g();\n",
            )],
            Loaded,
        ),
    ]);

    let p = Project::new();
    for (name, text) in files {
        p.write(name, text);
    }
    let output = p.dir.join("out");
    let mut session = p.session(&output);
    let with = |files: Outcome, text: &str| -> Vec<String> {
        let files = files.unwrap().into_iter();
        files
            .filter(|(name, code)| name.ends_with(".js") && code.contains(text))
            .map(|(name, _)| name)
            .collect()
    };
    let modules = with(outcome(&mut session, &output).0, "text one");
    assert_eq!(modules.len(), 2, "{modules:?}");
    p.write(
        "lib/a.dart",
        "class C {}\nint n = 0;\nString f() => 'text two';\n",
    );
    session.file_changed(&p.dir.join("lib/a.dart"));
    let edited = outcome(&mut session, &output).0;
    assert!(with(edited.clone(), "text one").is_empty());
    assert_eq!(with(edited, "text two"), modules);
}
