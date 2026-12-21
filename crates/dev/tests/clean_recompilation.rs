//! Invariant of the resident session: the output of an incremental
//! recompilation is **byte for byte** equal to that of a clean compilation
//! of the same final source.
//!
//! The session keeps the `Interner` across edits, so the names the edits
//! bring are interned in the order they arrive — not in source order, as in
//! a compilation from scratch. Any walk ordered by `SymbolId` (or by another
//! id that depends on arrival order) that reaches the emitted text makes the
//! two outputs diverge. The edits below intern the constructor names in the
//! **reverse** order of the final declaration (`gamma`, then `beta`, then
//! `alpha`), which is what exposed the iteration over
//! `ClassElement::constructors` (a `BTreeMap<SymbolId, _>`) in the tearoffs
//! and in the forwarding constructors of mixin applications. Named fields of
//! function types and records, private members and `noSuchMethod`
//! forwarders also arrive with their names interned in a swapped order.

use dartforge_dev::Session;
use dartforge_elements::sdk::LanguageOptions;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Simulated SDK: `dart:core` with the minimum to type the test project.
fn simulated_sdk(dir: &Path) -> PathBuf {
    let lib = dir.join("sdk/lib");
    std::fs::create_dir_all(lib.join("core")).unwrap();
    std::fs::write(
        lib.join("libraries.json"),
        r#"{"dartdevc":{"libraries":{"core":{"uri":"core/core.dart","patches":[]}}}}"#,
    )
    .unwrap();
    std::fs::write(
        lib.join("core/core.dart"),
        r#"
        library dart.core;
        class Object { const Object(); String toString() => ""; }
        class num extends Object {}
        class int extends num { int operator +(int o) => this; }
        class double extends num {}
        class String extends Object {
          external const factory String.fromEnvironment(String name, {String defaultValue = ""});
          int get length => 0;
        }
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
        "#,
    )
    .unwrap();
    lib
}

/// The three revisions of the project. The final one declares `alpha`,
/// `beta`, `gamma` in that order; the earlier ones bring the names in reverse
/// order.
const SUPPORT: [&str; 3] = [
    "int uses() => 1;\nvoid names({int bravo = 0, int alpha = 0}) {}\nint _zulu = 0;\nint _yankee = 0;\n",
    "int omega() => 3;\nint uses() => omega();\n",
    "int delta() => 4;\nint omega() => 3;\nint uses() => omega() + delta();\n",
];

const MAIN: [&str; 3] = [
    r#"import 'support.dart';
mixin Mark {}
class Base { final int v; Base.gamma(this.v); }
class Child extends Base with Mark { Child.gamma(int v) : super.gamma(v); }
class Point { final int x; Point.gamma(this.x); }
void main() {
  print(Point.gamma(1).x);
  print(Child.gamma(2).v);
  print(uses());
}
"#,
    r#"import 'support.dart';
mixin Mark {}
class Base { final int v; Base.beta(this.v); Base.gamma(this.v); }
class Child extends Base with Mark { Child.beta(int v) : super.beta(v); Child.gamma(int v) : super.gamma(v); }
class Point { final int x; Point.beta(this.x); Point.gamma(this.x); }
void main() {
  print(Point.beta(1).x);
  print(Child.gamma(2).v);
  print(uses());
}
"#,
    r#"import 'support.dart';
mixin Mark {}
class Base { final int v; Base.alpha(this.v); Base.beta(this.v); Base.gamma(this.v); }
class Child extends Base with Mark {
  Child.alpha(int v) : super.alpha(v);
  Child.beta(int v) : super.beta(v);
  Child.gamma(int v) : super.gamma(v);
}
class Point { final int x; Point.alpha(this.x); Point.beta(this.x); Point.gamma(this.x); }
typedef Signature = int Function({int alpha, int bravo});
abstract class Service { int invoke({int alpha, int bravo}); int get yankee; }
class Fake implements Service {
  int _yankee = 1;
  int _zulu = 2;
  @override
  dynamic noSuchMethod(Invocation i) => _yankee + _zulu;
}
({int alpha, int bravo}) pair() => (alpha: 1, bravo: 2);
void main() {
  Signature? g;
  print(g);
  print(pair());
  final Service s = Fake();
  print(s.invoke(bravo: 1));
  print(s.yankee);
  final f = Point.alpha;
  print(f(1).x);
  print(Point.beta(2).x);
  print(Child.gamma(3).v);
  print(uses());
}
"#,
];

