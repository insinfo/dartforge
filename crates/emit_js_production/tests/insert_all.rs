//! `JSArray.insertAll` in the production profile (`docs/PENDENCIAS.md`,
//! JS159): the gap opened with `copyWithin` and a JavaScript array source
//! copied in place, backward. A source that is the list itself, and array
//! sources whose reified type the parameter's check refuses, give what
//! `dart2js` gives at the same level in the same Node.

use std::path::Path;
use std::process::Command;

fn output(command: &mut Command) -> String {
    let run = command.output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n")
}

fn node(artifact: &Path) -> String {
    output(
        Command::new("node")
            .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
            .arg(artifact),
    )
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn insert_all_into_itself_follows_dart2js() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("tests/programs/insert_all_into_itself.dart");
    let directory =
        std::env::temp_dir().join(format!("dartforge-insert-all-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let compiler = std::env::var_os("DARTFORGE_JSPROD")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_dartforge-jsprod").into());
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let reference = directory.join(format!("reference{level}.js"));
        output(
            Command::new("dart")
                .args(["compile", "js", level])
                .arg(&source)
                .arg("-o")
                .arg(&reference),
        );
        let expected = node(&reference);
        for ssa in ["0", "1"] {
            let artifact = directory.join(format!("ours{level}-{ssa}.js"));
            let mut command = Command::new(&compiler);
            command
                .arg(&source)
                .arg(level)
                .arg("-o")
                .arg(&artifact)
                .env("DARTFORGE_JSPROD_SSA", ssa);
            if let Some(sdk) = std::env::var_os("DARTFORGE_SDK_LIB") {
                command.arg("--sdk").arg(sdk);
            }
            output(&mut command);
            assert_eq!(node(&artifact), expected, "{level}, SSA {ssa}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
