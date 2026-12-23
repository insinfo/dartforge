//! A list changed during the loop that walks it, in the production profile:
//! `ConcurrentModificationError`, as in the VM and `dart2js`, whatever the form
//! of the loop (`docs/JS-PRODUCAO-VELOCIDADE.md`, §16.32).

use std::path::{Path, PathBuf};
use std::process::Command;

fn directory(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("dartforge-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn compile(source: &Path, artifact: &Path, options: &[&str], ssa: &str) {
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .args(options)
        .arg("-o")
        .arg(artifact)
        .env("DARTFORGE_JSPROD_SSA", ssa)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn output(command: &mut Command) -> String {
    let run = command.output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n")
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_changed_list_stops_every_loop() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = directory("list-loops");
    let artifact = directory.join("out.js");
    for source in [
        root.join("tests/programs/list_added_to_itself.dart"),
        root.join("../../corpus/js/408_lista_alterada_durante_o_laco.dart"),
    ] {
        let expected = output(Command::new("dart").arg("run").arg(&source));
        for level in ["-O1", "-O2", "-O3", "-O4"] {
            for ssa in ["0", "1"] {
                compile(&source, &artifact, &[level], ssa);
                // A list added to itself without end would take the memory.
                let actual = output(
                    Command::new("node")
                        .arg("--max-old-space-size=300")
                        .arg(&artifact),
                );
                assert_eq!(actual, expected, "{level}, SSA {ssa}: {}", source.display());
            }
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The length is not compared when nothing can change it.
#[test]
#[ignore = "requires Dart 3.6.2 on PATH"]
fn only_a_growable_list_compares_its_length() {
    let directory = directory("list-loops-forms");
    let (source, artifact) = (directory.join("a.dart"), directory.join("out.js"));
    let comparisons = |program: &str| {
        std::fs::write(&source, program).unwrap();
        compile(&source, &artifact, &["-O2", "--no-minify"], "0");
        (std::fs::read_to_string(&artifact).unwrap())
            .matches("|| _js_helper.throwConcurrentModificationError(")
            .count()
    };
    let fixed = comparisons(
        "import 'dart:typed_data';
const k = [1, 2];
class C { static const m = ([3, 4]); }
void main() {
  for (final x in k) print(x);
  for (final x in C.m) print(x);
  for (final x in const [5, 6]) print(x);
  for (final x in ([7, 8])) print(x);
  for (final x in Uint8List(2)) print(x);
  print([for (final x in k) x]);
}
",
    );
    let growable = comparisons(
        "final l = [1, 2];
void main() {
  for (final x in l) print(x);
  print([for (final x in l) x]);
}
",
    );
    assert_eq!(growable, fixed + 2);
    std::fs::remove_dir_all(directory).unwrap();
}
