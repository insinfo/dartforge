//! Signature entries read by tear-offs through the extension symbol
//! (`dart.bind(o, $name)`): the production profile keeps them for the SDK
//! classes and the program's classes that implement a native interface, and
//! drops the `dartx` keys nothing reads.

use std::path::Path;
use std::process::Command;

/// Compiles a program with each switch at its default, without the filter of
/// the `dartx` keys and without the one of the aliases. Checks that the output
/// is always that of the VM and returns the three sizes.
fn sizes_without_each_filter(program: &str) -> [u64; 3] {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs")
        .join(program);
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
    assert!(expected.contains("elementAt: TypeError"));
    let directory = std::env::temp_dir().join(format!(
        "dartforge-{program}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let cases: [&[(&str, &str)]; 3] = [
        &[],
        &[("DARTFORGE_JSPROD_SYMBOL_SIGNATURES", "0")],
        &[("DARTFORGE_JSPROD_ALIAS_SIGNATURES", "0")],
    ];
    let sizes = std::array::from_fn(|i| {
        let env = cases[i];
        let artifact = directory.join(format!("out{i}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .envs(env.iter().copied())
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
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            expected,
            "{env:?}"
        );
        std::fs::metadata(&artifact).unwrap().len()
    });
    std::fs::remove_dir_all(directory).unwrap();
    sizes
}

/// The superclass already gives the symbols, so the program's classes repeat
/// none of them and the filters have nothing to remove.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn symbols_of_the_superclass_are_not_repeated() {
    let [all, dartx, aliases] = sizes_without_each_filter("signature_tearoffs.dart");
    assert_eq!([dartx, aliases], [all; 2]);
}

/// The members of a mixin without the interface get their symbols in the class
/// that applies it, and those nothing reads lose their signature.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn unread_signatures_of_a_mixin_are_removed() {
    let sizes = sizes_without_each_filter("signature_tearoffs_mixin.dart");
    assert!(
        sizes[0] <= sizes[1] && sizes[0] < sizes[2],
        "the unread entries go: {sizes:?}"
    );
}
