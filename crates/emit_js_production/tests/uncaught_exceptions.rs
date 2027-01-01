//! An error that the program does not catch, synchronous or asynchronous, ends
//! it as in dart2js: the file installs no handler, and Node writes the text of
//! the error with its stack trace, once, and exits with 1.

use std::process::Command;

#[test]
#[ignore = "requires the Dart SDK sources and Node on PATH"]
fn uncaught_exceptions_reach_the_host() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-uncaught-exceptions-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for (name, declaration, wait) in [
        ("sync", "void main()", ""),
        (
            "async",
            "Future<void> main() async",
            "await Future<void>.value();",
        ),
    ] {
        let source = directory.join(format!("{name}.dart"));
        std::fs::write(
            &source,
            format!(
                "class HostNames {{
  int exit() => 1;
  int on() => 2;
  int stderr() => 3;
  int write() => 4;
}}
{declaration} {{
  final names = HostNames();
  print([names.exit(), names.on(), names.stderr(), names.write()]);
  {wait}
  throw 'production failure';
}}
"
            ),
        )
        .unwrap();
        for level in ["-O1", "-O2", "-O3", "-O4"] {
            let artifact = directory.join(format!("{name}{level}.js"));
            let compile = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .output()
                .unwrap();
            assert!(
                compile.status.success(),
                "{name} {level}: {}",
                String::from_utf8_lossy(&compile.stderr)
            );
            let run = Command::new("node").arg(&artifact).output().unwrap();
            let stderr = String::from_utf8_lossy(&run.stderr).replace("\r\n", "\n");
            assert_eq!(run.status.code(), Some(1), "{name} {level}: {stderr}");
            assert_eq!(
                String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
                "[1, 2, 3, 4]\n",
                "{name} {level}"
            );
            assert_eq!(
                stderr.matches("production failure\n    at ").count(),
                1,
                "{name} {level}: {stderr}"
            );
            assert!(!stderr.contains("Unhandled"), "{name} {level}: {stderr}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
