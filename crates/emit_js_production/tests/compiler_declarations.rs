//! JS125. The names `dart2js` declares for `fromEnvironment` have its values at
//! each level, whatever the user defines, with the SDK of that `dart2js`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn output(command: &mut Command) -> String {
    let output = command.output().unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}\n{errors}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
#[ignore = "requires a Dart SDK and Node"]
fn compiler_declarations_are_those_of_dart2js() {
    let sdk = PathBuf::from(std::env::var_os("DARTFORGE_DART_SDK").expect("oracle SDK"));
    let dart = sdk.join(if cfg!(windows) {
        "bin/dart.exe"
    } else {
        "bin/dart"
    });
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/compiler_declarations.dart");
    let directory = std::env::temp_dir().join(format!(
        "dartforge-compiler_declarations-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    // dart2js reads `self` when it loads, which Node does not define.
    let start = directory.join("self.cjs");
    std::fs::write(&start, "globalThis.self ??= globalThis;").unwrap();
    let run = |file: &Path| output(Command::new("node").arg("-r").arg(&start).arg(file));
    let (reference, ours) = (directory.join("reference.js"), directory.join("ours.js"));
    for flags in [
        &["-O1"][..],
        &["-O2"],
        &["-O3"],
        &["-O4"],
        &["-O1", "--minify"],
        &["-O2", "--enable-asserts"],
        &["-O4", "--no-minify"],
        &[
            "-O4",
            "-Duser=1",
            "-Ddart.tool.dart2js=2",
            "-Ddart.tool.dart2js.disable_rti_optimization=5",
            "-Ddart.tool.dart2js.types:trust=3",
            "-Ddart.web.assertions_enabled=4",
        ],
    ] {
        output(
            Command::new(&dart)
                .args(["compile", "js"])
                .args(flags)
                .arg(&source)
                .arg("-o")
                .arg(&reference),
        );
        output(
            Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg("--sdk")
                .arg(sdk.join("lib"))
                .args(flags)
                .arg(&source)
                .arg("-o")
                .arg(&ours),
        );
        let expected = run(&reference);
        assert!(expected.contains("dart2js: true"), "{expected}");
        assert_eq!(run(&ours), expected, "{flags:?}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}
