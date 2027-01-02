//! The address of a directive in `dart analyze`, against the table of the official `Uri`.
#![cfg(unix)]
use dartforge_elements::PackageConfig;
use dartforge_elements::address::{AddressTarget, address_of, analyzed_address};
use dartforge_elements::generated::key;
use std::path::Path;

/// A package `p` in `/t/p`, which does not exist: only the text of the addresses counts.
fn packages() -> PackageConfig {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("package_config.json");
    let text = r#"{"configVersion":2,"packages":[
        {"name":"p","rootUri":"file:///t/p/","packageUri":"lib/","languageVersion":"3.6"}]}"#;
    std::fs::write(&file, text).unwrap();
    PackageConfig::load(&file).unwrap()
}

#[test]
fn addresses_name_the_files_that_the_analyzer_finds() {
    let packages = packages();
    let files = ["/t/p/lib/d/e/a.dart", "/t/50%/x y/a.dart"];
    let mut wrong = Vec::new();
    let rows = include_str!("addresses.txt").lines();
    for row in rows.filter(|row| !row.starts_with("; ")) {
        let mut cells = row.split(" | ");
        let address = cells.next().unwrap();
        for file in files {
            let expected = cells.next().unwrap();
            let found = match analyzed_address(address, Path::new(file), Some(&packages)) {
                AddressTarget::Invalid => "invalid".to_string(),
                AddressTarget::NoFile => "none".to_string(),
                AddressTarget::File { path, .. } => path.display().to_string(),
            };
            let expected = match expected {
                "invalid" | "none" => expected.to_string(),
                path => key(Path::new(path)).display().to_string(),
            };
            if found != expected {
                wrong.push(format!("{address} in {file}: {found}, not {expected}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Folders and files whose names have characters with a meaning in an address, and the
/// files of `build_runner`: the file of an address, and its name in the loader.
#[test]
fn addresses_of_files_with_special_names() {
    let folder = tempfile::tempdir().unwrap();
    let root = dartforge_elements::config::canonicalize(folder.path()).unwrap();
    let write = |file: &str| {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "").unwrap();
    };
    let built = ".dart_tool/build/generated/p/";
    for file in [
        "p/lib/c#/b.dart",
        "p/lib/d%41/b.dart",
        "p/lib/q?r/b.dart",
        "p/lib/b.dart",
        "answer.dart",
        &format!("{built}lib/x%20y.dart"),
        &format!("{built}lib/x z.dart"),
        &format!("{built}test/t.dart"),
    ] {
        write(file);
    }
    let config = root.join(".dart_tool/package_config.json");
    let text = r#"{"configVersion":2,"packages":[
        {"name":"p","rootUri":"../p/","packageUri":"lib/","languageVersion":"3.6"}]}"#;
    std::fs::write(&config, text).unwrap();
    let packages = PackageConfig::load(&config).unwrap();
    for (file, address, target, name) in [
        (
            "p/lib/c#/a.dart",
            "b.dart",
            "p/lib/c#/b.dart",
            Some("c#/b.dart"),
        ),
        (
            "p/lib/c#/a.dart",
            "../b.dart",
            "p/lib/b.dart",
            Some("b.dart"),
        ),
        (
            "p/lib/d%41/a.dart",
            "b.dart",
            "p/lib/d%41/b.dart",
            Some("d%41/b.dart"),
        ),
        (
            "p/lib/q?r/a.dart",
            "b.dart",
            "p/lib/q?r/b.dart",
            Some("q?r/b.dart"),
        ),
        (
            "p/bin/a.dart",
            "package:p/c%23/b.dart",
            "p/lib/c#/b.dart",
            Some("c#/b.dart"),
        ),
        (
            "p/bin/a.dart",
            "package:/p/b.dart",
            "p/lib/b.dart",
            Some("b.dart"),
        ),
        (
            "p/bin/a.dart",
            "package:p/..%2F..%2Fanswer.dart",
            "answer.dart",
            None,
        ),
        (
            "p/bin/a.dart",
            "package:p/x%20y.dart",
            ".dart_tool/build/generated/p/lib/x%20y.dart",
            Some("x%20y.dart"),
        ),
        (
            "p/bin/a.dart",
            "package:p/x%20z.dart",
            "p/lib/x z.dart",
            Some("x z.dart"),
        ),
        (
            "p/test/a.dart",
            "t.dart",
            ".dart_tool/build/generated/p/test/t.dart",
            None,
        ),
    ] {
        let found = analyzed_address(address, &root.join(file), Some(&packages));
        let expected = AddressTarget::File {
            path: key(&root.join(target)),
            package: name.map(|name| format!("package:p/{name}")),
        };
        assert_eq!(found, expected, "{address} in {file}");
    }
}

#[test]
fn a_file_has_the_address_that_the_analyzer_writes() {
    let packages = packages();
    for (file, address) in [
        ("/t/p/lib/a.dart", "package:p/a.dart"),
        ("/t/p/lib/a b.dart", "package:p/a%20b.dart"),
        ("/t/p/lib/50%.dart", "package:p/50%25.dart"),
        ("/t/p/bin/a b.dart", "file:///t/p/bin/a%20b.dart"),
        ("/t/p/bin/50%.dart", "file:///t/p/bin/50%25.dart"),
        ("/t/p/bin/[a].dart", "file:///t/p/bin/%5Ba%5D.dart"),
        ("/t/é.dart", "file:///t/%C3%A9.dart"),
    ] {
        assert_eq!(address_of(Path::new(file), Some(&packages)), address);
    }
}
