//! The `package_config.json` files that the official tools accept and refuse, the one
//! that a program gets, and the package that each of its files belongs to. The answers
//! are those of `dart` and `dart compile js`, and of `dart analyze` where the test says
//! so, of 3.6.2 and 3.14.5.
use dartforge_elements::config::{PackageConfig, canonicalize};
use dartforge_elements::load::load_lenient;
use dartforge_elements::model::Program;
use dartforge_elements::sdk::SdkLayout;
use dartforge_intern::Interner;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{TempDir, tempdir};

const IMPORTS_DEP: &str = "import 'package:dep/dep.dart';\nvoid main() {}";
const PLAIN: &str = "void main() {}";
const EMPTY: &str = r#"{"configVersion": 2, "packages": []}"#;

/// A configuration with `dep`, in the folder `root`, and then the entries `more`.
fn with(root: &str, more: &str) -> String {
    let comma = if more.is_empty() { "" } else { "," };
    format!(
        r#"{{"configVersion": 2, "packages": [
            {{"name": "dep", "rootUri": "{root}", "packageUri": "lib/", "languageVersion": "3.6"}}{comma}{more}]}}"#
    )
}

/// An empty folder by its real path, with an SDK of `version` for a compilation in `sdk`.
fn project(version: &str) -> (TempDir, PathBuf, SdkLayout) {
    let temporary = tempdir().unwrap();
    let root = canonicalize(temporary.path()).unwrap();
    write(&root, "sdk/version", version);
    write(
        &root,
        "sdk/lib/libraries.json",
        r#"{"dartdevc": {"libraries": {"core": {"uri": "core/core.dart", "patches": []}}}}"#,
    );
    write(
        &root,
        "sdk/lib/core/core.dart",
        "library dart.core; class Object {} class int extends Object {}",
    );
    let mut sdk = SdkLayout::load(&root.join("sdk/lib"), "dartdevc").unwrap();
    sdk.libraries_by_uri = true;
    (temporary, root, sdk)
}

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn compiled(entry: &Path, sdk: &SdkLayout, packages: Option<&Path>) -> (Program, Vec<String>) {
    let (program, diagnostics) = load_lenient(entry, sdk, packages, &mut Interner::new());
    let messages = diagnostics.into_iter().map(|d| d.message).collect();
    (program, messages)
}

/// What is wrong with the file `text`: an error of the whole file or those of its entries.
fn problems(dir: &Path, text: &str) -> Vec<String> {
    let path = dir.join("packages.json");
    fs::write(&path, text).unwrap();
    match PackageConfig::load(&path) {
        Ok(config) => {
            let first = PackageConfig::load_valid(&path).err();
            assert_eq!(first.as_ref(), config.errors.first(), "{text}");
            config.errors
        }
        Err(e) => vec![e],
    }
}

#[test]
fn accepted_files() {
    let dir = tempdir().unwrap();
    for entries in [
        "",
        // Without `packageUri`, with an empty one and with one that comes back.
        r#"{"name": "a", "rootUri": "a/lib"}"#,
        r#"{"name": "a", "rootUri": "a", "packageUri": ""}"#,
        r#"{"name": "a", "rootUri": "a", "packageUri": "../a/lib/"}"#,
        r#"{"name": "a", "rootUri": "a", "packageUri": "../%61/lib/"}"#,
        r#"{"name": "a", "rootUri": "a%2fb", "packageUri": "../a%2Fb/lib/"}"#,
        // A package inside another, also inside its public directory.
        r#"{"name": "a", "rootUri": "a"}, {"name": "b", "rootUri": "a/in"}"#,
        r#"{"name": "a", "rootUri": "a", "packageUri": "lib/"}, {"name": "b", "rootUri": "a/lib/in"}"#,
        r#"{"name": "a", "rootUri": "a"}, {"name": "b", "rootUri": "A"}"#,
        r#"{"name": "a", "rootUri": "http://x.y/"}"#,
        r#"{"name": "a", "rootUri": "mailto:x"}"#,
        r#"{"name": "a", "rootUri": "a%zz"}"#,
        r#"{"name": "a", "rootUri": ""}"#,
        r#"{"name": "a!$&'()*+,;=@~-.", "rootUri": "a", "other": 1}"#,
        // Only a library of the package makes an unknown version an error.
        r#"{"name": "a", "rootUri": "a", "languageVersion": "2147483647.1"}"#,
        r#"{"name": "a", "rootUri": "a", "languageVersion": "1.0"}"#,
    ] {
        let text = with("dep", entries);
        let none: Vec<String> = Vec::new();
        assert_eq!(problems(dir.path(), &text), none, "{text}");
        assert_eq!(problems(dir.path(), &format!("\u{feff}{text}")), none);
    }
}

