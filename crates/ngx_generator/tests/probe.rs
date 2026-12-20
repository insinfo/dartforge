//! Compares the generator with the output of the official compiler for the
//! small package in `tests/probe`, which has one library per feature.
//!
//! `ngx build --no-cache` wrote the `.ngx.dart` files. docs/GERADOR-NGX.md names
//! the version of ngx_next.

use std::fs;
use std::path::Path;

use dartforge_ngx_generator::emit::{Compiler, Outcome};
use dartforge_ngx_generator::program::discover_sources;
use support::package;

mod support;

fn compile(c: &Compiler, source: &Path) -> Outcome {
    let lib = c
        .program
        .load(&c.program.uri_of(source))
        .expect("the source exists");
    c.compile(&lib)
}

/// The refusal of `lib/<name>.dart`, without the path of the temporary directory.
fn refusal(root: &Path, name: &str) -> Vec<String> {
    let c = Compiler::open(root).unwrap();
    match compile(&c, &root.join(format!("lib/{name}.dart"))) {
        Outcome::Refused(problems) => problems
            .iter()
            .map(|p| format!("{}:{}: {}", p.line, p.column, p.message))
            .collect(),
        other => panic!("{name} is not refused: {other:?}"),
    }
}

#[test]
fn output_is_identical_to_the_official_compiler() {
    let (_dir, root) = package();
    let c = Compiler::open(&root).unwrap();
    let mut checked = 0;
    for source in discover_sources(&root).unwrap() {
        let name = source.file_stem().unwrap().to_str().unwrap();
        if name.starts_with("refused_") {
            continue;
        }
        let outcome = compile(&c, &source);
        let Ok(expected) = fs::read_to_string(source.with_extension("ngx.dart")) else {
            // The official compiler writes nothing for a library without
            // annotated classes.
            assert!(matches!(outcome, Outcome::Nothing), "{name}: {outcome:?}");
            continue;
        };
        match outcome {
            Outcome::Generated {
                text: actual,
                companion,
            } => {
                for (i, (e, a)) in expected.lines().zip(actual.lines()).enumerate() {
                    assert_eq!(e, a, "{name}.ngx.dart, line {}", i + 1);
                }
                assert_eq!(expected, actual, "{name}.ngx.dart");
                let expected = fs::read_to_string(source.with_extension("template.dart")).ok();
                assert_eq!(expected, companion, "{name}.template.dart");
            }
            other => panic!("{name}: {other:?}"),
        }
        checked += 1;
    }
    assert!(checked >= 48, "only {checked} probes were found");
}

#[test]
fn unsupported_features_are_refused_by_name() {
    let (_dir, root) = package();
    for (name, feature) in [
        ("refused_content", "@content"),
        ("refused_sass", "Sass or Less style file"),
    ] {
        let problems = refusal(&root, name);
        assert!(
            problems.iter().any(|p| p.contains(feature)),
            "{name}: {problems:?}"
        );
    }
}

