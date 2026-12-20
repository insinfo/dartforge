//! Checks the port with the tests of esbuild 0.28.2 and with what it writes for
//! generated style sheets (MIT; see `lib/src/third_party/esbuild_css` in ngx_next,
//! which has the same files and how they were made).

use rustc_hash::FxHashMap;
use serde_json::Value;

use super::bundle::{File, Files, Url, bundle};
use super::compat::{Engine, Targets, Version};
use super::lexer::Log;
use super::parser::parse;
use super::printer::print_for_test;

fn read(json: &str) -> Vec<Value> {
    serde_json::from_str(json).expect("the fixture is valid")
}

fn text<'v>(case: &'v Value, key: &str) -> &'v str {
    case[key].as_str().expect(key)
}

/// The differences, and fails when there is one.
fn report(total: usize, wrong: &[String]) {
    assert!(total > 10, "only {total} cases were found");
    assert!(
        wrong.is_empty(),
        "{} of {total} differ:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(25)].join("\n")
    );
}

#[test]
fn prints_what_the_tests_of_esbuild_expect() {
    let cases = read(include_str!("../../tests/css/parser_cases.json"));
    let mut wrong = Vec::new();
    for c in &cases {
        // What the browsers do not have: `nesting`, everything, or the prefixes.
        let lowers = c["lowers"].as_str();
        let (input, expected) = (text(c, "input"), text(c, "expected"));
        let targets = lowers.map(Targets::for_test);
        let mut records = Vec::new();
        let ast = parse(&mut Log::default(), input, targets.as_ref(), &mut records);
        let actual = print_for_test(&ast.rules, &records);
        if actual != expected {
            wrong.push(format!(
                "{lowers:?} {input:?}\n  expected {expected:?}\n  actual   {actual:?}"
            ));
        }
    }
    report(cases.len(), &wrong);
}

/// Style sheets by path.
struct Package {
    contents: FxHashMap<String, String>,
    files: Vec<(String, File)>,
}

impl Package {
    fn load(&mut self, path: &str) -> usize {
        if let Some(i) = self.files.iter().position(|(p, _)| p == path) {
            return i;
        }
        let file = File {
            css: self.contents[path].clone(),
            name: Some(path.to_string()),
            package: path.strip_prefix("node_modules/").unwrap_or("").to_string(),
        };
        self.files.push((path.to_string(), file));
        self.files.len() - 1
    }
}

impl Files for Package {
    fn file(&self, index: usize) -> &File {
        &self.files[index].1
    }

    fn rewrite(&mut self, _: usize, url: &str, _: usize, _: Url) -> String {
        url.to_string()
    }

    fn import(&mut self, from: usize, url: &str, _: usize) -> Option<usize> {
        if url.contains("//") {
            return None;
        }
        let from = self.files[from].0.clone();
        let mut parts: Vec<&str> = from.split('/').collect();
        parts.pop();
        for part in url.split('/') {
            match part {
                "." => {}
                ".." => {
                    parts.pop();
                }
                part => parts.push(part),
            }
        }
        Some(self.load(&parts.join("/")))
    }
}

#[test]
fn bundles_as_esbuild_does() {
    let cases = read(include_str!("../../tests/css/bundle_goldens.json"));
    let total = cases.len();
    let mut wrong = Vec::new();
    for c in cases {
        let mut package = Package {
            contents: serde_json::from_value(c["files"].clone()).expect("files"),
            files: Vec::new(),
        };
        let entry = package.load("a.css");
        let actual = bundle(&mut package, entry, None).css;
        let (name, expected) = (text(&c, "name"), text(&c, "css"));
        if actual.trim_end() != expected.trim_end() {
            wrong.push(format!(
                "{name}\n  expected {expected:?}\n  actual   {actual:?}"
            ));
        }
    }
    report(total, &wrong);
}

#[test]
fn writes_what_browsers_do_not_have_as_esbuild_does() {
    use Engine::{Chrome, Edge, Firefox, Ie, Ios, Opera, Safari};
    let targets = |list: &[(Engine, Version)]| Targets::new(list.to_vec());
    let ng22 = targets(&[
        (Chrome, (119, 0, 0)),
        (Edge, (119, 0, 0)),
        (Firefox, (119, 0, 0)),
        (Safari, (17, 1, 0)),
        (Ios, (17, 1, 0)),
    ]);
    let mid = targets(&[
        (Chrome, (88, 0, 0)),
        (Firefox, (80, 0, 0)),
        (Safari, (14, 0, 0)),
        (Ios, (14, 0, 0)),
    ]);
    let old = targets(&[
        (Chrome, (1, 0, 0)),
        (Edge, (12, 0, 0)),
        (Firefox, (1, 0, 0)),
        (Ie, (8, 0, 0)),
        (Ios, (3, 0, 0)),
        (Opera, (10, 0, 0)),
        (Safari, (1, 0, 0)),
    ]);
    let cases = read(include_str!("../../tests/css/lower_goldens.json"));
    let mut wrong = Vec::new();
    for (i, c) in cases.iter().enumerate() {
        let (name, input) = (text(c, "name"), text(c, "input"));
        for (targets, key) in [(&ng22, "ng22"), (&mid, "mid"), (&old, "old")] {
            let expected = text(c, key);
            let filter = crate::codegen::lowering::LoweringFilter::new(targets);
            let plain = |targets| super::lowered(input, targets);
            if plain(Some(targets)) != plain(None) && !filter.matches(input) {
                wrong.push(format!("{i} for {targets} is not found by the filter"));
            }
            let mut package = Package {
                contents: std::iter::once((name.to_string(), input.to_string())).collect(),
                files: Vec::new(),
            };
            let entry = package.load(name);
            let actual = bundle(&mut package, entry, Some(targets)).css;
            if actual.trim_end() != expected.trim_end() {
                let line = actual
                    .lines()
                    .zip(expected.lines())
                    .find(|(a, b)| a != b)
                    .unwrap_or(("", "another length"));
                wrong.push(format!(
                    "{i} for {targets}\n  expected {:?}\n  actual   {:?}",
                    line.1, line.0
                ));
            }
        }
    }
    report(cases.len(), &wrong);
}
