//! The key of the sources of the front end, for whoever keeps its trees on disk.
use std::path::{Path, PathBuf};

fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("the sources") {
        let path = entry.expect("the sources").path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

fn main() {
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=build.rs");
    let mut found = Vec::new();
    files(Path::new("src"), &mut found);
    found.sort();
    // FNV-1a, which does not change with the version of Rust.
    let mut key: u64 = 0xcbf2_9ce4_8422_2325;
    for path in found {
        let name = path.to_string_lossy().replace('\\', "/");
        let text = std::fs::read(&path).expect("a source");
        for byte in name.bytes().chain([0]).chain(text).chain([0]) {
            key = (key ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    println!("cargo::rustc-env=DARTFORGE_FRONTEND_SOURCES={key:016x}");
}
