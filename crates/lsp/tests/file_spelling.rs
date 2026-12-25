//! A file name with an accent has two spellings: `ã` in one code point (NFC)
//! and `a` with a combining tilde (NFD). macOS opens the same file by both,
//! and HFS+ lists the second whatever was asked for; on the other systems they
//! are two files. The tests ask the disk which case it is.

mod common;

use common::Project;
use serde_json::{Value, json};

const NFC: &str = "a\u{e7}\u{e3}o";
const NFD: &str = "ac\u{327}a\u{303}o";

fn did_open(p: &mut Project, relative: &str, text: &str) {
    p.server.receive(
        json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
            "textDocument": {"uri": p.uri(relative), "languageId": "dart", "version": 1, "text": text}
        }}),
    );
    p.server.pump();
}

/// `line` of each location, by URI, in order.
fn locations(result: &Value) -> Vec<(String, u64)> {
    let list = match result {
        Value::Array(list) => list.clone(),
        one => vec![one.clone()],
    };
    let mut found: Vec<_> = list
        .iter()
        .map(|l| {
            let uri = l["uri"].as_str().or(l["targetUri"].as_str());
            let range = l.get("range").unwrap_or(&l["targetSelectionRange"]);
            (
                uri.unwrap_or_else(|| panic!("{result}")).to_owned(),
                range["start"]["line"].as_u64().unwrap(),
            )
        })
        .collect();
    found.sort();
    found
}

fn references(p: &mut Project, relative: &str, line: u32, column: u32) -> Vec<(String, u64)> {
    let r = p.in_position(
        "textDocument/references",
        relative,
        line,
        column,
        json!({"context": {"includeDeclaration": true}}),
    );
    locations(&r["result"])
}

/// (the name the file is created with, the one the editor and the import use)
const CASES: [(&str, &str); 2] = [(NFC, NFD), (NFD, NFC)];

#[test]
fn a_document_opened_by_the_other_spelling_is_the_file_on_disk() {
    for (created, other) in CASES {
        let mut p = Project::new(&format!("spelling-file-{}", created.len()));
        p.write(&format!("lib/{created}.dart"), "int f() => 1;\n");
        let doc = format!("lib/{other}.dart");
        if !p.path(&doc).exists() {
            continue; // two files: `two_files_stay_two`
        }
        p.write(
            "lib/main.dart",
            &format!("import '{other}.dart';\nint g() => f();\n"),
        );
        // The disk has `f` on line 0, the editor on line 1.
        did_open(&mut p, &doc, "// edited\nint f() => 1;\n");
        let expected = vec![(p.uri(&doc), 1), (p.uri("lib/main.dart"), 1)];
        let mut expected_sorted = expected.clone();
        expected_sorted.sort();
        assert_eq!(references(&mut p, &doc, 1, 4), expected_sorted);

        let text = std::fs::read_to_string(p.path("lib/main.dart")).unwrap();
        did_open(&mut p, "lib/main.dart", &text);
        assert_eq!(references(&mut p, "lib/main.dart", 1, 11), expected_sorted);
        let r = p.in_position("textDocument/definition", "lib/main.dart", 1, 11, json!({}));
        assert_eq!(locations(&r["result"]), [(p.uri(&doc), 1)], "{r}");

        let r = p.in_position(
            "textDocument/rename",
            &doc,
            1,
            4,
            json!({"newName": "renamed"}),
        );
        let mut changed: Vec<String> = r["result"]["changes"]
            .as_object()
            .unwrap_or_else(|| panic!("{r}"))
            .keys()
            .cloned()
            .collect();
        changed.sort();
        let mut files: Vec<String> = expected.into_iter().map(|(uri, _)| uri).collect();
        files.sort();
        assert_eq!(changed, files);

        // An edit goes to the same document; closed, the disk's text is back.
        p.change(&doc, 2, "// edited\n// twice\nint f() => 1;\n");
        let r = p.in_position("textDocument/definition", "lib/main.dart", 1, 11, json!({}));
        assert_eq!(locations(&r["result"]), [(p.uri(&doc), 2)], "{r}");
        p.server.receive(
            json!({"jsonrpc": "2.0", "method": "textDocument/didClose", "params": {
                "textDocument": {"uri": p.uri(&doc)}
            }}),
        );
        p.server.pump();
        let r = p.in_position("textDocument/definition", "lib/main.dart", 1, 11, json!({}));
        assert_eq!(locations(&r["result"])[0].1, 0, "{r}");
    }
}

