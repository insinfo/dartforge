//! `main(List<String> args)` receives an empty `List<String>` (and `null`
//! for a second positional parameter), as on the VM and in `dart2js`: the
//! entry used to call `main()` with no arguments, and `args` was `undefined`.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn main_receives_the_vm_arguments() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-main_arguments-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for program in ["main_arguments", "main_arguments_message"] {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../emit_js/tests/programs/{program}.dart"));
        let vm = Command::new("dart")
            .arg("run")
            .arg(&source)
            .output()
            .unwrap();
        assert!(
            vm.status.success(),
            "{}",
            String::from_utf8_lossy(&vm.stderr)
        );
        let expected = String::from_utf8(vm.stdout).unwrap().replace("\r\n", "\n");
        for level in ["-O1", "-O2", "-O4"] {
            let artifact = directory.join(format!("{program}{level}.js"));
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            let run = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert!(
                run.status.success() && run.stderr.is_empty(),
                "{program} {level}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(
                String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
                expected,
                "{program} {level}"
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// Every form of `main` that takes arguments, in a program where nothing else
/// uses a list or a type: what the entry cites has to stay in the file. The
/// output is the one of `dart run` 3.6.2.
const FORMS: &[(&str, &str, &str)] = &[
    ("none", "void main() { print('ok'); }", "ok\n"),
    ("list", "void main(List<String> a) { print('ok'); }", "ok\n"),
    ("untyped", "main(a) { print('ok'); }", "ok\n"),
    ("object", "void main(Object a) { print('ok'); }", "ok\n"),
    (
        "iterable",
        "void main(Iterable<String> a) { print('ok'); }",
        "ok\n",
    ),
    (
        "nullable",
        "void main(List<String>? a) { print('ok'); }",
        "ok\n",
    ),
    (
        "length",
        "void main(List<String> a) { print(a.length); }",
        "0\n",
    ),
    ("arrow", "main(List<String> _) => print('ok');", "ok\n"),
    (
        "two",
        "void main(List<String> a, Object? b) { print(b); }",
        "null\n",
    ),
    (
        "optional",
        "void main([List<String>? a]) { print(a == null); }",
        "false\n",
    ),
    (
        "named",
        "void main(List<String> a, {int x = 3}) { print(x); }",
        "3\n",
    ),
    ("named_only", "void main({int x = 3}) { print(x); }", "3\n"),
    // The list and the message are always given: these defaults never apply.
    (
        "optional_default",
        "void main([List<String> a = const ['d']]) { print(a); }",
        "[]\n",
    ),
    (
        "optional_defaults",
        "void main([List<String> a = const ['d'], Object? m = 7]) { print('$a $m'); }",
        "[] null\n",
    ),
    (
        "async",
        "Future<void> main(List<String> a) async { print('ok'); }",
        "ok\n",
    ),
    (
        "alias",
        "typedef A = List<String>; void main(A a) { print('ok'); }",
        "ok\n",
    ),
];

#[test]
#[ignore = "requires Node on PATH"]
fn the_entry_keeps_what_it_cites() {
    let directory =
        std::env::temp_dir().join(format!("dartforge-main_forms-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let mut failures = Vec::new();
    for (name, source, expected) in FORMS {
        let input = directory.join(format!("{name}.dart"));
        std::fs::write(&input, source).unwrap();
        for options in [
            &["-O1"][..],
            &["-O2"],
            &["-O2", "--no-minify"],
            &["-O3"],
            &["-O4"],
            &["-O4", "--no-minify"],
        ] {
            for ssa in ["0", "1"] {
                let artifact = directory.join(format!("{name}.js"));
                let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                    .env("DARTFORGE_JSPROD_SSA", ssa)
                    .arg(&input)
                    .arg("-o")
                    .arg(&artifact)
                    .args(options)
                    .output()
                    .unwrap();
                assert!(
                    result.status.success(),
                    "{}{}",
                    String::from_utf8_lossy(&result.stdout),
                    String::from_utf8_lossy(&result.stderr)
                );
                let run = Command::new("node")
                    .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                    .arg(&artifact)
                    .output()
                    .unwrap();
                let output = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
                if !run.status.success() || output != *expected {
                    failures.push(format!(
                        "{name} {options:?} SSA {ssa}: {output:?} {}",
                        String::from_utf8_lossy(&run.stderr)
                    ));
                }
            }
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
