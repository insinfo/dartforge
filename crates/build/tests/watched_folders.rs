//! The engine watches folders (a `<package>.build.yaml` that appears changes
//! the plan) and files whose dates may count whole seconds (HFS+, FAT).
//! Self-contained: no `pub get`, no `dart`.
use dartforge_build::{Engine, EngineOptions};
use dartforge_elements::config::PackageConfig;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn package(name: &str) -> Folder {
    let root = std::env::temp_dir().join(format!("df-watched-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("lib")).unwrap();
    std::fs::create_dir_all(root.join(".dart_tool")).unwrap();
    let root = dartforge_elements::config::canonicalize(&root).unwrap();
    std::fs::write(
        root.join("pubspec.yaml"),
        "name: app\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    std::fs::write(
        root.join("pubspec.lock"),
        "packages: {}\nsdks:\n  dart: \">=3.6.0 <4.0.0\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("build.yaml"),
        "targets:\n  $default:\n    builders: {}\n",
    )
    .unwrap();
    std::fs::write(
        root.join(".dart_tool/package_config.json"),
        r#"{"configVersion":2,"packages":[{"name":"app","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    Folder(root)
}

fn engine(root: &Path) -> Engine {
    let config = PackageConfig::load(&root.join(".dart_tool/package_config.json")).unwrap();
    Engine::new(root, &config, EngineOptions::default()).unwrap()
}

#[test]
fn a_new_file_in_a_watched_folder_is_a_change() {
    let folder = package("new-file");
    let root = &folder.0;
    let mut engine = engine(root);
    assert_eq!(engine.changes(), Vec::<PathBuf>::new());
    std::fs::write(root.join("app.build.yaml"), "targets: {}\n").unwrap();
    let changed = engine.changes();
    assert!(
        changed.contains(&dartforge_elements::generated::key(root)),
        "{changed:?}"
    );
    assert_eq!(engine.changes(), Vec::<PathBuf>::new());
}

#[test]
fn a_change_within_the_same_second_is_a_change() {
    let folder = package("second");
    let root = &folder.0;
    let file = root.join("build.yaml");
    // A whole second, a little ahead of the clock: a slow machine must not let
    // it pass, for then the date alone would tell.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let second = UNIX_EPOCH + Duration::from_secs(now.as_secs() + 600);
    let write = |text: &str| {
        std::fs::write(&file, text).unwrap();
        let open = std::fs::File::options().write(true).open(&file).unwrap();
        open.set_modified(second).unwrap();
    };
    write("targets:\n  $default:\n    builders: {} # a\n");
    let mut engine = engine(root);
    assert_eq!(engine.changes(), Vec::<PathBuf>::new());
    write("targets:\n  $default:\n    builders: {} # b\n");
    let changed = engine.changes();
    assert!(
        changed.contains(&dartforge_elements::generated::key(&file)),
        "{changed:?}"
    );
    assert_eq!(engine.changes(), Vec::<PathBuf>::new());
}
