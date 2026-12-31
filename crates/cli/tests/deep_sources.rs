//! The commands do not depend on the stack of the main thread: 1 MB on Windows,
//! and as little here on the other systems.
use std::process::Command;

#[test]
fn the_formatter_takes_a_file_with_deep_nesting() {
    let file = std::env::temp_dir().join(format!("dartforge-deep-{}.dart", std::process::id()));
    let source = "void main() {\n".to_string() + &"{".repeat(480) + "f();" + &"}".repeat(480);
    std::fs::write(&file, source + "\n}\n").unwrap();
    let dartforge = env!("CARGO_BIN_EXE_dartforge");
    let mut command = if cfg!(windows) {
        Command::new(dartforge)
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", "ulimit -s 1024 && exec \"$0\" \"$@\"", dartforge]);
        c
    };
    let done = command
        .args(["format", "-o", "none"])
        .arg(&file)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&file);
    let text = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{done:?}");
    assert!(text.contains("Formatted 1 file (1 changed)"), "{text}");
}
