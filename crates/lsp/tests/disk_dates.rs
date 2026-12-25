//! File systems whose dates count whole seconds (HFS+, FAT, some network
//! drives): a file or a folder changed twice within a second keeps its date,
//! and what the server retains may not trust it.
//!
//! The dates are set by hand, so that the tests say the same on any system.

mod common;

use common::Project;
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The date of everything in these tests: one whole second, near enough to the
/// reading. It is a little ahead of the clock because a slow machine must not
/// let the second pass (then the date would be a proof).
fn second() -> SystemTime {
    static SECOND: std::sync::OnceLock<SystemTime> = std::sync::OnceLock::new();
    *SECOND.get_or_init(|| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        UNIX_EPOCH + Duration::from_secs(now.as_secs() + 600)
    })
}

/// Sets the date of `path` (a file or a folder).
fn set_date(path: &Path) {
    let mut options = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_WRITE_ATTRIBUTES; FILE_FLAG_BACKUP_SEMANTICS opens a folder.
        options.access_mode(0x100).custom_flags(0x0200_0000);
    }
    #[cfg(not(windows))]
    options.read(true);
    let file = options.open(path).unwrap();
    file.set_modified(second()).unwrap();
    let date = std::fs::metadata(path).unwrap().modified().unwrap();
    assert_eq!(date, second(), "{}", path.display());
}

/// Writes a file of the project; it and its folder get [`second`].
fn write(p: &Project, relative: &str, text: &str) {
    p.write(relative, text);
    set_date(&p.path(relative));
    set_date(p.path(relative).parent().unwrap());
}

fn references(p: &mut Project, rel: &str, l: u32, c: u32) -> Vec<String> {
    let r = p.in_position(
        "textDocument/references",
        rel,
        l,
        c,
        json!({"context": {"includeDeclaration": false}}),
    );
    let mut found: Vec<String> = r["result"]
        .as_array()
        .unwrap_or_else(|| panic!("{r}"))
        .iter()
        .map(|l| {
            let file = l["uri"].as_str().unwrap().rsplit('/').next().unwrap();
            let start = &l["range"]["start"];
            format!("{file}:{}:{}", start["line"], start["character"])
        })
        .collect();
    found.sort();
    found
}

#[test]
fn a_change_within_the_same_second_is_seen() {
    let mut p = Project::new("disk-dates");
    write(&p, "lib/b.dart", "import 'a.dart';\nint h() => f();\n");
    p.open("lib/a.dart", "int f() => 1;\n");
    set_date(&p.path("lib"));
    assert_eq!(references(&mut p, "lib/a.dart", 0, 4), ["b.dart:1:11"]);
    // The same length and the same date.
    write(&p, "lib/b.dart", "import 'a.dart';\nint h()=> f() ;\n");
    assert_eq!(references(&mut p, "lib/a.dart", 0, 4), ["b.dart:1:10"]);
    // A new file: the folder keeps its date.
    write(&p, "lib/c.dart", "import 'a.dart';\nvar x = f();\n");
    assert_eq!(
        references(&mut p, "lib/a.dart", 0, 4),
        ["b.dart:1:10", "c.dart:1:8"]
    );
    // And a removed one.
    std::fs::remove_file(p.path("lib/b.dart")).unwrap();
    set_date(&p.path("lib"));
    assert_eq!(references(&mut p, "lib/a.dart", 0, 4), ["c.dart:1:8"]);
}

#[test]
fn a_definition_moved_within_the_same_second_is_found() {
    let mut p = Project::new("disk-dates-definition");
    write(&p, "lib/a.dart", "int f() => 1; int g() => 2;\n");
    p.open("lib/b.dart", "import 'a.dart';\nint h() => g();\n");
    set_date(&p.path("lib"));
    let start = |p: &mut Project| -> Value {
        let r = p.in_position("textDocument/definition", "lib/b.dart", 1, 11, json!({}));
        let first = r["result"].get(0).unwrap_or(&r["result"]).clone();
        first["range"]["start"]["character"].clone()
    };
    assert_eq!(start(&mut p), json!(18));
    write(&p, "lib/a.dart", "int g() => 2; int f() => 1;\n");
    assert_eq!(start(&mut p), json!(4));
}

#[test]
fn workspace_symbols_follow_a_change_within_the_same_second() {
    let mut p = Project::new("disk-dates-symbols");
    write(&p, "lib/a.dart", "class Aardvark {}\n");
    let names = |p: &mut Project| -> Vec<String> {
        let r = p.request("workspace/symbol", json!({"query": "Aardv"}));
        let mut names: Vec<String> = r["result"]
            .as_array()
            .unwrap_or_else(|| panic!("{r}"))
            .iter()
            .map(|s| s["name"].as_str().unwrap().to_owned())
            // The match is fuzzy: an installed SDK has names of its own.
            .filter(|name| name.starts_with("Aardv"))
            .collect();
        names.sort();
        names
    };
    assert_eq!(names(&mut p), ["Aardvark"]);
    write(&p, "lib/a.dart", "class Aardvolk {}\n");
    assert_eq!(names(&mut p), ["Aardvolk"]);
    write(&p, "lib/b.dart", "class Aardvark {}\n");
    assert_eq!(names(&mut p), ["Aardvark", "Aardvolk"]);
}
