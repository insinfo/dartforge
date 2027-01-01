//! A project that uses builders and whose package list is not complete (no
//! `pubspec.lock`, a development dependency that is not in the list, the list
//! of another project) compiles without the build engine, as with the Dart
//! tools: `dart compile`, `dart run` and `dart analyze` never run a builder
//! (CLI9, DF-BUILD-005).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

/// `p`, whose program is `bin/main.dart`, with `build_runner` and a package
/// that declares a builder from `x.dart` to `x.made.dart` in the source.
struct Project(tempfile::TempDir);

const PUBSPEC: &str = "name: p\nenvironment:\n  sdk: ^3.6.0\ndev_dependencies:\n  maker: any\n  build_runner: any\n  lints: any\n";
const LOCK: &str = "packages: {}\nsdks:\n  dart: \">=3.6.0 <4.0.0\"\n";
const BUILDER: &str = "builders:\n  make:\n    import: 'package:maker/maker.dart'\n    builder_factories: ['make']\n    build_extensions: {'.dart': ['.made.dart']}\n    auto_apply: dependents\n    build_to: source\n";
const MAIN: &str = "import 'package:p/a.dart';\n\nvoid main() {\n  print('value ${value()}');\n}\n";

impl Project {
    fn new() -> Self {
        let project = Self(tempfile::tempdir().unwrap());
        project.write("p/pubspec.yaml", PUBSPEC);
        project.write("p/pubspec.lock", LOCK);
        project.write("p/bin/main.dart", MAIN);
        project.write("p/lib/a.dart", "int value() => 1;\n");
        project.write("maker/pubspec.yaml", "name: maker\n");
        project.write("maker/build.yaml", BUILDER);
        project.write("runner/pubspec.yaml", "name: build_runner\n");
        project.write(
            "p/.dart_tool/package_config.json",
            &list(&[
                ("p", "../"),
                ("maker", "../../maker"),
                ("build_runner", "../../runner"),
            ]),
        );
        project
    }

    /// The program reads `lib/a.made.dart`, which is on the disk.
    fn with_generated_part(self) -> Self {
        self.write(
            "p/lib/a.dart",
            "part 'a.made.dart';\n\nint value() => made();\n",
        );
        self.write(
            "p/lib/a.made.dart",
            "part of 'a.dart';\n\nint made() => 2;\n",
        );
        self.at("p/lib/a.dart", 100);
        self.at("p/lib/a.made.dart", 50);
        self
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.0.path().join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// The file was last modified `seconds` ago.
    fn at(&self, relative: &str, seconds: u64) {
        let file = std::fs::File::options()
            .write(true)
            .open(self.path(relative))
            .unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(seconds))
            .unwrap();
    }

    fn run(&self, arguments: &[&str]) -> Output {
        // What `compile-js` copies next to the program; no test runs it.
        self.write("dart_sdk.js", "");
        Command::new(env!("CARGO_BIN_EXE_dartforge"))
            .args(arguments)
            .current_dir(self.path("p"))
            .env("DARTFORGE_DART_SDK_JS", self.path("dart_sdk.js"))
            .output()
            .unwrap()
    }

    fn compile_js(&self) -> Output {
        self.run(&["compile-js", "bin/main.dart", "-o", "out"])
    }

    /// Every command that reads the program, with what each one prints.
    fn commands(&self) -> Vec<(&'static str, Output)> {
        #[allow(unused_mut)]
        let mut done = vec![
            ("compile-js", self.compile_js()),
            (
                "analyze",
                self.run(&["analyze", "--format=json", "bin/main.dart"]),
            ),
        ];
        #[cfg(feature = "native")]
        done.push((
            "compile-native",
            self.run(&["compile-native", "bin/main.dart", "-o", "app.exe"]),
        ));
        #[cfg(feature = "jit")]
        done.push(("run", self.run(&["run", "bin/main.dart"])));
        done
    }

    /// The program of `compile-native`, run.
    #[cfg(feature = "native")]
    fn native_output(&self) -> String {
        let output = Command::new(self.path("p/app.exe")).output().unwrap();
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
    }
}

