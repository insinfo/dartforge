//! Neither the number of threads nor the memory profile shows in the production
//! file.
use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires the Dart 3.6.2 SDK"]
fn any_number_of_threads_and_any_profile_gives_the_same_file() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/js");
    let directory = std::env::temp_dir().join(format!("dartforge-jobs-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    for program in [
        "241_class_name_table_front_coding",
        "117_biblioteca_ciclo/main",
        "../../crates/emit_js_production/tests/programs/constant_names",
    ] {
        let compile = |options: &[&str]| {
            let artifact = directory.join(format!("{}.js", program.replace('/', "-")));
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(corpus.join(format!("{program}.dart")))
                .env_remove("DARTFORGE_JOBS")
                .env_remove("DARTFORGE_MEMORY_PROFILE")
                .args(options)
                .args(["-O4", "-o"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            std::fs::read(&artifact).unwrap()
        };
        let one = compile(&["--jobs=1"]);
        for options in [
            &["--jobs=2"][..],
            &["--jobs=7"],
            &["--memory=fast"],
            &["--memory=low"],
            &["--memory=low", "--jobs=1"],
            &["--memory=low", "--jobs=7"],
        ] {
            assert!(
                one == compile(options),
                "{program} differs with {options:?}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn unknown_profiles_are_refused() {
    let run = |argument: &str, variable: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .args([argument, "missing.dart", "-o", "missing.js"])
            .env("DARTFORGE_MEMORY_PROFILE", variable)
            .output()
            .unwrap();
        assert!(!result.status.success());
        String::from_utf8_lossy(&result.stderr).into_owned()
    };
    assert!(run("--memory=small", "fast").contains("--memory=small: expected fast or low"));
    assert!(run("-O2", "small").contains("DARTFORGE_MEMORY_PROFILE=small: expected fast or low"));
}
