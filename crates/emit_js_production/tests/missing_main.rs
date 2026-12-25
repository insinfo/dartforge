//! A program without `main` is refused when it is compiled, as by `dart2js`;
//! the file used to fail only when it ran. `main` may come from an export.

use std::process::Command;

#[test]
#[ignore = "requires Dart 3.6.2"]
fn a_program_without_main_is_refused() {
    let directory =
        std::env::temp_dir().join(format!("dartforge-missing_main-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    for (name, source) in [
        ("other", "void start() {}"),
        ("program", "void main() { print('ok'); }"),
        ("empty", ""),
        ("imported", "import 'program.dart';"),
        ("hidden", "export 'program.dart' hide main;"),
        ("exported", "export 'program.dart';"),
    ] {
        std::fs::write(directory.join(format!("{name}.dart")), source).unwrap();
    }
    for (name, accepted) in [
        ("other", false),
        ("empty", false),
        ("imported", false),
        ("hidden", false),
        ("program", true),
        ("exported", true),
    ] {
        let artifact = directory.join(format!("{name}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(directory.join(format!("{name}.dart")))
            .arg("-o")
            .arg(&artifact)
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.success(), accepted, "{name}: {errors}");
        assert_eq!(artifact.exists(), accepted, "{name}");
        assert_eq!(
            errors.contains("does not define a `main` function"),
            !accepted,
            "{name}: {errors}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
