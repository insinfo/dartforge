//! The probe package, copied to a directory that a test can change.

use std::fs;
use std::path::{Path, PathBuf};

use dartforge_ngx_generator::paths::canonical;

const PACKAGES: &str = r#"{"configVersion": 2, "packages": [
  {"name": "probe", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.6"},
  {"name": "ngx_next", "rootUri": "../ngx_next/", "packageUri": "lib/", "languageVersion": "3.6"}
]}"#;

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let target = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &target);
        } else {
            fs::copy(e.path(), target).unwrap();
        }
    }
}

/// A copy of the probe package with its package configuration.
pub fn package() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = canonical(dir.path()).unwrap();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("probe"),
        &root,
    );
    fs::create_dir_all(root.join(".dart_tool")).unwrap();
    fs::write(
        root.join(".dart_tool").join("package_config.json"),
        PACKAGES,
    )
    .unwrap();
    (dir, root)
}
