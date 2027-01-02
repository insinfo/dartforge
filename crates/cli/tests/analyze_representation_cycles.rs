//! Extension types whose representation depends on itself (FE144): the
//! outline gives each of them the `InvalidType` as its representation, as the
//! analyzer does, so `analyze` ends on a `switch` over one of them, also with
//! a cycle that makes the type grow (`G<T>(G<List<T>> g)`). The codes are
//! those of `dart analyze` 3.6.2 and 3.14.5 on the same programs.
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Two extension types, each the representation of the other, and a
/// `switch` statement over one.
const TWO: &str = "extension type A(B b) {}\n\nextension type B(A a) {}\n\nint f(A x) {\n  switch (x) {\n    case _:\n      return 1;\n  }\n}\n\nvoid main() {}\n";
/// A representation of its own nullable type, and a `switch` expression.
const SELF: &str =
    "extension type A(A? a) {}\n\nint f(A x) => switch (x) { A() => 1 };\n\nvoid main() {}\n";
/// A cycle through a type argument that grows at each step, and a `switch`
/// statement over `bool` values: the erasure is the `InvalidType`, so the
/// `switch` is not exhaustive.
const GROWING: &str = "extension type G<T>(G<List<T>> g) {}\n\nint f(G<bool> x) {\n  switch (x) {\n    case true:\n      return 1;\n    case false:\n      return 2;\n  }\n}\n\nvoid main() {}\n";
/// The cycle with a constructor call, a type test and a read of the
/// representation.
const USES: &str = "extension type A(B b) {}\n\nextension type B(A a) {}\n\nA make(B b) => A(b);\n\nbool test(Object o) => o is A;\n\nObject? read(A a) => a.b;\n\nvoid main() {}\n";

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(source: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/analyze-representation-cycles-tests")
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
        std::fs::write(
            root.join("sdk/core/core.dart"),
            "class Object {} class bool {} class num {} class int extends num {} class double extends num {} class Null {} class String {} abstract class Function {} abstract class Iterable<E> {} abstract class List<E> implements Iterable<E> {}\n",
        )
        .unwrap();
        std::fs::write(
            root.join("pubspec.yaml"),
            "name: representation_cycles_fixture\nenvironment:\n  sdk: ^3.6.0\n",
        )
        .unwrap();
        std::fs::write(root.join("main.dart"), source).unwrap();
        Self { root }
    }

    /// `dartforge analyze`, which must end within a minute.
    fn analyze(&self, all: bool) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge"));
        command
            .args(["analyze", "--format=json", "--sdk-path"])
            .arg(self.root.join("sdk"));
        if all {
            command.arg("--all");
        }
        let mut child = command
            .arg(self.root.join("main.dart"))
            .env("TMPDIR", &self.root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if child.try_wait().unwrap().is_some() {
                return child.wait_with_output().unwrap();
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("analyze did not end within a minute");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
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

const CYCLE: &str = "extension_type_representation_depends_on_itself";

#[test]
fn representation_cycles_end_with_the_cycle_error() {
    for (name, source, want) in [
        ("two types", TWO, vec![CYCLE, CYCLE]),
        ("own nullable type", SELF, vec![CYCLE]),
        (
            "growing type",
            GROWING,
            vec!["body_might_complete_normally", CYCLE],
        ),
        ("uses", USES, vec![CYCLE, CYCLE]),
    ] {
        let f = Fixture::new(source);
        for all in [false, true] {
            let output = f.analyze(all);
            assert_eq!(output.status.code(), Some(3), "{name}, all={all}");
            assert_eq!(codes(&output), want, "{name}, all={all}");
        }
    }
}
