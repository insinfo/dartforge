//! The verifier's stub mode (`--verify-stub`, `DARTFORGE_JSPROD_VERIFY=stub`)
//! only exists on the DDC path: combined with `--own-sdk` the output stopped
//! at startup (`DARTFORGE-PODADO: dart:_runtime::defineLazy`). The compiler
//! now refuses the combination before compiling (JS281): `--own-sdk` after
//! `--verify-stub`, or with the variable. `--verify-stub` after `--own-sdk`
//! still goes back to the DDC path.

use std::process::Command;

fn refused(arguments: &[&str], stub_variable: bool) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
    command
        .args(arguments)
        .args(["unused.dart", "-o", "unused.js"]);
    if stub_variable {
        command.env("DARTFORGE_JSPROD_VERIFY", "stub");
    } else {
        command.env_remove("DARTFORGE_JSPROD_VERIFY");
    }
    command.env_remove("DARTFORGE_JSPROD_SDK");
    let result = command.output().unwrap();
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success(), "{arguments:?}: {error}");
    assert!(
        error.contains("--verify-stub") && error.contains("--own-sdk"),
        "{arguments:?}: {error}"
    );
}

#[test]
fn the_stub_mode_refuses_the_own_sdk() {
    refused(&["--verify-stub", "--own-sdk"], false);
    refused(&["--own-sdk"], true);
    refused(&["-O1", "--own-sdk", "--verify-stub", "--own-sdk"], false);
}
