//! Class cycles with super parameters (FE111): `analyze` ends and reports the
//! cycle, with or without a default value and with a mixin application in
//! the cycle. The walks over super parameters, mixin applications and
//! supertypes carry visited sets, so a cycle in a program with errors ends
//! them; the codes are those of `dart analyze` 3.14.5 on the same programs.
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Two classes, named super parameters, one with a default value.
const TWO: &str = "class A extends B {\n  A({super.x});\n}\n\nclass B extends A {\n  B({super.x = 1});\n}\n\nvoid main() {\n  A();\n}\n";
/// Three classes, optional positional super parameters, one with a default.
const THREE: &str = "class A extends C {\n  A([super.x]);\n}\n\nclass B extends A {\n  B([super.x = 2]);\n}\n\nclass C extends B {\n  C([super.x]);\n}\n\nvoid main() {\n  B();\n}\n";
/// A mixin application in the cycle, and a class outside it that applies the
/// same mixin over a class of the cycle.
const MIXIN: &str = "mixin M {\n  int get m => 1;\n}\n\nclass A extends B with M {\n  A({super.x});\n}\n\nclass B extends A {\n  B({super.x = 3});\n}\n\nclass C extends B with M {\n  C({super.x});\n}\n\nvoid main() {\n  C();\n}\n";
/// Required positional super parameters, without default values.
const REQUIRED: &str = "class A extends B {\n  A(super.x);\n}\n\nclass B extends A {\n  B(super.x);\n}\n\nvoid main() {\n  A(1);\n}\n";

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(source: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/analyze-inheritance-cycles-tests")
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
            "class Object {} class bool {} class num {} class int extends num {} class double extends num {} class Null {} class String {}\n",
        )
        .unwrap();
        std::fs::write(
            root.join("pubspec.yaml"),
            "name: cycles_fixture\nenvironment:\n  sdk: ^3.6.0\n",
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

/// `n` times the cycle and `n` times the super parameter without a
/// parameter to pass to (the superclass of a class in a cycle is `Object`).
fn expected(n: usize, kind: &str) -> Vec<String> {
    let mut v = Vec::new();
    for _ in 0..n {
        v.push("recursive_interface_inheritance".to_string());
        v.push(format!("super_formal_parameter_without_associated_{kind}"));
    }
    v.sort();
    v
}

#[test]
fn inheritance_cycles_with_super_parameters_end_with_the_cycle_error() {
    for (name, source, want) in [
        ("two classes", TWO, expected(2, "named")),
        ("three classes", THREE, expected(3, "positional")),
        ("mixin", MIXIN, expected(2, "named")),
        ("without defaults", REQUIRED, expected(2, "positional")),
    ] {
        let f = Fixture::new(source);
        for all in [false, true] {
            let output = f.analyze(all);
            assert_eq!(output.status.code(), Some(3), "{name}, all={all}");
            assert_eq!(codes(&output), want, "{name}, all={all}");
        }
    }
}