/// All the files of an output directory (relative path → bytes).
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn collect(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                collect(root, &p, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    collect(root, root, &mut out);
    out
}

#[test]
fn incremental_recompilation_equals_clean_compilation() {
    let tmp = tempfile::tempdir().unwrap();
    let sdk = simulated_sdk(tmp.path());
    let proj = tmp.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();
    let support = proj.join("support.dart");
    let main = proj.join("main.dart");

    // A long session: three revisions, each new name interned when it arrives.
    let session_output = tmp.path().join("js_session");
    std::fs::write(&support, SUPPORT[0]).unwrap();
    std::fs::write(&main, MAIN[0]).unwrap();
    let mut session = Session::new(&main, Some(&sdk), None, &session_output).expect("session");
    session.compile().expect("first compilation");
    for i in 1..3 {
        std::fs::write(&support, SUPPORT[i]).unwrap();
        std::fs::write(&main, MAIN[i]).unwrap();
        session.file_changed(&support);
        session.file_changed(&main);
        let r = session.compile().expect("recompilation");
        assert!(!r.first);
    }

    // A clean compilation of the same final source, with a new name arena.
    let clean_output = tmp.path().join("js_clean");
    let mut clean = Session::new(&main, Some(&sdk), None, &clean_output).expect("clean session");
    clean.compile().expect("clean compilation");

    let a = files(&session_output);
    let b = files(&clean_output);
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "different sets of files"
    );
    for (path, clean_bytes) in &b {
        let incremental = &a[path];
        if incremental != clean_bytes {
            let (ti, tc) = (
                String::from_utf8_lossy(incremental),
                String::from_utf8_lossy(clean_bytes),
            );
            let line = ti
                .lines()
                .zip(tc.lines())
                .position(|(x, y)| x != y)
                .unwrap_or(0);
            panic!(
                "{path}: the incremental recompilation diverges from the clean compilation at line {}:\n  incremental: {}\n  clean:       {}",
                line + 1,
                ti.lines().nth(line).unwrap_or("<end>"),
                tc.lines().nth(line).unwrap_or("<end>")
            );
        }
    }

    // The test only holds if the final text has the constructors in source order.
    let module = b
        .iter()
        .find(|(c, _)| c.ends_with("main.js"))
        .map(|(_, t)| String::from_utf8_lossy(t).into_owned())
        .expect("main module");
    let pos = |s: &str| {
        module
            .find(s)
            .unwrap_or_else(|| panic!("`{s}` missing from the module"))
    };
    assert!(
        pos("_#alpha#tearOff") < pos("_#beta#tearOff")
            && pos("_#beta#tearOff") < pos("_#gamma#tearOff"),
        "tearoffs out of declaration order"
    );
}

#[test]
fn rejected_revisions_preserve_output_and_fail_again_until_fixed() {
    let tmp = tempfile::tempdir().unwrap();
    let sdk = simulated_sdk(tmp.path());
    let main = tmp.path().join("main.dart");
    let output = tmp.path().join("incremental");
    std::fs::write(
        &main,
        "void main() { final int value = 42; print(value); }\n",
    )
    .unwrap();
    let mut session = Session::new(&main, Some(&sdk), None, &output).unwrap();
    session.compile().unwrap();
    let last_good = files(&output);
    assert!(!last_good.is_empty());

    std::fs::write(&main, "void main() { final int value; print(value); }\n").unwrap();
    session.file_changed(&main);
    let first_error = session
        .compile()
        .expect_err("unassigned final must reject the revision")
        .to_string();
    assert!(first_error.contains("compilation error"), "{first_error}");
    assert!(
        files(&output) == last_good,
        "rejected revision changed output"
    );
    let retry_error = session
        .compile()
        .expect_err("retrying unchanged invalid source must still fail")
        .to_string();
    assert!(retry_error.contains("compilation error"), "{retry_error}");
    assert!(
        files(&output) == last_good,
        "rejected revision changed output"
    );

    std::fs::write(
        &main,
        "void main() { final int value = 43; print(value); }\n",
    )
    .unwrap();
    session.file_changed(&main);
    session.compile().expect("fixed revision");
    let clean_output = tmp.path().join("clean");
    let mut clean = Session::new(&main, Some(&sdk), None, &clean_output).unwrap();
    clean.compile().unwrap();
    assert!(
        files(&output) == files(&clean_output),
        "recovered output differs from clean compilation"
    );
    assert!(
        files(&output) != last_good,
        "fixed revision did not change output"
    );
}

/// A project of two libraries, for the sessions below.
struct Project {
    _tmp: tempfile::TempDir,
    sdk: PathBuf,
    main: PathBuf,
    other: PathBuf,
    output: PathBuf,
}

const GOOD_MAIN: &str = "import 'other.dart';\nvoid main() { print(other()); }\n";
const GOOD_OTHER: &str = "int other() => 1;\n";

impl Project {
    fn new() -> Project {
        let tmp = tempfile::tempdir().unwrap();
        // Errors carry the canonical path of their file.
        let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
        let p = Project {
            sdk: simulated_sdk(&dir),
            main: dir.join("main.dart"),
            other: dir.join("other.dart"),
            output: dir.join("out"),
            _tmp: tmp,
        };
        std::fs::write(&p.main, GOOD_MAIN).unwrap();
        std::fs::write(&p.other, GOOD_OTHER).unwrap();
        p
    }

