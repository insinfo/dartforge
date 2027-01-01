//! A local function that the program only calls is a function of JavaScript,
//! without its function type (JS243); one that is a value keeps it. What the
//! program prints is a case of the corpus.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires the Dart SDK sources"]
fn a_local_function_that_is_only_called_has_no_type() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/js/1121_local_functions_that_are_only_called.dart");
    let directory =
        std::env::temp_dir().join(format!("dartforge-local-functions-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("out.js");
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(&source)
        .arg("-o")
        .arg(&artifact)
        .arg("-O1")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = std::fs::read_to_string(&artifact).unwrap();
    std::fs::remove_dir_all(&directory).unwrap();
    // Of the same names, `shared` is a value in another function.
    for name in ["twice", "fib", "both"] {
        assert!(!text.contains(&format!("let {name} = dart.fn(")), "{name}");
    }
    assert!(!text.contains("let show = dart.gFn("), "show");
    for (name, functions) in [("passed", 1), ("selected", 1), ("shared", 2)] {
        let typed = text.matches(&format!("let {name} = dart.fn(")).count();
        assert_eq!(typed, functions, "{name}");
    }
    assert!(text.contains("let typed = dart.gFn("), "typed");
}
