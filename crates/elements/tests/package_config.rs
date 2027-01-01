//! The `package_config.json` files that `package:package_config` accepts and
//! refuses, as measured with `dart` and `dart compile js` 3.6.2 and 3.14.5, and
//! the files found from paths relative to the current directory.
use dartforge_elements::config::PackageConfig;
use dartforge_elements::load::load_lenient;
use dartforge_elements::sdk::SdkLayout;
use dartforge_intern::Interner;
use std::fs;
use std::path::Path;
use tempfile::tempdir;

/// `dep`, which every program here imports, then `more`.
fn with(more: &str) -> String {
    let comma = if more.is_empty() { "" } else { "," };
    format!(
        r#"{{"configVersion": 2, "packages": [
            {{"name": "dep", "rootUri": "dep", "packageUri": "lib/", "languageVersion": "3.6"}}{comma}{more}]}}"#
    )
}

fn load(dir: &Path, text: &str) -> Result<PackageConfig, String> {
    let path = dir.join("packages.json");
    fs::write(&path, text).unwrap();
    PackageConfig::load(&path)
}

#[test]
fn accepted_files() {
    let dir = tempdir().unwrap();
    for text in [
        with(""),
        format!("\u{feff}{}", with("")),
        with("").replace("\"configVersion\": 2", "\"configVersion\": 1"),
        // Without `packageUri`, and with one that comes back into the root.
        with(r#"{"name": "a", "rootUri": "a/lib"}"#),
        with(r#"{"name": "a", "rootUri": "a", "packageUri": "../a/lib/"}"#),
        // A package inside another, also inside its `packageUri`.
        with(r#"{"name": "a", "rootUri": "a"}, {"name": "b", "rootUri": "a/in"}"#),
        with(r#"{"name": "a", "rootUri": "http://x.y/"}"#),
        with(r#"{"name": "a", "rootUri": "a", "languageVersion": "9.1", "other": 1}"#),
    ] {
        let config = load(dir.path(), &text).unwrap_or_else(|e| panic!("{e}: {text}"));
        assert!(config.packages.contains_key("dep"));
    }
}

#[test]
fn refused_files() {
    let dir = tempdir().unwrap();
    let entry = |rest: &str| with(&format!(r#"{{"name": "a", "rootUri": "a"{rest}}}"#));
    for (text, message) in [
        (String::new(), "EOF"),
        ("{bad".to_string(), "key must be a string"),
        ("[]".to_string(), "value is not a JSON object"),
        (
            r#"{"packages": []}"#.to_string(),
            "Missing configVersion entry",
        ),
        (
            r#"{"configVersion": 2}"#.to_string(),
            "Missing packages list",
        ),
        (
            r#"{"configVersion": "2", "packages": []}"#.to_string(),
            "configVersion is not a JSON int",
        ),
        (
            r#"{"configVersion": 3, "packages": []}"#.to_string(),
            "in the range 1 to 2",
        ),
        (with("\"x\""), "package entry is not a JSON object"),
        (with(r#"{"rootUri": "a"}"#), "Missing name entry"),
        (with(r#"{"name": "a"}"#), "Missing rootUri entry"),
        (
            with(r#"{"name": "dep", "rootUri": "a"}"#),
            "Duplicate package name 'dep'",
        ),
        (
            with(r#"{"name": "a b", "rootUri": "a"}"#),
            "Not a valid package name",
        ),
        (
            with(r#"{"name": "...", "rootUri": "a"}"#),
            "Not a valid package name",
        ),
        (
            with(r#"{"name": "", "rootUri": "a"}"#),
            "Not a valid package name",
        ),
        (
            with(r#"{"name": "a", "rootUri": "a?x"}"#),
            "no query or fragment",
        ),
        (
            with(r#"{"name": "a", "rootUri": "a#x"}"#),
            "no query or fragment",
        ),
        (
            with(r#"{"name": "a", "rootUri": "package:a/"}"#),
            "Must not be a package URI",
        ),
        (
            entry(r#", "packageUri": 3"#),
            "packageUri of package a is not a JSON string",
        ),
        (entry(r#", "packageUri": "lib/?q""#), "no query or fragment"),
        (
            entry(r#", "packageUri": "/lib/""#),
            "not below the package root",
        ),
        (
            entry(r#", "languageVersion": "abc""#),
            "Not a valid language version",
        ),
        (
            entry(r#", "languageVersion": "03.6""#),
            "Not a valid language version",
        ),
        (
            entry(r#", "languageVersion": "99999999999.1""#),
            "Not a valid language version",
        ),
        (
            entry(r#", "languageVersion": null"#),
            "languageVersion of package a is not a JSON string",
        ),
        (
            with(r#"{"name": "a", "rootUri": "a"}, {"name": "b", "rootUri": "a/"}"#),
            "have the same root directory",
        ),
        (
            with(
                r#"{"name": "a", "rootUri": "a", "packageUri": "in/lib/"}, {"name": "b", "rootUri": "a/in"}"#,
            ),
            "Package b is inside the root of package a",
        ),
    ] {
        let error = load(dir.path(), &text).err();
        assert!(
            error.as_ref().is_some_and(|e| e.contains(message)),
            "{message}: {error:?}: {text}"
        );
    }
}

/// The only test here that uses the current directory of the process: the
/// others give absolute paths.
#[test]
fn relative_paths_and_invalid_files_of_a_program() {
    let dir = tempdir().unwrap();
    let root = dartforge_elements::config::canonicalize(dir.path()).unwrap();
    let sdk_dir = root.join("sdk");
    fs::create_dir_all(sdk_dir.join("core")).unwrap();
    fs::write(
        sdk_dir.join("libraries.json"),
        r#"{ "dartdevc": { "libraries": { "core": { "uri": "core/core.dart", "patches": [] } } } }"#,
    )
    .unwrap();
    fs::write(
        sdk_dir.join("core/core.dart"),
        "library dart.core; class Object {}",
    )
    .unwrap();
    let sdk = SdkLayout::load(&sdk_dir, "dartdevc").unwrap();
    for d in ["dep/lib", "app/.dart_tool", "app/bin", "other/.dart_tool"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    fs::write(root.join("dep/lib/dep.dart"), "int one = 1;").unwrap();
    fs::write(root.join("packages.json"), with("")).unwrap();
    fs::write(root.join("bad.json"), "{bad").unwrap();
    fs::write(
        root.join("app/.dart_tool/package_config.json"),
        with("").replace("\"rootUri\": \"dep\"", "\"rootUri\": \"../../dep\""),
    )
    .unwrap();
    fs::write(
        root.join("other/.dart_tool/package_config.json"),
        r#"{"configVersion": 2, "packages": []}"#,
    )
    .unwrap();
    let main = "import 'package:dep/dep.dart';\nvoid main() {}";
    fs::write(root.join("main.dart"), main).unwrap();
    fs::write(root.join("app/bin/main.dart"), main).unwrap();
    fs::write(root.join("plain.dart"), "void main() {}").unwrap();
    let errors = |at: &str, entry: &str, packages: Option<&str>| -> Vec<String> {
        std::env::set_current_dir(root.join(at)).unwrap();
        let packages = packages.map(Path::new);
        let (_, d) = load_lenient(Path::new(entry), &sdk, packages, &mut Interner::new());
        d.into_iter().map(|d| d.message).collect()
    };
    let none: Vec<String> = Vec::new();
    // `--packages` with a bare file name.
    assert_eq!(errors("", "main.dart", Some("packages.json")), none);
    // The configuration is above the current directory.
    assert_eq!(errors("app/bin", "main.dart", None), none);
    assert_eq!(errors("app/bin", "./main.dart", None), none);
    // It is above the program's directory, not the current one.
    assert_eq!(errors("other", "../app/bin/main.dart", None), none);
    assert_eq!(
        errors("other/.dart_tool", "../../app/bin/main.dart", None),
        none
    );
    assert_eq!(
        PackageConfig::discover(Path::new("../../app/bin/main.dart")),
        Some(root.join("app/.dart_tool/package_config.json"))
    );
    // Refused even by a program without packages.
    let e = errors("", "plain.dart", Some("bad.json"));
    assert!(
        e.len() == 1 && e[0].starts_with("Problem in packages configuration file 'bad.json': "),
        "{e:?}"
    );
    let e = errors("", "plain.dart", Some("none.json"));
    assert!(
        e.len() == 1 && e[0].starts_with("Error when reading 'none.json': "),
        "{e:?}"
    );
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
}
