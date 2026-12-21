//! The suite of less.js 4.9.1 as the ngx_next port runs it
//! (`test/third_party/less/less_test.dart`), over the same fixtures
//! (`tests/less/test_data.json`): the CSS, the errors, the source maps and
//! the warnings, byte by byte. The cases that need JavaScript are skipped
//! with the reason of the Dart suite.

use rustc_hash::FxHashMap;
use serde_json::Value;

use super::context::math;
use super::render::{LessOptions, Log, SourceMapOptions, render};
use super::tree::{Id, Unit, Val};
use super::{ExtraFunction, Fail, LessFiles, LogMessage, R, Session};

const ROOT: &str = "/less/packages/test-data/";

const NEEDS_PLUGIN: &str = "loads a plugin with @plugin, which is JavaScript";
const NEEDS_JS_PLUGIN: &str = "compiled with a plugin of the API of less.js, which is JavaScript";
const NEEDS_JAVASCRIPT: &str = "evaluates inline JavaScript";

fn not_applicable(name: &str) -> Option<String> {
    Some(match name {
        "tests-config/3rd-party/bootstrap4" => format!("bootstrap-less-port {NEEDS_PLUGIN}"),
        "tests-config/filemanagerPlugin/filemanager"
        | "tests-config/postProcessorPlugin/postProcessor"
        | "tests-config/preProcessorPlugin/preProcessor"
        | "tests-config/visitorPlugin/visitor" => NEEDS_JS_PLUGIN.into(),
        "tests-config/js-type-errors/js-type-error"
        | "tests-error/eval/javascript-undefined-var"
        | "tests-unit/javascript/javascript" => NEEDS_JAVASCRIPT.into(),
        "tests-error/eval/functions-1"
        | "tests-error/eval/functions-10-keyword"
        | "tests-error/eval/functions-11-operation"
        | "tests-error/eval/functions-12-quoted"
        | "tests-error/eval/functions-13-selector"
        | "tests-error/eval/functions-14-url"
        | "tests-error/eval/functions-15-value"
        | "tests-error/eval/functions-3-assignment"
        | "tests-error/eval/functions-4-call"
        | "tests-error/eval/functions-5-color"
        | "tests-error/eval/functions-6-condition"
        | "tests-error/eval/functions-7-dimension"
        | "tests-error/eval/functions-8-element"
        | "tests-error/eval/functions-9-expression"
        | "tests-error/eval/plugin-1"
        | "tests-error/eval/plugin-2"
        | "tests-error/eval/plugin-3"
        | "tests-error/eval/root-func-undefined-2"
        | "tests-unit/import/import"
        | "tests-unit/plugin-module/plugin-module"
        | "tests-unit/plugin-preeval/plugin-preeval"
        | "tests-unit/plugin/plugin" => NEEDS_PLUGIN.into(),
        "tests-unit/import/import-remote" => {
            "imports files of an HTTP server, as the Angular CLI cannot either".into()
        }
        _ => return None,
    })
}

struct Data {
    files: FxHashMap<String, String>,
    binary: FxHashMap<String, String>,
}

fn data() -> Data {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/less/test_data.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let json: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
    let map = |key: &str| -> FxHashMap<String, String> {
        json[key]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default()
    };
    Data {
        files: map("files"),
        binary: map("binaryFiles"),
    }
}

fn base64_decode(text: &str) -> Vec<u8> {
    let value = |c: u8| -> u32 {
        match c {
            b'A'..=b'Z' => u32::from(c - b'A'),
            b'a'..=b'z' => u32::from(c - b'a') + 26,
            b'0'..=b'9' => u32::from(c - b'0') + 52,
            b'+' => 62,
            _ => 63,
        }
    };
    let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        let pad = chunk.iter().filter(|b| **b == b'=').count();
        let n = chunk.iter().fold(0u32, |acc, &b| {
            (acc << 6) | if b == b'=' { 0 } else { value(b) }
        });
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    out
}

struct Files<'d>(&'d Data);

impl Files<'_> {
    fn key(path: &str) -> Option<&str> {
        path.strip_prefix(ROOT)
    }
}