#[test]
fn refused_files() {
    let dir = tempdir().unwrap();
    let whole = |text: &str| text.to_string();
    let a = |rest: &str| with("dep", &format!(r#"{{"name": "a", {rest}}}"#));
    for (text, message) in [
        (whole(""), "EOF"),
        (whole("{bad"), "key must be a string"),
        (format!("{EMPTY}x"), "trailing characters"),
        (whole("[]"), "value is not a JSON object"),
        (whole(r#"{"packages": []}"#), "Missing configVersion entry"),
        (whole(r#"{"configVersion": 2}"#), "Missing packages list"),
        (
            whole(r#"{"configVersion": 2, "packages": {}}"#),
            "packages is not a JSON array",
        ),
        (
            whole(r#"{"configVersion": "2", "packages": []}"#),
            "configVersion is not a JSON int",
        ),
        (
            whole(r#"{"configVersion": 2.0, "packages": []}"#),
            "configVersion is not a JSON int",
        ),
        (
            whole(r#"{"configVersion": 3, "packages": []}"#),
            "configVersion 3 must be 2",
        ),
        (
            whole(r#"{"configVersion": -1, "packages": []}"#),
            "configVersion -1 must be 2",
        ),
        (with("dep", "\"x\""), "package entry is not a JSON object"),
        (with("dep", r#"{"rootUri": "a"}"#), "Missing name entry"),
        (with("dep", r#"{"name": "a"}"#), "Missing rootUri entry"),
        (
            with("dep", r#"{"name": 3, "rootUri": "a"}"#),
            "name is not a JSON string",
        ),
        (a(r#""rootUri": 3"#), "rootUri of package a is not a JSON"),
        (
            a(r#""rootUri": "a", "packageUri": null"#),
            "packageUri of package a is not a JSON string",
        ),
        (
            a(r#""rootUri": "a", "languageVersion": 3.6"#),
            "languageVersion of package a is not a JSON string",
        ),
        (
            with("dep", r#"{"name": "dep", "rootUri": "zz"}"#),
            "Duplicate package name 'dep'",
        ),
        (
            with("dep", r#"{"name": "a b", "rootUri": "a"}"#),
            "Not a valid package name",
        ),
        (
            with("dep", r#"{"name": "...", "rootUri": "a"}"#),
            "Not a valid package name",
        ),
        (
            with("dep", r#"{"name": "", "rootUri": "a"}"#),
            "Not a valid package name",
        ),
        (a(r#""rootUri": "a?x""#), "no query or fragment"),
        (a(r#""rootUri": "a?""#), "no query or fragment"),
        (a(r#""rootUri": "a#x""#), "no query or fragment"),
        (a(r#""rootUri": "package:a/""#), "Must not be a package URI"),
        (a(r#""rootUri": "::a""#), "Invalid scheme"),
        (a(r#""rootUri": "http://x:y/""#), "invalid port number"),
        (
            a(r#""rootUri": "a", "packageUri": "lib/?q""#),
            "no query or fragment",
        ),
        (
            a(r#""rootUri": "a", "packageUri": "/lib/""#),
            "not below the package root",
        ),
        (
            a(r#""rootUri": "a", "packageUri": "../b/""#),
            "not below the package root",
        ),
        (
            a(r#""rootUri": "a", "languageVersion": "abc""#),
            "Missing '.'",
        ),
        (
            a(r#""rootUri": "a", "languageVersion": "3.6.1""#),
            "Not a language version",
        ),
        (
            a(r#""rootUri": "a", "languageVersion": " 3.6""#),
            "Not a language version",
        ),
        (
            a(r#""rootUri": "a", "languageVersion": "3.06""#),
            "Leading zero not allowed",
        ),
        (
            a(r#""rootUri": "a", "languageVersion": "2147483648.1""#),
            "Number too large",
        ),
        (
            a(r#""rootUri": "a"}, {"name": "b", "rootUri": "a/""#),
            "have the same root directory",
        ),
        (
            a(r#""rootUri": "a"}, {"name": "b", "rootUri": "%61""#),
            "have the same root directory",
        ),
        (
            a(r#""rootUri": "a", "packageUri": "in/lib/"}, {"name": "b", "rootUri": "a/in""#),
            "Package b is inside the root of package a",
        ),
    ] {
        let found = problems(dir.path(), &text);
        assert!(
            found.iter().any(|e| {
                e.contains("packages.json: Problem in packages configuration file: ")
                    && e.contains(message)
            }),
            "{message}: {found:?}: {text}"
        );
    }
    let found = problems(
        dir.path(),
        &a(r#""rootUri": "a?x", "languageVersion": "x""#),
    );
    assert!(found.len() > 1, "each error is there: {found:?}");
}

/// The folder that `rootUri` and `packageUri` name.
#[test]
fn folders_of_a_package() {
    let (_temporary, root, _) = project("3.6.2");
    let folder = |entry: &str| {
        let text = format!(r#"{{"configVersion": 2, "packages": [{{"name": "dep", {entry}}}]}}"#);
        write(&root, "packages.json", &text);
        let config = PackageConfig::load_valid(&root.join("packages.json")).unwrap();
        config.package_dirs[0].1.clone()
    };
    for (root_uri, name) in [
        ("dep", "dep"),
        ("dep/", "dep"),
        ("./dep/.", "dep"),
        ("x/../dep", "dep"),
        ("d%65p", "dep"),
        ("d ep", "d ep"),
        ("d%20ep", "d ep"),
        ("dep ", "dep "),
        (" dep", " dep"),
        ("d%25ep", "d%ep"),
    ] {
        let found = folder(&format!(r#""rootUri": "{root_uri}", "packageUri": "lib/""#));
        assert_eq!(found, root.join(name).join("lib"), "{root_uri:?}");
    }
    for (package_uri, name) in [
        ("lib", "dep/lib"),
        ("%6cib/", "dep/lib"),
        ("../%64ep/lib/", "dep/lib"),
        ("li b", "dep/li b"),
        ("lib ", "dep/lib "),
        ("", "dep"),
        (".", "dep"),
    ] {
        let found = folder(&format!(
            r#""rootUri": "dep", "packageUri": "{package_uri}""#
        ));
        assert_eq!(found, root.join(name), "{package_uri:?}");
    }
    assert_eq!(folder(r#""rootUri": "dep""#), root.join("dep"));
}

/// A compilation reports each problem of the file, whatever the program imports. `dart
/// analyze` goes on without packages.
#[test]
fn a_bad_file_stops_a_compilation() {
    let (_temporary, root, mut sdk) = project("3.6.2");
    write(&root, "dep/lib/dep.dart", "int one = 1;");
    write(&root, "main.dart", IMPORTS_DEP);
    write(&root, "plain.dart", PLAIN);
    let duplicate = with("dep", r#"{"name": "dep", "rootUri": "zz"}"#);
    write(&root, "duplicate.json", &duplicate);
    write(&root, "bad.json", "{bad");
    let plain = root.join("plain.dart");
    for name in ["duplicate.json", "bad.json"] {
        let (_, errors) = compiled(&plain, &sdk, Some(&root.join(name)));
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains(&format!("{name}: Problem in packages configuration file: ")));
    }
    let (_, errors) = compiled(&plain, &sdk, Some(&root.join("none.json")));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("could not read "), "{errors:?}");

    // The reader of 3.12 does not know the versions before 2.
    write(
        &root,
        "old.json",
        &with("dep", "").replace("\": 2", "\": 1"),
    );
    let old = root.join("old.json");
    let (_, errors) = compiled(&root.join("main.dart"), &sdk, Some(&old));
    assert!(errors.is_empty(), "{errors:?}");
    for (version, accepted) in [("3.11.6", true), ("3.12.0", false), ("3.14.5", false)] {
        let (_newer, _, newer) = project(version);
        let (_, errors) = compiled(&plain, &newer, Some(&old));
        let refused =
            errors.len() == 1 && errors[0].ends_with("Configuration version 1: Must be 2");
        assert!(
            if accepted { errors.is_empty() } else { refused },
            "{version}: {errors:?}"
        );
    }

    sdk.libraries_by_uri = false;
    let (_, errors) = compiled(&plain, &sdk, Some(&root.join("duplicate.json")));
    assert!(errors.is_empty(), "{errors:?}");
    let (program, _) = compiled(
        &root.join("main.dart"),
        &sdk,
        Some(&root.join("duplicate.json")),
    );
    assert!(
        program
            .libraries
            .iter()
            .all(|l| l.uri != "package:dep/dep.dart" || l.units.is_empty())
    );
}

/// The only test here that changes the current directory of the process: the others give
/// absolute paths.
#[test]
fn the_configuration_of_a_program() {
    let (_temporary, root, sdk) = project("3.6.2");
    write(&root, "dep/lib/dep.dart", "int one = 1;");
    write(&root, "packages.json", &with("dep", ""));
    write(&root, "main.dart", IMPORTS_DEP);
    let app = "app/.dart_tool/package_config.json";
    write(&root, app, &with("../../dep", ""));
    write(&root, "app/bin/main.dart", IMPORTS_DEP);
    write(&root, "app/main.dart", IMPORTS_DEP);
    write(&root, "other/.dart_tool/package_config.json", EMPTY);
    write(&root, "free/main.dart", IMPORTS_DEP);
    let errors = |at: &str, entry: &str, packages: Option<&str>| -> usize {
        std::env::set_current_dir(root.join(at)).unwrap();
        compiled(Path::new(entry), &sdk, packages.map(Path::new))
            .1
            .len()
    };
    for (at, entry, packages) in [
        // `--packages` with the name of the file alone.
        ("", "main.dart", Some("packages.json")),
        ("free", "main.dart", Some("../packages.json")),
        // The configuration is above the current directory.
        ("app/bin", "main.dart", None),
        ("app/bin", "./main.dart", None),
        ("app/bin", "../main.dart", None),
        // It is above the program, not above the current directory.
        ("other", "../app/bin/main.dart", None),
        ("", "other/../app/bin/main.dart", None),
    ] {
        assert_eq!(errors(at, entry, packages), 0, "{at}: {entry}");
    }
    for (at, entry) in [
        ("free", "main.dart"),
        ("app", "../free/main.dart"),
        // The path goes through `app`, and the program is not in it.
        ("", "app/../free/main.dart"),
    ] {
        assert_ne!(errors(at, entry, None), 0, "{at}: {entry}");
    }
    assert_eq!(
        PackageConfig::discover(Path::new("app/bin/main.dart")),
        Some(root.join(app))
    );
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
}

/// `rootUri` starts at the folder in the text of the path, not at the target of a link.
#[cfg(unix)]
#[test]
fn a_configuration_behind_a_link() {
    let (_temporary, root, _) = project("3.6.2");
    write(&root, "dep/lib/dep.dart", "int one = 1;");
    write(&root, "real/x/dep/lib/dep.dart", "int one = 2;");
    let config = with("../../dep", "");
    write(&root, "real/x/app/.dart_tool/package_config.json", &config);
    std::os::unix::fs::symlink(root.join("real/x/app"), root.join("link")).unwrap();
    for (entry, folder) in [
        ("link/main.dart", "dep/lib"),
        ("real/x/app/main.dart", "real/x/dep/lib"),
    ] {
        let found = PackageConfig::discover(&root.join(entry)).unwrap();
        let config = PackageConfig::load_valid(&found).unwrap();
        assert_eq!(config.package_dirs[0].1, root.join(folder), "{entry}");
    }
}

/// The package of a file when the folders nest: the outermost public directory, and
/// without one the innermost root.
#[test]
fn the_package_of_a_file_in_nested_packages() {
    let (_temporary, root, mut sdk) = project("3.14.5");
    let inner = |folder: &str| {
        format!(
            r#"{{"name": "inner", "rootUri": "../{folder}/", "packageUri": "lib/", "languageVersion": "3.13"}}"#
        )
    };
    let outer = |public: &str| {
        format!(r#"{{"name": "outer", "rootUri": "../"{public}, "languageVersion": "3.6"}}"#)
    };
    let list = |outer: String, inner: String| {
        format!(r#"{{"configVersion": 2, "packages": [{outer}, {inner}]}}"#)
    };
    let public = r#", "packageUri": "lib/""#;
    let in_lib = list(outer(public), inner("lib/n"));
    let in_root = list(outer(public), inner("n"));
    let without_public = list(outer(""), inner("n"));
    let mut entry = |config: &str, file: &str, by_uri: bool| {
        write(&root, ".dart_tool/package_config.json", config);
        write(&root, file, PLAIN);
        sdk.libraries_by_uri = by_uri;
        let (program, errors) = compiled(&root.join(file), &sdk, None);
        assert!(errors.is_empty(), "{file}: {errors:?}");
        let library = program.library(program.entry.unwrap());
        let uri = library.uri.clone();
        (uri, library.features.version().to_string())
    };
    let named = |uri: &str, version: &str| (uri.to_string(), version.to_string());
    let file = |path: &str| {
        url::Url::from_file_path(root.join(path))
            .unwrap()
            .to_string()
    };
    for (config, path, uri, version) in [
        (
            &in_lib,
            "lib/n/lib/a.dart",
            "package:outer/n/lib/a.dart",
            "3.6",
        ),
        (
            &in_lib,
            "lib/n/bin/a.dart",
            "package:outer/n/bin/a.dart",
            "3.6",
        ),
        (&in_root, "n/lib/a.dart", "package:inner/a.dart", "3.13"),
        (
            &without_public,
            "n/lib/a.dart",
            "package:outer/n/lib/a.dart",
            "3.6",
        ),
        (
            &without_public,
            "n/bin/a.dart",
            "package:outer/n/bin/a.dart",
            "3.6",
        ),
    ] {
        assert_eq!(entry(config, path, true), named(uri, version), "{path}");
    }
    let bin = file("n/bin/a.dart");
    assert_eq!(entry(&in_root, "n/bin/a.dart", true), named(&bin, "3.13"));
    // `dart analyze` takes the innermost public directory.
    assert_eq!(
        entry(&in_lib, "lib/n/lib/a.dart", false),
        named("package:inner/a.dart", "3.13")
    );
}

/// A library that a program imports is of the package in the address, whatever the
/// spelling, also in the public directory of another package.
#[test]
fn the_package_of_an_import_in_nested_packages() {
    let (_temporary, root, sdk) = project("3.14.5");
    let config = r#"{"configVersion": 2, "packages": [
        {"name": "outer", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.6"},
        {"name": "inner", "rootUri": "../lib/n/", "packageUri": "lib/", "languageVersion": "3.13"}]}"#;
    write(&root, ".dart_tool/package_config.json", config);
    write(&root, "lib/n/lib/a b.dart", "");
    for (import, uri, version) in [
        ("package:inner/a b.dart", "package:inner/a b.dart", "3.13"),
        ("package:inner/a%20b.dart", "package:inner/a b.dart", "3.13"),
        (
            "package:outer/n/lib/a%20b.dart",
            "package:outer/n/lib/a b.dart",
            "3.6",
        ),
    ] {
        write(
            &root,
            "bin/main.dart",
            &format!("import '{import}';\nvoid main() {{}}"),
        );
        let (program, errors) = compiled(&root.join("bin/main.dart"), &sdk, None);
        assert!(errors.is_empty(), "{import}: {errors:?}");
        let found = program.libraries.iter().find(|l| l.uri == uri);
        let found = found.unwrap_or_else(|| panic!("{import}: no {uri}"));
        assert_eq!(found.features.version().to_string(), version, "{import}");
    }
}

/// The package of a program is the one around the text of its path: a link is not
/// followed, neither in the path nor in `rootUri`.
#[cfg(unix)]
#[test]
fn the_package_of_a_program_behind_a_link() {
    let (_temporary, root, sdk) = project("3.14.5");
    let config = r#"{"configVersion": 2, "packages": [
        {"name": "outer", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.6"},
        {"name": "inner", "rootUri": "../alias/", "packageUri": "lib/", "languageVersion": "3.13"}]}"#;
    write(&root, ".dart_tool/package_config.json", config);
    write(&root, "lib/n/lib/main.dart", PLAIN);
    write(&root, "lib/n/bin/main.dart", PLAIN);
    std::os::unix::fs::symlink("lib/n", root.join("alias")).unwrap();
    let bin = url::Url::from_file_path(root.join("lib/n/bin/main.dart")).unwrap();
    for (entry, uri, version) in [
        ("alias/lib/main.dart", "package:inner/main.dart", "3.13"),
        (
            "lib/n/lib/main.dart",
            "package:outer/n/lib/main.dart",
            "3.6",
        ),
        ("alias/bin/main.dart", bin.as_str(), "3.13"),
        (
            "lib/n/bin/main.dart",
            "package:outer/n/bin/main.dart",
            "3.6",
        ),
    ] {
        let (program, errors) = compiled(&root.join(entry), &sdk, None);
        assert!(errors.is_empty(), "{entry}: {errors:?}");
        let library = program.library(program.entry.unwrap());
        assert_eq!(library.uri, uri, "{entry}");
        assert_eq!(library.features.version().to_string(), version, "{entry}");
    }
}

/// A `file:` address without a `/` starts at the root of the disk.
#[cfg(unix)]
#[test]
fn a_file_address_starts_at_the_root_of_the_disk() {
    let dir = tempdir().unwrap();
    for root_uri in [
        "file:dep",
        "FILE:dep",
        "file:/dep",
        "file:./dep",
        "file:../dep",
    ] {
        let text = with(
            root_uri,
            r#"{"name": "b", "rootUri": "/dep/", "packageUri": "lib/"}"#,
        );
        let found = problems(dir.path(), &text);
        let message = "have the same root directory: file:///dep/";
        assert!(
            found.len() == 1 && found[0].ends_with(message),
            "{root_uri}: {found:?}"
        );
    }
}

/// A version that the compiler does not know is an error of the libraries of the package.
#[test]
fn versions_of_a_package_that_a_program_uses() {
    let (_temporary, root, mut sdk) = project("3.6.2");
    write(&root, "dep/lib/dep.dart", "int one = 1;");
    write(&root, "main.dart", IMPORTS_DEP);
    let mut errors = |version: &str, by_uri: bool| {
        let text = with("dep", "").replace("3.6", version);
        write(&root, "packages.json", &text);
        sdk.libraries_by_uri = by_uri;
        let file = root.join("packages.json");
        compiled(&root.join("main.dart"), &sdk, Some(&file)).1
    };
    for version in ["2.12", "3.0", "3.6"] {
        assert!(errors(version, true).is_empty(), "{version}");
    }
    for (version, message) in [
        ("2.11", "has language version 2.11, lower than the lowest"),
        ("0.0", "has language version 0.0, lower than the lowest"),
        ("9.1", "has language version 9.1, greater than the latest"),
        ("65536.0", "has language version 65536.0, greater than"),
    ] {
        let found = errors(version, true);
        assert!(
            found.len() == 1 && found[0].contains(message),
            "{version}: {found:?}"
        );
        assert!(errors(version, false).is_empty(), "{version}");
    }
}
