//! The `versions` of `native_sdk/libraries.json` follow what our copies of the
//! library change. A copy is written against the reference SDK; for a later one the
//! list `take` names the declarations that are ours there. A change of a copy that no
//! list names would leave the later SDK with the official declaration, and a name that
//! the copy lost stops the load of its library. Only the reference SDK is needed.

use dartforge_elements::sdk::{SdkLayout, SdkVersion};
use dartforge_elements::sdk_symbols::declaration_texts;
use dartforge_frontend::{LanguageVersion, LibraryFeatures};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The SDK that the copies are written against.
const REFERENCE: LanguageVersion = LanguageVersion::new(3, 6);

fn overlay() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native_sdk")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn texts(path: &Path, version: LanguageVersion) -> BTreeMap<String, String> {
    declaration_texts(&read(path), LibraryFeatures::new(version, &[]))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn strings(part: &Value, key: &str) -> Vec<String> {
    part.get(key).map_or(Vec::new(), |list| {
        serde_json::from_value(list.clone()).unwrap_or_else(|e| panic!("{key}: {e}"))
    })
}

/// The declarations kept as the later SDK writes them, with the reason of each.
fn left(part: &Value) -> BTreeMap<String, String> {
    part.get("leave").map_or(BTreeMap::new(), |map| {
        serde_json::from_value(map.clone()).unwrap_or_else(|e| panic!("leave: {e}"))
    })
}

/// Whether `names` has the declaration, or the whole class that it is a member of.
fn has(names: &BTreeSet<String>, name: &str) -> bool {
    names.contains(name) || (name.split_once('.')).is_some_and(|(class, _)| names.contains(class))
}