fn list(packages: &[(&str, &str)]) -> String {
    let packages: Vec<_> = packages
        .iter()
        .map(|(name, root)| {
            serde_json::json!({
                "name": name, "rootUri": root, "packageUri": "lib/", "languageVersion": "3.6",
            })
        })
        .collect();
    serde_json::json!({"configVersion": 2, "packages": packages}).to_string()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn assert_accepted(command: &str, output: &Output) {
    assert!(
        output.status.success(),
        "{command}: {}{}",
        text(&output.stdout),
        text(&output.stderr)
    );
}

/// Every command accepts `project`; no one warns.
fn assert_silent(project: &Project, printed: &str) {
    for (command, output) in project.commands() {
        assert_accepted(command, &output);
        let errors = text(&output.stderr);
        assert!(!errors.contains("warning"), "{command}: {errors}");
        if command == "run" {
            assert_eq!(text(&output.stdout), printed);
        }
        #[cfg(feature = "native")]
        if command == "compile-native" {
            assert_eq!(project.native_output(), printed);
        }
    }
}

#[test]
fn a_program_without_generated_files_needs_no_complete_package_list() {
    // `lints` is not in the list.
    let project = Project::new();
    assert_silent(&project, "value 1\n");
    // Nor is there a `pubspec.lock`.
    std::fs::remove_file(project.path("p/pubspec.lock")).unwrap();
    assert_silent(&project, "value 1\n");
}

#[test]
fn a_program_that_reads_generated_files_gets_one_warning() {
    let project = Project::new().with_generated_part();
    for (command, output) in project.commands() {
        assert_accepted(command, &output);
        let errors = text(&output.stderr);
        // `dart analyze` says nothing: no command of its kind generates.
        if command == "analyze" {
            assert!(errors.is_empty(), "{errors}");
            continue;
        }
        assert_eq!(errors.matches("warning").count(), 1, "{command}: {errors}");
        for part in [
            "nothing was generated: Dependency lints of p not present",
            "a.made.dart\n",
            "run `dart pub get` in ",
        ] {
            assert!(errors.contains(part), "{command}: {part}: {errors}");
        }
        assert!(!errors.contains("(older than"), "{command}: {errors}");
        if command == "run" {
            assert_eq!(text(&output.stdout), "value 2\n");
        }
    }
    #[cfg(feature = "native")]
    assert_eq!(project.native_output(), "value 2\n");
}

#[test]
fn the_warning_names_the_source_that_is_newer_and_the_file_that_is_missing() {
    let project = Project::new().with_generated_part();
    project.at("p/lib/a.dart", 10);
    std::fs::remove_file(project.path("p/pubspec.lock")).unwrap();
    let output = project.compile_js();
    assert_accepted("compile-js", &output);
    let errors = text(&output.stderr);
    let source = Path::new("lib").join("a.dart");
    for part in [
        "no `pubspec.lock` found".to_string(),
        format!("(older than its source, {})", source.display()),
    ] {
        assert!(errors.contains(&part), "{part}: {errors}");
    }
    // Without the file, the program is refused as by the Dart compiler, and
    // the warning says why it is not there.
    std::fs::remove_file(project.path("p/lib/a.made.dart")).unwrap();
    let output = project.compile_js();
    assert!(!output.status.success());
    let errors = text(&output.stderr);
    assert!(errors.contains("a.made.dart (missing)"), "{errors}");
}

#[test]
fn the_package_list_of_another_project_is_enough() {
    let project = Project::new().with_generated_part();
    project.write(
        "other/.dart_tool/package_config.json",
        &list(&[("p", "../../p"), ("build_runner", "../../runner")]),
    );
    project.write("other/pubspec.lock", LOCK);
    let list = project.path("other/.dart_tool/package_config.json");
    let list = list.to_str().unwrap();
    let output = project.run(&[
        "compile-js",
        "bin/main.dart",
        "-o",
        "out",
        "--packages",
        list,
    ]);
    assert_accepted("compile-js", &output);
    // That list has no package that declares the builder.
    assert_eq!(text(&output.stderr), "");

    project.write(
        "other/.dart_tool/package_config.json",
        &self::list(&[
            ("p", "../../p"),
            ("maker", "../../maker"),
            ("build_runner", "../../runner"),
        ]),
    );
    let output = project.run(&[
        "compile-js",
        "bin/main.dart",
        "-o",
        "out",
        "--packages",
        list,
    ]);
    assert_accepted("compile-js", &output);
    let errors = text(&output.stderr);
    assert!(
        errors.contains("without the package list of another project"),
        "{errors}"
    );
}

#[test]
fn an_invalid_build_configuration_is_still_an_error() {
    for lock in [true, false] {
        let project = Project::new();
        if !lock {
            std::fs::remove_file(project.path("p/pubspec.lock")).unwrap();
        }
        project.write("p/build.yaml", "targets:\n  $default:\n    unknown: 1\n");
        let session = project.run(&["dev", "bin/main.dart", "-o", "out", "--once"]);
        for output in [project.compile_js(), session] {
            assert!(!output.status.success(), "{}", text(&output.stdout));
            let errors = text(&output.stderr);
            assert!(errors.contains("unknown"), "{errors}");
        }
    }
}

/// The session of `dev` and `serve` follows the compile commands (CLI10): it
/// opens without the engine, with the same warning.
#[test]
fn the_development_session_opens_with_the_same_warning() {
    let once = ["dev", "bin/main.dart", "-o", "out", "--once"];
    let project = Project::new();
    let output = project.run(&once);
    assert_accepted("dev", &output);
    assert!(!text(&output.stderr).contains("warning"));

    let project = project.with_generated_part();
    project.at("p/lib/a.dart", 10);
    let warning = |output: &Output| {
        let errors = text(&output.stderr);
        let start = errors.find("warning").expect("a warning");
        let end = "and compile again";
        let length = errors[start..].find(end).expect("the command to run") + end.len();
        assert_eq!(errors.matches("warning").count(), 1, "{errors}");
        errors[start..start + length].to_string()
    };
    let output = project.run(&once);
    assert_accepted("dev", &output);
    let shown = warning(&output);
    assert!(shown.contains("(older than its source, "), "{shown}");
    assert_eq!(shown, warning(&project.compile_js()));
}

/// `build` only runs the engine: without one there is nothing to do.
#[test]
fn the_build_command_still_needs_the_complete_package_list() {
    let output = Project::new().run(&["build", "bin/main.dart"]);
    assert!(!output.status.success());
    let errors = text(&output.stderr);
    assert!(
        errors.contains("Dependency lints of p not present"),
        "{errors}"
    );
}
