//! Valid programs that the front end of Dart 3.6.2 refuses, so they cannot be
//! in the corpus.
#![cfg(feature = "native")]
use std::path::PathBuf;
use std::process::{Command, Output};

fn success(output: &Output) -> String {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

#[test]
#[ignore = "requires the host Dart 3.6.2 SDK and LLVM"]
fn a_redirecting_factory_takes_the_arguments_of_an_alias() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/redirect_alias_arguments.dart");
    let sdk = PathBuf::from(std::env::var_os("DARTFORGE_DART_SDK").expect("host Dart 3.6.2 SDK"));
    let compiler = std::env::var_os("DARTFORGE_COMPILER")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_dartforge").into());
    for optimize in [false, true] {
        let executable = std::env::temp_dir().join(format!(
            "dartforge-redirect-alias-{}-{optimize}.exe",
            std::process::id()
        ));
        let mut build = Command::new(&compiler);
        build
            .arg("aot")
            .arg(&source)
            .arg(&executable)
            .arg("--sdk")
            .arg(sdk.join("lib"));
        if optimize {
            build.arg("--optimize");
        }
        success(&build.output().unwrap());
        let output = Command::new(&executable).output().unwrap();
        let _ = std::fs::remove_file(&executable);
        assert_eq!(
            success(&output),
            "Sub<int, void>\nSub<String, void>\nSub<int, List<int>>\nSub<Never, String>\ntrue\nfalse\n",
            "optimize={optimize}"
        );
    }
}