/// What is wrong in the lists of `json`; `sdk` is the library of the reference SDK,
/// without which only the names are looked up.
fn problems(json: &Value, overlay: &Path, sdk: Option<&Path>) -> Vec<String> {
    let mut out = Vec::new();
    for (target, section) in json.as_object().expect("an object") {
        let Some(versions) = section.get("versions").and_then(Value::as_object) else {
            continue;
        };
        for (version, own) in versions {
            let language = LanguageVersion::parse(version).expect("a version");
            let place = format!("{target}.versions.\"{version}\"");
            let lists = own["replaces"].as_object().expect("replaces");
            let whole: BTreeMap<String, String> = own.get("whole").map_or(BTreeMap::new(), |map| {
                serde_json::from_value(map.clone()).expect("whole")
            });
            for (file, ours) in section["replaces"].as_object().expect("replaces") {
                let ours = ours.as_str().expect("the reference takes whole files");
                match (lists.get(file), whole.get(file)) {
                    (None, None) => out.push(format!(
                        "{place} says nothing of \"{file}\", which our {ours} replaces: add to \
                         `replaces` {{\"from\": \"{ours}\", \"take\": [the declarations that are \
                         ours]}}, or to `whole` the file with the reason why all of it serves {version}"
                    )),
                    (Some(_), Some(_)) => {
                        out.push(format!("{place} has \"{file}\" in `replaces` and in `whole`"))
                    }
                    _ => {}
                }
            }
            for file in whole
                .keys()
                .filter(|f| section["replaces"].get(*f).is_none())
            {
                out.push(format!(
                    "{place}.whole has \"{file}\", which nothing replaces: take it out"
                ));
            }
            for (file, parts) in lists {
                if parts.is_string() || parts.is_null() {
                    continue;
                }
                let place = format!("{place}.replaces[\"{file}\"]");
                let one = std::slice::from_ref(parts);
                let parts = parts.as_array().map_or(one, Vec::as_slice);
                let (mut named, mut leave) = (BTreeSet::new(), BTreeMap::new());
                for part in parts {
                    let take = strings(part, "take");
                    if let Some(from) = part.get("from").and_then(Value::as_str) {
                        let version = if from.starts_with(version.as_str()) {
                            language
                        } else {
                            REFERENCE
                        };
                        let there = texts(&overlay.join(from), version);
                        for name in take.iter().filter(|n| !there.contains_key(*n)) {
                            out.push(format!(
                                "{place}: our {from} no longer has {name}: take it out of `take`"
                            ));
                        }
                    }
                    named.extend(take);
                    named.extend(strings(part, "remove"));
                    leave.extend(left(part));
                }
                let ours = section["replaces"].get(file).and_then(Value::as_str);
                let (Some(ours), Some(sdk)) = (ours, sdk) else {
                    continue;
                };
                let official = texts(&sdk.join(file), REFERENCE);
                let changed: BTreeSet<String> = texts(&overlay.join(ours), REFERENCE)
                    .into_iter()
                    .filter(|(name, text)| official.get(name) != Some(text))
                    .map(|(name, _)| name)
                    .collect();
                for name in changed
                    .iter()
                    .filter(|n| !has(&named, n) && !leave.contains_key(*n))
                {
                    out.push(format!(
                        "{place}: our {ours} changes {name} and {version} would not get it: add \
                         \"{name}\" to `take`, or to `leave` with the reason why {version} keeps its own"
                    ));
                }
                for (name, why) in &leave {
                    if !changed.contains(name) || has(&named, name) {
                        out.push(format!(
                            "{place}: `leave` has {name}, which our {ours} does not change or which \
                             another list names: take it out"
                        ));
                    } else if why.trim().is_empty() {
                        out.push(format!("{place}: `leave` has {name} without a reason"));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn the_lists_of_later_sdks_follow_our_library() {
    let json = serde_json::from_str(&read(&overlay().join("libraries.json"))).expect("JSON");
    let sdk = SdkLayout::discover()
        .filter(|lib| SdkVersion::of_lib(lib).is_some_and(|v| v.language == REFERENCE));
    if sdk.is_none() {
        eprintln!("no Dart {REFERENCE} here: only the names are looked up");
    }
    let problems = problems(&json, &overlay(), sdk.as_deref());
    assert!(
        problems.is_empty(),
        "native_sdk/libraries.json:\n{}",
        problems.join("\n")
    );
}

/// Each way of falling behind is reported with the name and what to do.
#[test]
fn a_list_that_fell_behind_says_what_to_add() {
    let dir = tempfile::tempdir().expect("a directory");
    let (sdk, ours) = (dir.path().join("sdk"), dir.path().join("ours"));
    for (at, text) in [
        (&sdk, "class A { a() => 1; b() => 1; c() => 1; }\nd() => 1;"),
        (
            &ours,
            "class A { a() => 2; b() => 2; c( ) => 1; /* c */ e() => 2; }\nd() => 1;",
        ),
    ] {
        std::fs::create_dir(at).expect("a directory");
        for file in ["x.dart", "y.dart"] {
            std::fs::write(at.join(file), text).expect("a file");
        }
    }
    let check = |replaces: Value, whole: Value| {
        let json = serde_json::json!({"t": {
            "replaces": {"x.dart": "x.dart", "y.dart": "y.dart"},
            "versions": {"3.14": {"replaces": replaces, "whole": whole}},
        }});
        problems(&json, &ours, Some(&sdk))
    };
    let whole = serde_json::json!({"y.dart": "the same in both"});
    let part = |take: &[&str], leave: Value| serde_json::json!({"x.dart": {"from": "x.dart", "take": take, "leave": leave}});
    let found = check(
        part(&["A.a", "A.e"], serde_json::json!({"A.b": "why"})),
        whole.clone(),
    );
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(
        check(part(&["A"], serde_json::json!({})), whole.clone()),
        Vec::<String>::new()
    );

    let found = check(
        part(&["A.a", "A.gone"], serde_json::json!({"A.c": "why"})),
        whole,
    );
    for (text, count) in [
        ("no longer has A.gone: take it out of `take`", 1),
        (
            "changes A.b and 3.14 would not get it: add \"A.b\" to `take`",
            1,
        ),
        ("add \"A.e\" to `take`", 1),
        ("`leave` has A.c, which our x.dart does not change", 1),
        ("", 4),
    ] {
        assert_eq!(
            found.iter().filter(|p| p.contains(text)).count(),
            count,
            "{text}: {found:#?}"
        );
    }
    let found = check(part(&["A"], serde_json::json!({})), serde_json::json!({}));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("says nothing of \"y.dart\""),
        "{found:#?}"
    );
}