    fn session(&self, output: &Path) -> Session {
        Session::new(&self.main, Some(&self.sdk), None, output).unwrap()
    }

    /// Writes `text` and tells the session.
    fn edit(&self, session: &mut Session, file: &Path, text: &str) {
        std::fs::write(file, text).unwrap();
        session.file_changed(file);
    }

    /// The output of the session is what a clean compilation writes.
    fn equals_clean(&self) -> bool {
        let clean = self.output.with_file_name("clean");
        std::fs::remove_dir_all(&clean).ok();
        self.session(&clean).compile().unwrap();
        files(&self.output) == files(&clean)
    }
}

/// `file name:line:column code` of each error.
fn places(failure: &dartforge_dev::Failure) -> Vec<String> {
    failure
        .errors
        .iter()
        .map(|e| {
            let name = Path::new(&e.file).file_name().unwrap().to_string_lossy();
            format!("{name}:{}:{} {}", e.line, e.column, e.code.unwrap_or("-"))
        })
        .collect()
}

#[test]
fn type_errors_refuse_the_revision_and_all_of_them_are_reported() {
    let p = Project::new();
    let mut session = p.session(&p.output);
    session.compile().unwrap();
    let last_good = files(&p.output);

    p.edit(
        &mut session,
        &p.main,
        "import 'other.dart';\nvoid main() {\n  int value = 'text';\n  print(value);\n  print(missing);\n}\n",
    );
    p.edit(
        &mut session,
        &p.other,
        "int other() => 1;\nString text() => 2;\n",
    );
    let failure = session.compile().expect_err("type errors");
    let mut found = places(&failure);
    found.sort();
    assert_eq!(
        found,
        [
            "main.dart:3:15 invalid_assignment",
            "main.dart:5:9 undefined_identifier",
            "other.dart:2:18 return_of_invalid_type",
        ]
    );
    let text = failure.to_string();
    let first = format!("{}:3:15: Error: ", p.main.display());
    assert!(text.contains(&first), "{text}");
    assert!(
        text.contains("\n  int value = 'text';\n              ^\n"),
        "{text}"
    );
    assert!(
        files(&p.output) == last_good,
        "a refused revision was written"
    );

    // Fixing one file leaves the errors of the other.
    p.edit(&mut session, &p.main, GOOD_MAIN);
    let failure = session
        .compile()
        .expect_err("the other file is still wrong");
    assert_eq!(places(&failure), ["other.dart:2:18 return_of_invalid_type"]);

    // The fix costs an edit, not a whole compilation, and the output is the
    // clean one.
    p.edit(
        &mut session,
        &p.other,
        "int other() => 3;\nString text() => 'a';\n",
    );
    let report = session.compile().expect("fixed");
    assert_ne!(report.reemitted_libraries, usize::MAX);
    assert!(p.equals_clean());
}

#[test]
fn a_broken_file_is_read_again_until_it_is_fixed() {
    let p = Project::new();
    let mut session = p.session(&p.output);
    session.compile().unwrap();

    p.edit(&mut session, &p.other, "int other() => ;\n");
    let failure = session.compile().expect_err("syntax error");
    assert!(places(&failure)[0].starts_with("other.dart:1:16"));
    // Neither a retry nor an edit elsewhere may use the broken unit.
    session.compile().expect_err("retry");
    p.edit(
        &mut session,
        &p.main,
        &GOOD_MAIN.replace("main()", "main( )"),
    );
    let failure = session.compile().expect_err("edit elsewhere");
    assert!(places(&failure)[0].starts_with("other.dart:1:16"));
    p.edit(&mut session, &p.other, "int other() => 2;\n");
    session.compile().expect("fixed");
    assert!(p.equals_clean());
}

#[test]
fn a_missing_import_is_placed_and_watched() {
    let p = Project::new();
    let mut session = p.session(&p.output);
    session.compile().unwrap();

    p.edit(
        &mut session,
        &p.main,
        "import 'other.dart';\nimport 'late.dart';\nvoid main() { print(other()); }\n",
    );
    let failure = session.compile().expect_err("missing file");
    assert_eq!(places(&failure), ["main.dart:2:8 -"]);
    assert!(session.changes().is_empty(), "nothing changed since");
    let late = p.main.with_file_name("late.dart");
    std::fs::write(&late, "int late_() => 1;\n").unwrap();
    let changes = session.changes();
    assert_eq!(changes, [late.as_path()]);
    changes.iter().for_each(|f| session.file_changed(f));
    session.compile().expect("the file exists now");

    // A library that leaves the program takes its module with it.
    p.edit(&mut session, &p.main, GOOD_MAIN);
    let report = session.compile().unwrap();
    assert_eq!(report.removed_modules, ["late.js"]);
    assert!(p.equals_clean());
}

