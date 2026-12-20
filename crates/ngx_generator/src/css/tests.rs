//! Checks the port with the fixtures of the tests of the official port
//! (`test/third_party/esbuild_css/fixtures` in ngx_next): the tests of esbuild
//! 0.28.2 and what esbuild writes for generated style sheets, minified or not, with
//! their source mappings.

use rustc_hash::FxHashMap;
use serde_json::Value;

use super::bundle::{Bundle, BundleOptions, File, Files, Url, bundle};
use super::compat::{Engine, Targets, Version};
use super::lexer::Log;
use super::parser::{Options, parse};
use super::printer::{LegalComments, print_for_test};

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

/// Prints as the tests of esbuild do.
fn print(input: &str, targets: Option<&Targets>, mangle: bool, minify: bool) -> String {
    let mut records = Vec::new();
    let options = Options {
        targets,
        minify_syntax: mangle,
        minify_whitespace: minify,
    };
    let ast = parse(&mut Log::default(), input, options, &mut records);
    print_for_test(&ast.rules, &records, minify)
}

#[test]
fn prints_what_the_tests_of_esbuild_expect() {
    let cases = read(include_str!("../../tests/css/css_parser_test_cases.json"));
    let mut wrong = Vec::new();
    for c in &cases {
        let kind = text(c, "kind");
        let (input, expected) = (text(c, "input"), text(c, "expected"));
        let actual = print(
            input,
            None,
            kind.contains("Mangle"),
            kind.ends_with("Minify"),
        );
        if actual != expected {
            wrong.push(format!(
                "{kind} {input:?}\n  expected {expected:?}\n  actual   {actual:?}"
            ));
        }
    }
    report(cases.len(), &wrong);
}

#[test]
fn prints_what_the_tests_of_esbuild_expect_for_older_browsers() {
    let cases = read(include_str!(
        "../../tests/css/css_parser_test_lower_cases.json"
    ));
    let mut wrong = Vec::new();
    for c in &cases {
        let kind = text(c, "kind");
        let (input, expected) = (text(c, "input"), text(c, "expected"));
        let lowers = if kind == "expectPrintedWithAllPrefixes" {
            "prefixes"
        } else if c["features"].as_str() == Some("nesting") {
            "nesting"
        } else {
            "all"
        };
        let targets = Targets::for_test(lowers);
        let (mangle, minify) = (kind.ends_with("Mangle"), kind.ends_with("Minify"));
        let actual = print(input, Some(&targets), mangle, minify);
        if actual != expected {
            wrong.push(format!(
                "{kind} {input:?}\n  expected {expected:?}\n  actual   {actual:?}"
            ));
        }
    }
    report(cases.len(), &wrong);
}

/// Style sheets by path.
struct Package {
    contents: FxHashMap<String, String>,
    files: Vec<(String, File)>,
    /// Whether a style sheet has its path in the comment before its rules.
    named: bool,
}

impl Package {
    fn new(contents: FxHashMap<String, String>, named: bool) -> Self {
        Package {
            contents,
            files: Vec::new(),
            named,
        }
    }

