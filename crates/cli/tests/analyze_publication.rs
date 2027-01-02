//! Default publication preserves verified assignment errors and existing ignores.
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture {
    root: PathBuf,
}
impl Fixture {
    fn new(source: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/analyze-publication-tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
        std::fs::create_dir_all(root.join("sdk/core")).unwrap();
        std::fs::write(
            root.join("sdk/libraries.json"),
            r#"{"dartdevc":{"libraries":{"core":{"uri":"core/core.dart","patches":[]}}}}"#,
        )
        .unwrap();
        std::fs::write(root.join("sdk/core/core.dart"),"class Object {} class bool {} class num {} class int extends num {} class double extends num {} class Null {} class String {}\n").unwrap();
        std::fs::write(
            root.join("pubspec.yaml"),
            "name: publication_fixture\nenvironment:\n  sdk: ^3.6.0\n",
        )
        .unwrap();
        std::fs::write(root.join("main.dart"), source).unwrap();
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
fn report(output: &Output) -> serde_json::Value {
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
#[test]
fn default_reports_invalid_assignment_with_same_exit_and_json_as_all() {
    let source =
        "void main() { int value = 'wrong'; consume(value); }\nvoid consume(Object? value) {}\n";
    let f = Fixture::new(source);
    let default = f.analyze(false);
    let all = f.analyze(true);
    assert_eq!(all.status.code(), Some(3));
    assert_eq!(default.status.code(), Some(3));
    let default = report(&default);
    assert_eq!(default, report(&all));
    let diagnostics = default["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1);
    let d = &diagnostics[0];
    assert_eq!(d["code"], "invalid_assignment");
    assert_eq!(d["severity"], "ERROR");
    assert_eq!(
        d["problemMessage"],
        "A value of type 'String' can't be assigned to a variable of type 'int'."
    );
    assert_eq!(
        d["location"]["range"]["start"]["offset"],
        source.find("'wrong'").unwrap()
    );
    assert_eq!(
        d["location"]["range"]["end"]["offset"],
        source.find("'wrong'").unwrap() + 7
    );
}
#[test]
fn valid_assignments_are_not_published_as_errors() {
    let f = Fixture::new(
        "void main() { int count = 1; double amount = 1; Object value = 'ok'; consume(count); consume(amount); consume(value); }\nvoid consume(Object? value) {}\n",
    );
    for all in [false, true] {
        let output = f.analyze(all);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(report(&output)["diagnostics"], serde_json::json!([]));
    }
}
#[test]
fn newly_published_assignment_respects_comment_and_option_ignores() {
    for comment in [true, false] {
        let f = Fixture::new(if comment {
            "void main() {\n// ignore: invalid_assignment\nint value = 'wrong'; consume(value);\n}\nvoid consume(Object? value) {}\n"
        } else {
            "void main() { int value = 'wrong'; consume(value); }\nvoid consume(Object? value) {}\n"
        });
        if !comment {
            std::fs::write(
                f.root.join("analysis_options.yaml"),
                "analyzer:\n  errors:\n    invalid_assignment: ignore\n",
            )
            .unwrap();
        }
        for all in [false, true] {
            let output = f.analyze(all);
            assert_eq!(output.status.code(), Some(0));
            assert_eq!(report(&output)["diagnostics"], serde_json::json!([]));
        }
    }
}

/// A member that an extension type declares has no constant value, also when the
/// type that it implements has one of the same name (FE82).
#[test]
fn a_member_of_an_extension_type_in_a_constant_is_reported() {
    let fixture = Fixture::new(
        "extension type const E(int i) {\n  E operator -(E o) => o;\n  E get next => this;\n}\n\
         const a = E(1) - E(2);\nconst b = E(1).next;\nconst c = E(1);\n",
    );
    let found = report(&fixture.analyze(false));
    let found: Vec<(&str, u64)> = (found["diagnostics"].as_array().unwrap().iter())
        .map(|d| {
            let line = &d["location"]["range"]["start"]["line"];
            (d["code"].as_str().unwrap(), line.as_u64().unwrap())
        })
        .collect();
    assert_eq!(
        found,
        [
            ("const_eval_extension_type_method", 5),
            ("const_eval_extension_type_method", 6),
        ]
    );
}

/// The `1` of `++` and `--` is a literal in the context of the operator's
/// parameter, as for the compilers and the analyzer of 3.14.5 (FE83).
#[test]
fn an_increment_with_an_operator_that_takes_a_double_is_accepted() {
    let fixture = Fixture::new(
        "class A {\n  A operator +(double o) => this;\n  A operator -(String o) => this;\n}\n\
         extension type E(int i) {\n  E operator +(double? o) => this;\n}\n\
         class G<T> {\n  G<T> operator +(T o) => this;\n}\n\
         void f(A a, E e, G<double> g, G<String> s) {\n  a++;\n  ++a;\n  e++;\n  g++;\n  s++;\n  a--;\n}\n",
    );
    let found = report(&fixture.analyze(false));
    let found: Vec<(&str, u64)> = (found["diagnostics"].as_array().unwrap().iter())
        .map(|d| {
            let line = &d["location"]["range"]["start"]["line"];
            (d["code"].as_str().unwrap(), line.as_u64().unwrap())
        })
        .collect();
    assert_eq!(
        found,
        [
            ("argument_type_not_assignable", 16),
            ("argument_type_not_assignable", 17),
        ]
    );
}

#[test]
fn cannot_ignore_keeps_the_published_assignment_error() {
    let f = Fixture::new(
        "void main() {\n// ignore: invalid_assignment\nint value = 'wrong'; consume(value);\n}\nvoid consume(Object? value) {}\n",
    );
    std::fs::write(
        f.root.join("analysis_options.yaml"),
        "analyzer:\n  cannot-ignore:\n    - invalid_assignment\n",
    )
    .unwrap();
    for all in [false, true] {
        let output = f.analyze(all);
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(
            report(&output)["diagnostics"][0]["code"],
            "invalid_assignment"
        );
    }
}

/// The errors of a `part` that belongs to another library, as `dart analyze` 3.6.2 and
/// 3.14.5 give them (FE81).
#[test]
fn a_part_of_another_library_is_reported() {
    let named = Fixture::new("library one;\npart 'a.dart';\npart 'b.dart';\npart 'b.dart';\n");
    std::fs::write(named.root.join("a.dart"), "part of two;\n").unwrap();
    std::fs::write(named.root.join("b.dart"), "part of 'main.dart';\n").unwrap();
    let unnamed = Fixture::new("part 'a.dart';\npart 'b.dart';\n");
    std::fs::write(unnamed.root.join("a.dart"), "part of two;\n").unwrap();
    std::fs::write(unnamed.root.join("b.dart"), "part of 'other.dart';\n").unwrap();
    for (fixture, expected) in [
        (
            named,
            [("part_of_different_library", 2), ("duplicate_part", 4)],
        ),
        (
            unnamed,
            [
                ("part_of_unnamed_library", 1),
                ("part_of_different_library", 2),
            ],
        ),
    ] {
        let found = report(&fixture.analyze(false));
        let found: Vec<(&str, u64)> = (found["diagnostics"].as_array().unwrap().iter())
            .map(|d| {
                let line = &d["location"]["range"]["start"]["line"];
                (d["code"].as_str().unwrap(), line.as_u64().unwrap())
            })
            .collect();
        assert_eq!(found, expected);
    }
}

/// The names that only a file of another library declares are not found, as with `dart
/// analyze` 3.6.2 and 3.14.5; those of a part of this library are (FE81).
#[test]
fn names_of_a_part_of_another_library_are_not_found() {
    let f = Fixture::new(
        "part 'a.dart';\npart 'b.dart';\npart 'c.dart';\nvar x = a;\nvar y = b;\nvar z = c;\n",
    );
    std::fs::write(f.root.join("a.dart"), "part of 'other.dart';\nint a = 1;\n").unwrap();
    std::fs::write(f.root.join("b.dart"), "part of 'main.dart';\nint b = 1;\n").unwrap();
    std::fs::write(f.root.join("c.dart"), "int c = 1;\n").unwrap();
    let found = report(&f.analyze(false));
    let found: Vec<(&str, u64)> = (found["diagnostics"].as_array().unwrap().iter())
        .map(|d| {
            let line = &d["location"]["range"]["start"]["line"];
            (d["code"].as_str().unwrap(), line.as_u64().unwrap())
        })
        .collect();
    assert_eq!(
        found,
        [
            ("part_of_different_library", 1),
            ("part_of_non_part", 3),
            ("undefined_identifier", 4),
            ("undefined_identifier", 6),
        ]
    );
}

/// A rule whose name has capitals takes `errors:` and the `ignore` comments in any
/// case, and is printed in lower case with its page, as with `dart analyze` 3.6.2;
/// with 3.14.5 it is also enabled in any case, and its page has no capitals (FE145).
#[test]
fn a_lint_rule_with_capitals_is_read_and_printed_as_in_each_sdk() {
    for (sdk, rule, page) in [
        (
            "3.6.2",
            "no_runtimeType_toString",
            "no_runtimeType_toString",
        ),
        (
            "3.14.5",
            "No_RuntimeType_ToString",
            "no_runtimetype_tostring",
        ),
    ] {
        let f = Fixture::new(
            "class A {\n  String toString() => '$runtimeType';\n\
             \x20 // ignore: no_runtimeType_toString\n  String get a => '$runtimeType';\n\
             \x20 String get b => '$runtimeType'; // ignore: NO_RUNTIMETYPE_TOSTRING\n}\n",
        );
        std::fs::write(f.root.join("version"), sdk).unwrap();
        std::fs::write(
            f.root.join("sdk/core/core.dart"),
            "class Object {\n  Type get runtimeType => throw this;\n  String toString() => '';\n}\n\
             class bool {} class num {} class int extends num {} class double extends num {}\n\
             class Null {} class String {} class Type {}\n",
        )
        .unwrap();
        std::fs::write(
            f.root.join("analysis_options.yaml"),
            format!(
                "analyzer:\n  errors:\n    No_RuntimeType_toString: warning\n\
                 linter:\n  rules:\n    - {rule}\n"
            ),
        )
        .unwrap();
        let output = f.analyze(false);
        assert_eq!(output.status.code(), Some(2), "{sdk}");
        let found = report(&output);
        let found = found["diagnostics"].as_array().unwrap();
        assert_eq!(found.len(), 1, "{sdk} {found:?}");
        let d = &found[0];
        assert_eq!(d["code"], "no_runtimetype_tostring", "{sdk}");
        assert_eq!(d["severity"], "WARNING", "{sdk}");
        assert_eq!(d["location"]["range"]["start"]["line"], 2, "{sdk}");
        let page = format!("https://dart.dev/lints/{page}");
        assert_eq!(d["documentation"], page.as_str(), "{sdk}");
    }
}