#[test]
fn style_options_of_the_project_are_respected() {
    let (_dir, root) = package();
    let config = root.join("ngx.json");
    fs::write(&config, r#"{"inlineStyleLanguage": "scss"}"#).unwrap();
    assert!(refusal(&root, "styles")[0].contains("inline styles in a language other than CSS"));
    fs::write(&config, r#"{"optimization": true}"#).unwrap();
    assert!(refusal(&root, "styles")[0].contains("'optimization'"));
    for wrong in [
        "[]",
        "{",
        r#"{"optimization": {"styles": true}}"#,
        r#"{"inlineStyleLanguage": "stylus"}"#,
    ] {
        fs::write(&config, wrong).unwrap();
        assert!(Compiler::open(&root).is_err(), "{wrong}");
    }
}

#[test]
fn check_options_of_the_project_are_respected() {
    let (_dir, root) = package();
    let config = root.join("ngx.json");
    for right in [
        r#"{"strictUnclaimedEventNames": false, "extendedDiagnostics": null}"#,
        r#"{"enableTemplateSourceLocations": false}"#,
        r#"{"extendedDiagnostics": {"defaultCategory": "suppress",
            "checks": {"unusedLetDeclaration": "warning"}}}"#,
    ] {
        fs::write(&config, right).unwrap();
        assert!(Compiler::open(&root).is_ok(), "{right}");
    }
    for (wrong, message) in [
        (
            r#"{"enableTemplateSourceLocations": true}"#,
            "\"enableTemplateSourceLocations\" is not supported yet",
        ),
        (
            r#"{"enableTemplateSourceLocations": "yes"}"#,
            "must be true or false",
        ),
        (
            r#"{"strictUnclaimedEventNames": 1}"#,
            "must be true or false",
        ),
        (r#"{"extendedDiagnostics": []}"#, "must be an object"),
        (r#"{"extendedDiagnostics": {"a": 1}}"#, "unknown option"),
        (
            r#"{"extendedDiagnostics": {"defaultCategory": "error"}}"#,
            "is not supported yet",
        ),
        (
            r#"{"extendedDiagnostics": {"checks": {"unusedLetDeclaration": 1}}}"#,
            "must be warning, error or suppress",
        ),
        (
            r#"{"extendedDiagnostics": {"checks": {"other": "warning"}}}"#,
            "unknown check",
        ),
    ] {
        fs::write(&config, wrong).unwrap();
        let error = Compiler::open(&root).err().expect(wrong).to_string();
        assert!(error.contains(message), "{wrong}: {error}");
    }

    let name = "event_names";
    let library = "import 'package:ngx_next/core.dart';\n\
        @Component(selector: 'x-kid', template: '')\nclass Kid {}\n\
        @Component(selector: 'x-x', imports: [Kid], template: '<x-kid (wasRead)=\"n = 1\"/>')\n\
        class X { int n = 0; }\n";
    fs::write(root.join(format!("lib/{name}.dart")), library).unwrap();
    fs::write(&config, "{}").unwrap();
    let c = Compiler::open(&root).unwrap();
    let outcome = compile(&c, &root.join(format!("lib/{name}.dart")));
    assert!(matches!(outcome, Outcome::Generated { .. }), "{outcome:?}");
    fs::write(&config, r#"{"strictUnclaimedEventNames": true}"#).unwrap();
    let problems = refusal(&root, name);
    assert!(
        problems[0].contains("is not emitted by any directive"),
        "{problems:?}"
    );
}

/// `rejected.json` holds templates and libraries that the official compiler
/// rejects. It writes a file even then, so a comparison of files does not show
/// that the generator accepts one of them.
#[test]
fn errors_of_the_official_compiler_are_refused() {
    let (_dir, root) = package();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/rejected.json");
    let cases: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    for name in ["common", "compat_common"] {
        let text = cases[name].as_str().unwrap();
        fs::write(root.join(format!("lib/{name}.dart")), text).unwrap();
    }
    let list = |key: &str| {
        cases[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap())
    };
    let templates = list("templates").map(|t| {
        format!(
            "@Component(selector: 'x-x', imports: [One, KidA, Up], template: r'''{t}''')\n\
             class X {{ dynamic a, b, c, y; List xs = []; dynamic f([x]) => 0; }}"
        )
    });
    let library = |package: &str, common: &str, source: &str| {
        format!("import 'package:ngx_next/{package}.dart';\nimport '{common}.dart';\n{source}\n")
    };
    let sources: Vec<String> = templates
        .chain(list("libraries").map(str::to_string))
        .map(|s| library("core", "common", &s))
        .chain(list("compat").map(|s| library("compat/ngdart/angular", "compat_common", s)))
        .collect();
    for (i, source) in sources.iter().enumerate() {
        fs::write(root.join(format!("lib/case{i}.dart")), source).unwrap();
    }
    let c = Compiler::open(&root).unwrap();
    let accepted: Vec<&String> = sources
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            let outcome = compile(&c, &root.join(format!("lib/case{i}.dart")));
            !matches!(outcome, Outcome::Refused(_))
        })
        .map(|(_, s)| s)
        .collect();
    assert!(
        sources.len() > 440,
        "only {} cases were found",
        sources.len()
    );
    assert!(accepted.is_empty(), "accepted: {accepted:#?}");
}