#[test]
fn the_protocol_answers_each_request_on_one_line() {
    let p = Project::new();
    let mut session = p.session(&p.output);
    let ask = |session: &mut Session, requests: &str| -> Vec<serde_json::Value> {
        let mut out = Vec::new();
        dartforge_dev::protocol::serve(session, requests.as_bytes(), &mut out).unwrap();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    };
    let answers = ask(
        &mut session,
        "{\"t\":\"compile\",\"id\":1}\n\nnonsense\n{\"t\":\"compile\",\"id\":2,\"changed\":[]}\n",
    );
    assert_eq!(answers[0]["t"], "hello");
    assert_eq!(answers[0]["protocol"], "dfdev/1");
    assert_eq!(answers[0]["features"], serde_json::json!([]));
    assert_eq!(answers[1]["id"], 1);
    assert_eq!(answers[1]["success"], true);
    assert_eq!(
        answers[1]["changed"],
        serde_json::json!(["main.js", "other.js", "preambulo.js"])
    );
    assert_eq!(answers[2]["t"], "error");
    assert_eq!(answers[3]["changed"], serde_json::json!([]));
    assert_eq!(answers.len(), 4);
    let answers = ask(
        &mut session,
        "{\"t\":\"compile\",\"id\":5,\"warnings\":true}\n",
    );
    assert_eq!(answers[1]["success"], true);
    assert!(answers[1].get("warnings").is_none(), "no warnings feature");

    std::fs::write(&p.other, "int other() => 'a';\n").unwrap();
    let other = serde_json::json!({"t": "compile", "id": 3, "changed": [&p.other]}).to_string();
    let answers = ask(&mut session, &other);
    assert_eq!(answers[1]["success"], false);
    let d = &answers[1]["diagnostics"][0];
    assert_eq!(d["file"], p.other.to_string_lossy().as_ref());
    assert_eq!((&d["line"], &d["column"]), (&1.into(), &16.into()));
    assert_eq!(d["code"], "return_of_invalid_type");

    std::fs::write(&p.other, "int other() => 5;\n").unwrap();
    let answers = ask(
        &mut session,
        &format!("{other}\n{{\"t\":\"end\"}}\n{other}\n"),
    );
    assert_eq!(answers.len(), 3, "nothing after the end");
    assert_eq!(answers[2]["t"], "end");
    assert_eq!(answers[1]["changed"], serde_json::json!(["other.js"]));
    assert!(p.equals_clean());
}

#[test]
fn failed_output_write_is_retried_without_another_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let sdk = simulated_sdk(tmp.path());
    let main = tmp.path().join("main.dart");
    let output = tmp.path().join("incremental");
    std::fs::write(&main, "void main() { print(1); }\n").unwrap();
    let mut session = Session::new(&main, Some(&sdk), None, &output).unwrap();
    session.compile().unwrap();
    let blocked = output.join("main.js");
    assert!(blocked.is_file());
    std::fs::remove_file(&blocked).unwrap();
    std::fs::create_dir(&blocked).unwrap();
    std::fs::write(&main, "void main() { print(2); }\n").unwrap();
    session.file_changed(&main);
    assert!(
        session.compile().is_err(),
        "directory must block the module write"
    );
    std::fs::remove_dir(&blocked).unwrap();
    session
        .compile()
        .expect("retry after removing the I/O obstruction");
    let clean_output = tmp.path().join("clean");
    let mut clean = Session::new(&main, Some(&sdk), None, &clean_output).unwrap();
    clean.compile().unwrap();
    assert!(
        files(&output) == files(&clean_output),
        "recovered output differs from clean compilation"
    );
}

#[test]
fn definitions_reach_every_revision_of_the_session() {
    let tmp = tempfile::tempdir().unwrap();
    let sdk = simulated_sdk(tmp.path());
    let main = tmp.path().join("main.dart");
    let output = tmp.path().join("defines");
    let source = |n: i32| {
        format!("void main() {{ print(const String.fromEnvironment('flavor')); print({n}); }}\n")
    };
    std::fs::write(&main, source(1)).unwrap();
    let language = LanguageOptions {
        defines: vec!["flavor=strawberry".into()],
        ..LanguageOptions::default()
    };
    let mut session = Session::with_language(&main, Some(&sdk), None, &output, &language).unwrap();
    for n in [1, 2] {
        std::fs::write(&main, source(n)).unwrap();
        session.file_changed(&main);
        session.compile().unwrap();
        let js = std::fs::read_to_string(output.join("main.js")).unwrap();
        assert!(js.contains("strawberry"), "revision {n}: {js}");
        assert!(js.contains(&format!("print({n})")), "revision {n}: {js}");
    }
}
