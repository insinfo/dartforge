//! The errors of `@pragma('vm:deeply-immutable')` are those of `dart run`: the
//! same messages at the same places.
use dartforge_emit_native::{CompileOptions, emit_ir};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

/// `line:column: Error: message` of each error in `text`.
fn errors(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in text.lines() {
        if let Some((_, rest)) = line.split_once("invalid.dart:")
            && rest.contains(": Error: ")
        {
            found.insert(rest.trim_end().to_string());
        }
    }
    found
}

#[test]
#[ignore = "requires the host Dart 3.6.2 SDK"]
fn deeply_immutable_errors_are_those_of_the_vm() {
    let sdk = PathBuf::from(std::env::var_os("DARTFORGE_DART_SDK").expect("DARTFORGE_DART_SDK"));
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("invalid.dart");
    std::fs::write(
        &input,
        include_str!("fixtures/deeply_immutable_invalid.dart"),
    )
    .unwrap();
    let dart = sdk
        .join("bin")
        .join(if cfg!(windows) { "dart.exe" } else { "dart" });
    let reference = Command::new(dart).arg("run").arg(&input).output().unwrap();
    assert!(!reference.status.success());
    let expected = errors(&String::from_utf8_lossy(&reference.stderr));
    assert!(expected.len() > 100, "{expected:#?}");

    let ours = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let options = CompileOptions {
                contracts: dartforge_emit_native::contracts::ContractMode::Verify,
                sdk: Some(&sdk.join("lib")),
                packages: None,
                timings: false,
                optimize: false,
                defines: Vec::new(),
                language_version: None,
                experiments: Vec::new(),
                debug: false,
                generator: None,
                cpu: None,
            };
            emit_ir(&input, &options).map(|_| ()).unwrap_err()
        })
        .unwrap()
        .join()
        .unwrap();
    let ours = errors(&ours);
    let missing: Vec<_> = expected.difference(&ours).collect();
    let extra: Vec<_> = ours.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "missing: {missing:#?}\nextra: {extra:#?}"
    );
}