    fn load(&mut self, path: &str) -> usize {
        if let Some(i) = self.files.iter().position(|(p, _)| p == path) {
            return i;
        }
        let file = File {
            css: self.contents[path].clone(),
            name: self.named.then(|| path.to_string()),
            package: path.strip_prefix("node_modules/").unwrap_or("").to_string(),
            input_map: None,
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
        let path = parts.join("/");
        // `minifyCss` imports nothing.
        self.contents.contains_key(&path).then(|| self.load(&path))
    }
}

/// One style sheet, as `minifyCss` of the official port writes it.
fn minify_one(input: &str, name: Option<&str>, options: BundleOptions) -> Bundle {
    let contents = std::iter::once(("in.css".to_string(), input.to_string())).collect();
    let mut package = Package::new(contents, false);
    let entry = package.load("in.css");
    package.files[entry].1.name = name.map(str::to_string);
    bundle(&mut package, entry, options)
}

fn compare(wrong: &mut Vec<String>, what: &str, expected: &str, actual: &str) {
    if expected != actual {
        let line = actual
            .lines()
            .zip(expected.lines())
            .find(|(a, b)| a != b)
            .unwrap_or(("(another length)", ""));
        wrong.push(format!(
            "{what}\n  expected {:?}\n  actual   {:?}",
            line.1, line.0
        ));
    }
}

fn names(value: &Value) -> Vec<String> {
    let list = value.as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter()
        .map(|n| n.as_str().unwrap_or("").to_string())
        .collect()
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
    for c in &cases {
        let (name, input) = (text(c, "name"), text(c, "input"));
        for (targets, key) in [(&ng22, "ng22"), (&mid, "mid"), (&old, "old")] {
            let filter = crate::codegen::lowering::LoweringFilter::new(targets);
            let plain = |targets| super::lowered(input, targets);
            if plain(Some(targets)) != plain(None) && !filter.matches(input) {
                wrong.push(format!("{name} for {targets} is not found by the filter"));
            }
            for mode in ["plain", "min"] {
                let expected = &c[format!("{key}.{mode}")];
                let options = BundleOptions {
                    targets: Some(targets),
                    minify: mode == "min",
                    legal_comments: LegalComments::EndOfFile,
                    source_map: true,
                };
                let comment = format!("in/{name}.css");
                let actual = minify_one(input, Some(&comment), options);
                let what = format!("{name} for {targets} {mode}");
                compare(
                    &mut wrong,
                    &what,
                    text(expected, "css"),
                    actual.css.trim_end(),
                );
                let mappings = actual.mappings.unwrap_or_default();
                compare(
                    &mut wrong,
                    &format!("{what}: mappings"),
                    text(expected, "mappings"),
                    &mappings,
                );
                if names(&expected["names"]) != actual.names {
                    wrong.push(format!("{what}: names {:?}", actual.names));
                }
            }
        }
    }
    report(cases.len(), &wrong);
}

#[test]
fn bundles_as_esbuild_does() {
    let cases = read(include_str!("../../tests/css/bundle_goldens.json"));
    let total = cases.len();
    let mut wrong = Vec::new();
    for c in cases {
        let name = text(&c, "name");
        for mode in ["plain", "min"] {
            let contents: FxHashMap<String, String> =
                serde_json::from_value(c["files"].clone()).expect("files");
            let mut package = Package::new(contents, true);
            let entry = package.load("a.css");
            let options = BundleOptions {
                targets: None,
                minify: mode == "min",
                legal_comments: LegalComments::EndOfFile,
                source_map: true,
            };
            let actual = bundle(&mut package, entry, options);
            let expected = &c[mode];
            let what = format!("{name} {mode}");
            compare(&mut wrong, &what, text(expected, "css"), &actual.css);
            let Some(mappings) = expected["mappings"].as_str() else {
                continue;
            };
            compare(
                &mut wrong,
                &format!("{what}: mappings"),
                mappings,
                actual.mappings.as_deref().unwrap_or(""),
            );
            if names(&expected["names"]) != actual.names {
                wrong.push(format!("{what}: names {:?}", actual.names));
            }
            let sources: Vec<String> = actual
                .sources
                .iter()
                .map(|(i, _)| package.files[*i].0.clone())
                .collect();
            if names(&expected["sources"]) != sources {
                wrong.push(format!("{what}: sources {sources:?}"));
            }
        }
    }
    report(total, &wrong);
}

#[test]
fn minifies_as_esbuild_does() {
    let cases = read(include_str!("../../tests/css/minify_goldens.json"));
    let mut wrong = Vec::new();
    let options = BundleOptions {
        minify: true,
        ..BundleOptions::default()
    };
    for c in &cases {
        let (name, input, expected) = (text(c, "name"), text(c, "input"), text(c, "expected"));
        let actual = minify_one(input, None, options).css;
        compare(&mut wrong, name, expected, &actual);
        // Minifying is idempotent.
        let again = minify_one(&actual, None, options).css;
        compare(&mut wrong, &format!("{name} again"), &actual, &again);
    }
    report(cases.len(), &wrong);
}

#[test]
fn legal_comments_go_where_they_are_asked() {
    let css = "/*! first */ a { color: red } /*! first */ /* plain */";
    let with = |legal_comments| {
        let options = BundleOptions {
            minify: true,
            legal_comments,
            ..BundleOptions::default()
        };
        minify_one(css, None, options).css
    };
    assert_eq!(
        with(LegalComments::EndOfFile),
        "a{color:red}\n/*! first */\n"
    );
    // The duplicate remover of the top level drops the first copy.
    assert_eq!(with(LegalComments::Inline), "a{color:red}/*! first */\n");
    assert_eq!(with(LegalComments::None), "a{color:red}\n");
}

#[test]
fn source_mappings_of_files_with_a_prefix() {
    let prefixed = "@charset \"utf-8\";\n@import \"a.css\";\n@layer x;\na { color: red }\n";
    let plain = BundleOptions {
        source_map: true,
        ..BundleOptions::default()
    };
    let dev = minify_one(prefixed, Some("x.css"), plain);
    assert_eq!(
        dev.css,
        "@charset \"UTF-8\";\n@import \"a.css\";\n\n/* x.css */\n@layer x;\na {\n  color: red;\n}\n"
    );
    assert_eq!(
        dev.mappings.as_deref(),
        Some(";;;;AAEA;AACA;AAAI,SAAO;AAAI;")
    );
    let legal = minify_one(
        "/*! L */\n.a {\n  color: #ff0000;\n}\n\n.b .c { margin: 0 0 0 0 }\n",
        Some("x.css"),
        plain,
    );
    assert_eq!(
        legal.css,
        "/* x.css */\n.a {\n  color: #ff0000;\n}\n.b .c {\n  margin: 0 0 0 0;\n}\n/*! L */\n"
    );
    assert_eq!(
        legal.mappings.as_deref(),
        Some(";AACA,CAAC;AACC,SAAO;AACT;AAEA,CAAC,EAAE,CAAC;AAAI,UAAQ,EAAE,EAAE,EAAE;AAAE;")
    );
    let empty = minify_one("", Some("x.css"), plain);
    assert_eq!(
        (empty.css.as_str(), empty.mappings.as_deref()),
        ("/* x.css */\n", Some(""))
    );
    let min = BundleOptions {
        minify: true,
        source_map: true,
        ..BundleOptions::default()
    };
    let min = minify_one(prefixed, Some("x.css"), min);
    assert_eq!(
        min.css,
        "@charset \"UTF-8\";@import\"a.css\";@layer x;a{color:red}\n"
    );
    assert_eq!(min.mappings.as_deref(), Some("gCAEA,SACA,EAAI,MAAO,GAAI"));
}