impl LessFiles for Files<'_> {
    fn read_text(&self, path: &str) -> Option<String> {
        self.0.files.get(Self::key(path)?).cloned()
    }

    fn read_bytes(&self, path: &str) -> Option<Vec<u8>> {
        if let Some(text) = self.read_text(path) {
            return Some(text.into_bytes());
        }
        self.0
            .binary
            .get(Self::key(path)?)
            .map(|b| base64_decode(b))
    }

    fn canonicalize(&self, path: &str) -> String {
        path.to_string()
    }

    fn require_resolve(&self, specifier: &str) -> Option<String> {
        let path = format!("node_modules/{specifier}");
        if self.0.files.contains_key(&path) {
            Some(format!("{ROOT}{path}"))
        } else {
            None
        }
    }

    fn resolve_import(&self, _: &str, _: &str) -> Option<String> {
        None
    }
}

fn dirname(path: &str) -> &str {
    &path[..path.rfind('/').unwrap_or(0)]
}

fn vars(data: &Data, name: &str) -> Vec<(String, String)> {
    // A flat object of strings, in the order of the file (as a Dart map).
    let text = &data.files[&format!("{name}.json")];
    let pair = regex::Regex::new(r#""([^"]*)"\s*:\s*"([^"]*)""#).unwrap_or_else(|e| panic!("{e}"));
    pair.captures_iter(text)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect()
}

fn options(file: &str) -> LessOptions {
    LessOptions {
        filename: Some(file.to_string()),
        paths: vec![dirname(file).to_string()],
        ..LessOptions::default()
    }
}

/// The options of a case: those of its `styles.config.cjs`.
fn options_of(data: &Data, name: &str) -> LessOptions {
    let file = format!("{ROOT}{name}.less");
    let directory = dirname(name);
    let mut o = options(&file);
    let source_map = |url: Option<&str>,
                      basepath: Option<String>,
                      rootpath: &str,
                      sources: bool,
                      disable: bool| {
        Some(SourceMapOptions {
            url: url.map(str::to_string),
            basepath,
            rootpath: Some(rootpath.to_string()),
            output_filename: Some(format!("{name}.css")),
            output_source_files: sources,
            disable_annotation: disable,
            ..SourceMapOptions::default()
        })
    };
    match directory {
        "tests-error/eval" | "tests-error/parse" | "tests-config/js-type-errors" => {
            o.math = math::PARENS;
            o.strict_units = true;
            o.javascript_enabled = true;
        }
        "tests-config/no-js-errors" => {
            o.math = math::PARENS;
            o.strict_units = true;
        }
        "tests-config/at-rules-compressed" | "tests-config/at-rules-compressed-evaluation" => {
            o.compress = true
        }
        "tests-config/compression" => {
            o.math = math::PARENS;
            o.compress = true;
        }
        "tests-config/debug/all"
        | "tests-config/debug/comments"
        | "tests-config/debug/mediaquery" => {
            o.math = math::PARENS;
            o.dump_line_numbers = Some(directory.rsplit('/').next().unwrap_or("").to_string());
        }
        "tests-config/globalVars" => {
            o.global_vars = Some(vars(data, name));
            o.banner = Some("/**\n  * Test\n  */\n".into());
        }
        "tests-config/modifyVars" => o.modify_vars = Some(vars(data, name)),
        "tests-config/include-path" | "tests-config/include-path-string" => {
            o.paths = vec![format!("{ROOT}data/"), dirname(&file).to_string()];
        }
        "tests-config/math-always" | "tests-config/units/no-strict" => o.math = math::ALWAYS,
        "tests-config/units/strict" => {
            o.math = math::ALWAYS;
            o.strict_units = true;
        }
        "tests-config/math-strict" => o.math = math::PARENS,
        "tests-config/process-imports" => o.process_imports = false,
        "tests-config/rewrite-urls-all" => o.rewrite_urls = 2,
        "tests-config/rewrite-urls-local" => o.rewrite_urls = 1,
        "tests-config/rootpath-escape-interpolation" => {
            o.rewrite_urls = 2;
            o.rootpath = "http://example.com/a(b) c/".into();
        }
        "tests-config/rootpath-rewrite-urls-all" => {
            o.rewrite_urls = 2;
            o.rootpath = "http://example.com/assets/css/".into();
        }
        "tests-config/rootpath-rewrite-urls-local" => {
            o.rewrite_urls = 1;
            o.rootpath = "http://example.com/assets/css/".into();
        }
        "tests-config/static-urls" => {
            o.math = math::PARENS;
            o.rootpath = "folder (1)/".into();
        }
        "tests-config/strict-imports" => o.strict_imports = true,
        "tests-config/url-args" => o.url_args = "424242".into(),
        "tests-config/sourcemaps" => {
            o.math = math::PARENS;
            o.strict_units = true;
            o.global_vars = Some(vec![("@my-color".into(), "red".into())]);
            o.source_map = source_map(None, None, "testweb/", false, false);
        }
        "tests-config/sourcemaps/comprehensive" | "tests-config/sourcemaps/url-interpolation" => {
            o.math = math::PARENS;
            o.strict_units = true;
            o.source_map = Some(SourceMapOptions::default());
        }
        "tests-config/sourcemaps-basepath" => {
            o.source_map = source_map(
                None,
                Some(format!("{ROOT}{directory}")),
                "testweb/",
                false,
                false,
            );
        }
        "tests-config/sourcemaps-disable-annotation" => {
            o.math = math::PARENS;
            o.strict_units = true;
            o.source_map = source_map(None, None, "testweb/", false, true);
        }
        "tests-config/sourcemaps-empty" => {
            o.math = math::PARENS;
            o.strict_units = true;
            o.source_map = Some(SourceMapOptions {
                is_file_inline: true,
                ..SourceMapOptions::default()
            });
        }
        "tests-config/sourcemaps-include-source" => {
            o.source_map = source_map(None, None, "testweb/", true, false);
        }
        "tests-config/sourcemaps-rootpath" => {
            o.source_map = source_map(None, None, "https://example.com/less/", false, false);
        }
        "tests-config/sourcemaps-url" => {
            o.source_map = source_map(
                Some("../custom-path/sourcemaps-url.map"),
                None,
                "testweb/",
                false,
                false,
            );
        }
        "tests-config/sourcemaps-variable-selector" => {
            o.math = math::PARENS;
            o.strict_units = true;
            o.source_map = source_map(None, None, "testweb/", false, false);
        }
        "tests-unit/javascript" => o.javascript_enabled = true,
        _ => {}
    }
    o
}

fn add(s: &mut Session<'_>, args: &[Id]) -> R<Option<Id>> {
    let sum = s.t.dimension_number(args[0]) + s.t.dimension_number(args[1]);
    Ok(Some(s.t.dimension(sum, Unit::default())?))
}

fn increment(s: &mut Session<'_>, args: &[Id]) -> R<Option<Id>> {
    let value = s.t.dimension_number(args[0]) + 1.0;
    Ok(Some(s.t.dimension(value, Unit::default())?))
}

fn color(s: &mut Session<'_>, args: &[Id]) -> R<Option<Id>> {
    if s.t.n(args[0]).value == Val::Str("evil red".into()) {
        return Ok(Some(s.t.color_hex("600", None)));
    }
    Ok(None)
}

fn ext(s: &mut Session<'_>, _: &[Id]) -> R<Option<Id>> {
    Ok(Some(s.t.anonymous(Val::Str("file".into()), None, None)))
}

fn pi_anon(s: &mut Session<'_>, _: &[Id]) -> R<Option<Id>> {
    Ok(Some(s.t.anonymous(
        Val::Str("3.141592653589793".into()),
        None,
        None,
    )))
}

fn extra_functions() -> FxHashMap<String, ExtraFunction> {
    let mut map: FxHashMap<String, ExtraFunction> = FxHashMap::default();
    map.insert("add".into(), add);
    map.insert("increment".into(), increment);
    map.insert("_color".into(), color);
    map.insert("ext".into(), ext);
    map.insert("pi-anon".into(), pi_anon);
    map
}

/// The placeholders of the expected files.
fn replace(text: &str, name: &str) -> String {
    let mut path = format!("{ROOT}{}/", dirname(name));
    if name.starts_with("tests-config/debug/") {
        path = format!("{ROOT}tests-config/debug/");
    }
    let escape = |p: &str| -> String {
        let mut out = String::new();
        for c in p.chars() {
            if matches!(c, '.' | ':' | '/' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
        out
    };
    text.replace("{path}", &path)
        .replace("{node}", "")
        .replace("{/node}", "")
        .replace("{pathhref}", "")
        .replace("{404status}", "")
        .replace("{pathrel}", &path[ROOT.len()..])
        .replace("{pathesc}", &escape(&path))
        .replace("{pathimport}", &format!("{path}import/"))
        .replace("{pathimportesc}", &escape(&format!("{path}import/")))
        .replace("\r\n", "\n")
}

#[derive(Default)]
struct Outcome {
    passed: Vec<String>,
    skipped: Vec<(String, String)>,
    failed: Vec<String>,
}

impl Outcome {
    fn check(&mut self, name: &str, result: Result<(), String>) {
        if let Some(reason) = not_applicable(name) {
            self.skipped.push((name.to_string(), reason));
            return;
        }
        match result {
            Ok(()) => self.passed.push(name.to_string()),
            Err(why) => self.failed.push(format!("{name}: {why}")),
        }
    }
}

fn describe(fail: &Fail) -> String {
    match fail {
        Fail::Less(e) => format!("error {e}"),
        Fail::Refused(r) => format!("refused: {r}"),
    }
}

fn first_difference(a: &str, b: &str) -> String {
    let p = a
        .bytes()
        .zip(b.bytes())
        .position(|(x, y)| x != y)
        .unwrap_or(a.len().min(b.len()));
    let start = p.saturating_sub(80);
    let cut = |t: &str| {
        t.get(start..(p + 80).min(t.len()))
            .unwrap_or("")
            .to_string()
    };
    format!(
        "differs at {p}:\n--- got\n{}\n--- expected\n{}",
        cut(a),
        cut(b)
    )
}

fn run_suite() -> Outcome {
    let data = data();
    let files = Files(&data);
    let extra = extra_functions();
    let mut names: Vec<String> = data
        .files
        .keys()
        .filter_map(|f| f.strip_suffix(".less").map(str::to_string))
        .collect();
    names.sort();
    let render_name = |name: &str| -> Result<super::render::LessResult, Fail> {
        let mut log: Log = None;
        render(
            &data.files[&format!("{name}.less")],
            &options_of(&data, name),
            Some(&files),
            &mut log,
            &extra,
        )
    };
    let mut outcome = Outcome::default();
    // CSS of.
    let is_case = |d: &str| {
        let parts: Vec<&str> = d.split('/').collect();
        (parts.len() == 2 && (parts[0] == "tests-config" || parts[0] == "tests-unit"))
            || (parts.len() == 3
                && parts[0] == "tests-config"
                && (parts[1] == "debug" || parts[1] == "units"))
    };
    let others = [
        "tests-config/sourcemaps",
        "tests-config/sourcemaps-empty",
        "tests-config/sourcemaps-disable-annotation",
        "tests-config/sourcemaps-variable-selector",
        "tests-config/js-type-errors",
        "tests-config/no-js-errors",
    ];
    for name in &names {
        let directory = dirname(name);
        if !is_case(directory) || others.contains(&directory) {
            continue;
        }
        let Some(expected) = data.files.get(&format!("{name}.css")) else {
            continue;
        };
        if not_applicable(name).is_some() {
            outcome.check(name, Ok(()));
            continue;
        }
        let result = match render_name(name) {
            Ok(r) => {
                let expected = replace(expected, name);
                if r.css == expected {
                    Ok(())
                } else {
                    Err(first_difference(&r.css, &expected))
                }
            }
            Err(e) => Err(describe(&e)),
        };
        outcome.check(name, result);
    }
    // Its files are not in the fixtures.
    outcome.check("tests-config/3rd-party/bootstrap4", Ok(()));
    {
        let name = "tests-unit/import/import";
        let input = data.files[&format!("{name}.less")].replacen(
            "@plugin \"../../plugin/plugin-simple\";",
            "",
            1,
        );
        let mut log: Log = None;
        let result = match render(
            &input,
            &options_of(&data, name),
            Some(&files),
            &mut log,
            &extra,
        ) {
            Ok(r) if r.css == data.files[&format!("{name}.css")] => Ok(()),
            Ok(r) => Err(first_difference(
                &r.css,
                &data.files[&format!("{name}.css")],
            )),
            Err(e) => Err(describe(&e)),
        };
        outcome.check("tests-unit/import/import, without its plugin", result);
    }
    {
        let result = match render_name("tests-config/root-registry/root") {
            Ok(r) if r.css == "@charset \"utf-8\";\n" => Ok(()),
            Ok(r) => Err(r.css),
            Err(e) => Err(describe(&e)),
        };
        outcome.check("tests-config/root-registry/root", result);
    }
    // Error of.
    let error_directories = [
        "tests-error/eval",
        "tests-error/parse",
        "tests-config/js-type-errors",
        "tests-config/no-js-errors",
    ];
    for name in &names {
        if !error_directories.contains(&dirname(name)) {
            continue;
        }
        let Some(expected) = data.files.get(&format!("{name}.txt")) else {
            continue;
        };
        if not_applicable(name).is_some() {
            outcome.check(name, Ok(()));
            continue;
        }
        let expected = replace(expected, name);
        let result = match render_name(name) {
            Ok(_) => Err("no error".to_string()),
            Err(Fail::Less(e)) if e.to_string() == expected => Ok(()),
            Err(Fail::Less(e)) => Err(first_difference(&e.to_string(), &expected)),
            Err(e) => Err(describe(&e)),
        };
        outcome.check(name, result);
    }
    // Source map of.
    let map_directories = [
        "tests-config/sourcemaps",
        "tests-config/sourcemaps/comprehensive",
        "tests-config/sourcemaps/url-interpolation",
        "tests-config/sourcemaps-url",
        "tests-config/sourcemaps-rootpath",
        "tests-config/sourcemaps-basepath",
        "tests-config/sourcemaps-include-source",
    ];
    let strip_annotation = |css: &str| -> Option<String> {
        // `/\*# sourceMappingURL=\S+ \*/$`
        let start = css.rfind("/*# sourceMappingURL=")?;
        let rest = &css[start + "/*# sourceMappingURL=".len()..];
        let url = rest.strip_suffix(" */")?;
        if url.is_empty() || url.chars().any(char::is_whitespace) {
            return None;
        }
        Some(css[..start].to_string())
    };
    for name in &names {
        if !map_directories.contains(&dirname(name)) {
            continue;
        }
        let result = (|| -> Result<(), String> {
            let r = render_name(name).map_err(|e| describe(&e))?;
            let Some(stripped) = strip_annotation(&r.css) else {
                return Err(format!("no annotation in {:?}", r.css));
            };
            if let Some(css) = data.files.get(&format!("{name}.css")) {
                let expected = strip_annotation(css).unwrap_or_else(|| css.clone());
                if stripped != expected {
                    return Err(first_difference(&stripped, &expected));
                }
            }
            let last = name.rsplit('/').next().unwrap_or("");
            let expected = replace(
                &data.files[&format!("expected/sourcemaps/{last}.json")],
                name,
            );
            let map = r.map.ok_or("no map")?.to_json();
            let got: Value = serde_json::from_str(&map).map_err(|e| e.to_string())?;
            let want: Value = serde_json::from_str(&expected).map_err(|e| e.to_string())?;
            if got != want {
                return Err(format!("map\n--- got\n{map}\n--- expected\n{expected}"));
            }
            Ok(())
        })();
        outcome.check(name, result);
    }
    for set in [
        "sourcemaps-disable-annotation",
        "sourcemaps-variable-selector",
    ] {
        let name = format!("tests-config/{set}/basic");
        let result = (|| -> Result<(), String> {
            let r = render_name(&name).map_err(|e| describe(&e))?;
            let annotated = r.css.rfind("/*# sourceMappingURL=").is_some_and(|p| {
                let rest = &r.css[p + "/*# sourceMappingURL=".len()..];
                rest.ends_with(".css.map */") && !rest.contains('\n')
            });
            if annotated != (set == "sourcemaps-variable-selector") {
                return Err(format!("annotation {annotated}"));
            }
            let map = r.map.ok_or("no map")?.to_json();
            if map != data.files[&format!("expected/{set}/basic.json")] {
                return Err(first_difference(
                    &map,
                    &data.files[&format!("expected/{set}/basic.json")],
                ));
            }
            Ok(())
        })();
        outcome.check(&name, result);
    }
    for name in &names {
        if dirname(name) != "tests-config/sourcemaps-empty" {
            continue;
        }
        let result = match render_name(name) {
            Ok(r) if r.css.is_empty() && r.map.is_none() => Ok(()),
            Ok(r) => Err(format!("{:?} {}", r.css, r.map.is_some())),
            Err(e) => Err(describe(&e)),
        };
        outcome.check(name, result);
    }
    {
        let mut log: Log = None;
        let result = match render("", &LessOptions::default(), None, &mut log, &extra) {
            Ok(r) if r.css.is_empty() => Ok(()),
            Ok(r) => Err(r.css),
            Err(e) => Err(describe(&e)),
        };
        outcome.check("without options", result);
    }
    {
        let mut log: Log = None;
        let options = LessOptions {
            disable_plugin_rule: true,
            ..LessOptions::default()
        };
        let result = match render(
            "@plugin \"../../plugin/some_plugin\";",
            &options,
            None,
            &mut log,
            &extra,
        ) {
            Err(Fail::Less(e))
                if e.message
                    == "@plugin statements are not allowed when disablePluginRule is set to true" =>
            {
                Ok(())
            }
            Err(e) => Err(describe(&e)),
            Ok(_) => Err("no error".into()),
        };
        outcome.check("disablePluginRule", result);
    }
    warnings(&mut outcome, &files, &extra);
    outcome
}

fn warnings(outcome: &mut Outcome, files: &Files<'_>, extra: &FxHashMap<String, ExtraFunction>) {
    let bare_variable = "A bare @variable in an at-rule prelude is deprecated";
    let numeric_name = "Variable names beginning with a number are deprecated";
    let dash_name = "dash-only variable names @- and @{-} are deprecated";
    let dash_mixin = "dash-only mixin names .-() and #-() are deprecated";
    let charset = "Dynamic @charset interpolation is deprecated";
    let defaults = LessOptions::default;
    let js = || LessOptions {
        javascript_enabled: true,
        ..LessOptions::default()
    };
    let compress = || LessOptions {
        compress: true,
        ..LessOptions::default()
    };
    let cases: Vec<(&str, &str, LessOptions, &str, usize)> = vec![
        (
            "bare @var in an at-rule prelude warns",
            "@bar: x;\n@foo @bar { a: b }",
            defaults(),
            bare_variable,
            1,
        ),
        (
            "@var inside [...] is top-level and warns",
            "@v: x;\n@foo bar[@v] { a: b }",
            defaults(),
            bare_variable,
            1,
        ),
        (
            "@var inside (...) is a declaration value: no warning",
            "@v: 1px;\n@foo (x: @v) { a: b }",
            defaults(),
            bare_variable,
            0,
        ),
        (
            "bare lookup in a @media prelude warns",
            "@m: { q: ~\"(min-width: 1px)\"; };\n@media @m[q] { a: b }",
            defaults(),
            bare_variable,
            1,
        ),
        (
            "bare lookup in an at-rule name warns",
            "@m: { n: fade; };\n@keyframes @m[n] { from { a: b } }",
            defaults(),
            bare_variable,
            1,
        ),
        (
            "bare lookup in an unknown at-rule prelude warns",
            "@m: { s: ~\"(display: grid)\"; };\n@supports @m[s] { a: b }",
            defaults(),
            bare_variable,
            1,
        ),
        (
            "bare chained lookup warns once",
            "@m: { @n: { k: base; } };\n@layer @m[@n][k] { a: b }",
            defaults(),
            bare_variable,
            1,
        ),
        (
            "interpolated lookup in a prelude does not warn",
            "@m: { q: ~\"(min-width: 1px)\"; };\n@media @{m[q]} { a: b }",
            defaults(),
            bare_variable,
            0,
        ),
        (
            "interpolated lookup in an at-rule name does not warn",
            "@m: { n: fade; };\n@keyframes @{m[n]} { from { a: b } }",
            defaults(),
            bare_variable,
            0,
        ),
        (
            "numeric-leading variable names warn, including @{...}",
            "@1: name;\n.@{1} { value: name }",
            defaults(),
            numeric_name,
            2,
        ),
        (
            "valid identifier-leading variable names do not warn",
            "@foo-1: name;\n.@{foo-1} { value: @foo-1 }",
            defaults(),
            numeric_name,
            0,
        ),
        (
            "dash-only variable definitions and ordinary references warn",
            "@-: name;\n.a { value: @- }",
            defaults(),
            dash_name,
            2,
        ),
        (
            "dash-only variable interpolation warns",
            "@-: name;\n.@{-} { value: name }",
            defaults(),
            dash_name,
            2,
        ),
        (
            "hyphen-led variable names remain valid without warning",
            "@-foo: name;\n.a { value: @-foo }",
            defaults(),
            dash_name,
            0,
        ),
        (
            "numeric-leading variable property names warn",
            "@1: prop;\n.a { @{1}: value }",
            defaults(),
            numeric_name,
            2,
        ),
        (
            "dash-only variable property names warn",
            "@-: prop;\n.a { @{-}: value }",
            defaults(),
            dash_name,
            2,
        ),
        (
            "numeric-leading variable calls warn",
            "@1: { value: yes; }\n.a { @1(); }",
            defaults(),
            numeric_name,
            2,
        ),
        (
            "dash-only variable calls warn",
            "@-: { value: yes; }\n.a { @-(); }",
            defaults(),
            dash_name,
            2,
        ),
        (
            "dash-only mixin definitions and calls warn",
            ".-() { value: yes }\n.a { .-() }",
            defaults(),
            dash_mixin,
            2,
        ),
        (
            "hash dash-only mixin definitions and calls warn",
            "#-() { value: yes }\n.a { #-() }",
            defaults(),
            dash_mixin,
            2,
        ),
        (
            "hyphen-led mixin names remain valid without warning",
            ".-foo() { value: yes }\n.a { .-foo() }",
            defaults(),
            dash_mixin,
            0,
        ),
        (
            "dynamic @charset interpolation warns",
            "@encoding: 8;\n@charset \"UTF-@{encoding}\";",
            defaults(),
            charset,
            1,
        ),
        (
            "static @charset does not warn",
            "@charset \"UTF-8\";",
            defaults(),
            charset,
            0,
        ),
        (
            "inline JavaScript (backtick) is deprecated",
            "@x: `1 + 1`;\n.a { w: @x }",
            js(),
            "Inline JavaScript evaluation",
            1,
        ),
        (
            "whitespace before mixin-call parens is deprecated",
            ".m() { a: b }\n.a { .m () }",
            defaults(),
            "Whitespace between a mixin name and parentheses",
            1,
        ),
        (
            "mixin call without parens is deprecated",
            ".m() { a: b }\n.a { .m }",
            defaults(),
            "Calling a mixin without parentheses is deprecated",
            1,
        ),
        (
            "the ./ operator is deprecated",
            ".a { w: 2px ./ 1 }",
            defaults(),
            "./ operator is deprecated",
            1,
        ),
        (
            "targeting complex selectors with :extend warns",
            ".b .c { x: y }\n.a:extend(.b .c) { }",
            defaults(),
            "Targeting complex selectors",
            1,
        ),
        (
            "an :extend with no matches warns",
            ".a:extend(.zzz) { }",
            defaults(),
            "extend ' .zzz' has no matches",
            1,
        ),
        (
            "the compress option is deprecated",
            ".a { b: c }",
            compress(),
            "compress option has been deprecated",
            1,
        ),
        (
            "the @plugin directive is deprecated",
            "@plugin \"less-plugin-nonexistent-xyz\";\n.a { b: c }",
            defaults(),
            "@plugin directive is deprecated",
            1,
        ),
    ];
    for (label, source, options, message, count) in cases {
        let mut log: Log = Some(Vec::new());
        let result = render(source, &options, Some(files), &mut log, extra);
        if let Err(Fail::Refused(r)) = &result {
            outcome.check(&format!("Warning: {label}"), Err(format!("refused: {r}")));
            continue;
        }
        let found = log
            .unwrap_or_default()
            .iter()
            .filter(|m| matches!(m, LogMessage::Warn(w) if w.contains(message)))
            .count();
        let result = if found == count {
            Ok(())
        } else {
            Err(format!("{found} warnings, {count} expected"))
        };
        outcome.check(&format!("Warning: {label}"), result);
    }
}

#[test]
fn the_suite_of_less_passes_as_in_ngx_next() {
    // The evaluation recurses: as deep as the compiler is used.
    let outcome = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(run_suite)
        .unwrap_or_else(|e| panic!("{e}"))
        .join()
        .unwrap_or_else(|_| panic!("the suite panicked"));
    for failure in &outcome.failed {
        eprintln!("FAILED {failure}\n");
    }
    eprintln!(
        "less suite: {} passed, {} skipped, {} failed",
        outcome.passed.len(),
        outcome.skipped.len(),
        outcome.failed.len()
    );
    assert!(
        outcome.failed.is_empty(),
        "{} cases failed",
        outcome.failed.len()
    );
    assert_eq!((outcome.passed.len(), outcome.skipped.len()), (251, 31));
}