#[test]
fn an_import_by_the_other_spelling_is_the_same_library() {
    for (created, other) in CASES {
        let mut p = Project::new(&format!("spelling-import-{}", created.len()));
        p.write(&format!("lib/{created}/c.dart"), "class C {}\n");
        if !p.path(&format!("lib/{other}/c.dart")).exists() {
            continue;
        }
        // One class, reached by both spellings of its folder.
        p.write(
            "lib/one.dart",
            &format!("import '{created}/c.dart';\nC make() => C();\n"),
        );
        p.write(
            "lib/two.dart",
            &format!(
                "import 'one.dart';\nimport 'package:projeto/{other}/c.dart';\nC c = make();\n"
            ),
        );
        let text = std::fs::read_to_string(p.path("lib/two.dart")).unwrap();
        did_open(&mut p, "lib/two.dart", &text);
        let uses = references(&mut p, "lib/two.dart", 2, 0);
        let lines: Vec<_> = uses
            .iter()
            .map(|(uri, line)| (uri.rsplit('/').next().unwrap(), *line))
            .collect();
        assert_eq!(
            lines,
            [
                ("c.dart", 0),
                ("one.dart", 1),
                ("one.dart", 1),
                ("two.dart", 2)
            ],
            "{uses:?}"
        );
        // Not "a value of type 'C' can't be assigned to a variable of type 'C'".
        let messages = p
            .server
            .await_diagnostics(std::time::Duration::from_secs(120));
        for m in &messages {
            let list = m["params"]["diagnostics"].as_array();
            assert!(list.is_none_or(|l| l.is_empty()), "{m}");
        }
    }
}

#[test]
fn a_part_by_the_other_spelling_belongs_to_its_library() {
    for (created, other) in CASES {
        let mut p = Project::new(&format!("spelling-part-{}", created.len()));
        p.write(&format!("lib/{created}.dart"), "");
        if !p.path(&format!("lib/{other}.dart")).exists() {
            continue;
        }
        p.write(
            &format!("lib/{created}.dart"),
            &format!("part '{other}_p.dart';\nint f() => g();\n"),
        );
        p.write(
            &format!("lib/{created}_p.dart"),
            &format!("part of '{other}.dart';\nint g() => 1;\n"),
        );
        let part = format!("lib/{other}_p.dart");
        let text = std::fs::read_to_string(p.path(&part)).unwrap();
        did_open(&mut p, &part, &text);
        let uses = references(&mut p, &part, 1, 4);
        assert_eq!(
            uses.iter().map(|u| u.1).collect::<Vec<_>>(),
            [1, 1],
            "{uses:?}"
        );
        assert!(uses.iter().any(|(uri, _)| *uri == p.uri(&part)), "{uses:?}");
    }
}

#[test]
fn a_document_opened_before_its_file_exists_becomes_it() {
    for (created, other) in CASES {
        let mut p = Project::new(&format!("spelling-new-{}", created.len()));
        let doc = format!("lib/{other}.dart");
        did_open(&mut p, &doc, "// new\nint f() => 1;\n");
        // Saved by a program that uses the other spelling.
        p.write(&format!("lib/{created}.dart"), "int f() => 1;\n");
        if !p.path(&doc).exists() {
            continue;
        }
        p.write(
            "lib/main.dart",
            &format!("import '{created}.dart';\nint g() => f();\n"),
        );
        let mut expected = vec![(p.uri(&doc), 1), (p.uri("lib/main.dart"), 1)];
        expected.sort();
        assert_eq!(references(&mut p, &doc, 1, 4), expected);
    }
}

/// Where the disk has both names, they are two files with two declarations.
#[test]
fn two_files_stay_two() {
    let mut p = Project::new("spelling-two");
    p.write(&format!("lib/{NFC}.dart"), "int f() => 1;\n");
    if p.path(&format!("lib/{NFD}.dart")).exists() {
        return;
    }
    p.write(&format!("lib/{NFD}.dart"), "int f() => 2;\n");
    for (i, name) in [NFC, NFD].into_iter().enumerate() {
        p.write(
            &format!("lib/m{i}.dart"),
            &format!("import '{name}.dart';\nint g() => f();\n"),
        );
    }
    for (i, name) in [NFC, NFD].into_iter().enumerate() {
        let doc = format!("lib/{name}.dart");
        did_open(&mut p, &doc, "int f() => 1;\n");
        let mut expected = vec![(p.uri(&doc), 0), (p.uri(&format!("lib/m{i}.dart")), 1)];
        expected.sort();
        assert_eq!(references(&mut p, &doc, 0, 4), expected);
    }
}
