//! Compares the generator with the output of the official compiler for the
//! small package in `tests/probe`, which has one library per feature.
//!
//! `ngx build --no-cache` wrote the `.ngx.dart` files. docs/GERADOR-NGX.md names
//! the version of ngx_next.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use dartforge_ngx_generator::diagnostics::Problem;
use dartforge_ngx_generator::emit::{Compiler, Outcome};
use dartforge_ngx_generator::incremental::{Generator, Options};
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
            assert!(
                matches!(outcome, Outcome::Nothing(_)),
                "{name}: {outcome:?}"
            );
            continue;
        };
        match outcome {
            Outcome::Generated {
                text: actual,
                companion,
                ..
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
    assert!(checked >= 80, "only {checked} probes were found");
}

/// `super.new(…)` is `super(…)`: the type of `super.service` comes from the unnamed constructor.
#[test]
fn a_written_super_new_is_the_unnamed_constructor() {
    let (_dir, root) = package();
    let file = root.join("lib/inherited.dart");
    let text = fs::read_to_string(&file).unwrap();
    let generated = || {
        let c = Compiler::open(&root).unwrap();
        match compile(&c, &file) {
            Outcome::Generated { text, .. } => text,
            other => panic!("{other:?}"),
        }
    };
    let implicit = generated();
    let written = text.replace(
        "OnlySuper(super.service);",
        "OnlySuper(super.service) : super.new();",
    );
    assert_ne!(text, written);
    fs::write(&file, written).unwrap();
    assert_eq!(implicit, generated());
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
    for wrong in [
        "[]",
        "{",
        r#"{"optimization": {"styles": 1}}"#,
        r#"{"sourceMap": {"style": true}}"#,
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
        r#"{"extendedDiagnostics": {"defaultCategory": "error"}}"#,
        r#"{"extendedDiagnostics": {"defaultCategory": "suppress",
            "checks": {"unusedLetDeclaration": "warning"}}}"#,
    ] {
        fs::write(&config, right).unwrap();
        assert!(Compiler::open(&root).is_ok(), "{right}");
    }
    for (wrong, message) in [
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
            r#"{"extendedDiagnostics": {"defaultCategory": "fatal"}}"#,
            "must be warning, error or suppress",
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

/// The problems as the official command prints them, from the root of the package.
fn printed(root: &Path, problems: &[Problem]) -> Vec<String> {
    let root = format!("{}/", root.to_str().unwrap().replace('\\', "/"));
    problems
        .iter()
        .map(|p| p.to_string().replacen(&root, "", 1))
        .collect()
}

/// `warnings.json` holds what the official command prints for the probes.
#[test]
fn warnings_are_those_of_the_official_compiler() {
    let (_dir, root) = package();
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("warnings.json");
    let expected: BTreeMap<String, Vec<String>> =
        serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    assert!(expected.values().map(Vec::len).sum::<usize>() > 90);
    // By the file with the problem: the one of a template may not be the library.
    let by_file = |lines: Vec<String>| {
        let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for line in lines {
            let file = line.split(':').next().unwrap().to_string();
            files.entry(file).or_default().push(line);
        }
        files
    };
    let sources = discover_sources(&root).unwrap();
    let c = Compiler::open(&root).unwrap();
    let mut found = Vec::new();
    for source in &sources {
        if let Outcome::Generated { warnings, .. } | Outcome::Nothing(warnings) =
            compile(&c, source)
        {
            found.extend(printed(&root, &warnings));
        }
    }
    assert_eq!(expected, by_file(found));

    // As errors they refuse the library. The option does not change those that are
    // not extended diagnostics: the last two codes, and those of the styles.
    let options = r#"{"extendedDiagnostics": {"defaultCategory": "error"}}"#;
    fs::write(root.join("ngx.json"), options).unwrap();
    let c = Compiler::open(&root).unwrap();
    let mut found = Vec::new();
    for source in &sources {
        let name = source.file_stem().unwrap().to_str().unwrap();
        match compile(&c, source) {
            Outcome::Refused(problems) if !name.starts_with("refused_") => {
                found.extend(printed(&root, &problems));
            }
            _ => {}
        }
    }
    let expected = expected
        .into_values()
        .flatten()
        .filter(|w| {
            ![" NG8017", " NGX0006", ""]
                .iter()
                .any(|c| w.contains(&format!(": warning{c}: ")))
        })
        .map(|w| w.replacen(": warning ", ": error ", 1));
    assert_eq!(by_file(expected.collect()), by_file(found));

    let options = r#"{"extendedDiagnostics": {"defaultCategory": "suppress"}}"#;
    fs::write(root.join("ngx.json"), options).unwrap();
    let c = Compiler::open(&root).unwrap();
    for source in &sources {
        if let Outcome::Generated { warnings, .. } | Outcome::Nothing(warnings) =
            compile(&c, source)
        {
            let fixed = [Some("NG8017"), Some("NGX0006"), None];
            assert!(warnings.iter().all(|w| fixed.contains(&w.code)));
        }
    }
}

/// `tests/configured/<name>` has what the official compiler writes with `ngx build
/// -c <name>` where it is not what it writes for the probes without it.
#[test]
fn styles_of_the_configurations_are_those_of_the_official_compiler() {
    let (_dir, root) = package();
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    for configuration in ["production", "development"] {
        let c = Compiler::open_with(&root, &[configuration.to_string()]).unwrap();
        let configured = manifest
            .join("tests")
            .join("configured")
            .join(configuration);
        let (mut checked, mut differ) = (0, 0);
        for source in discover_sources(&root).unwrap() {
            let name = source.file_stem().unwrap().to_str().unwrap();
            if name.starts_with("refused_") {
                continue;
            }
            let relative = source.strip_prefix(root.join("lib")).unwrap();
            let own = configured.join(relative.with_extension("ngx.dart"));
            let expected = fs::read_to_string(&own)
                .or_else(|_| fs::read_to_string(source.with_extension("ngx.dart")));
            differ += usize::from(own.exists());
            match (compile(&c, &source), expected) {
                (Outcome::Generated { text, .. }, Ok(expected)) => {
                    assert_eq!(expected, text, "{configuration}: {name}.ngx.dart");
                }
                (Outcome::Nothing(_), Err(_)) => {}
                (other, _) => panic!("{configuration}: {name}: {other:?}"),
            }
            checked += 1;
        }
        assert!(
            checked >= 80 && differ >= 3,
            "{configuration}: {checked} {differ}"
        );
    }
}

/// `source_locations.ngx.dart` is what the official compiler writes for the
/// probe of that name with the option.
#[test]
fn elements_get_their_location_when_the_project_asks_for_it() {
    let (_dir, root) = package();
    let options = r#"{"enableTemplateSourceLocations": true}"#;
    fs::write(root.join("ngx.json"), options).unwrap();
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("source_locations.ngx.dart");
    let expected = fs::read_to_string(file).unwrap();
    let c = Compiler::open(&root).unwrap();
    match compile(&c, &root.join("lib").join("source_locations.dart")) {
        Outcome::Generated { text, .. } => assert_eq!(expected, text),
        other => panic!("{other:?}"),
    }
}

/// `style_files_web.ngx.dart` is what the official compiler writes for the probe of
/// that name in an application, which has a `web` directory.
#[test]
fn the_files_of_the_styles_of_an_application_are_copied() {
    let (_dir, root) = package();
    fs::create_dir(root.join("web")).unwrap();
    let probe = root.join("lib").join("files").join("dot.svg");
    fs::copy(&probe, root.join("web").join("published.svg")).unwrap();
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("style_files_web.ngx.dart");
    let expected = fs::read_to_string(file).unwrap();
    let options = Options {
        cache: false,
        ..Options::default()
    };
    let (generator, update) = Generator::open(&root, options).unwrap();
    let path = root.join("lib").join("style_files.ngx.dart");
    let text = generator.outputs().find(|(p, _)| *p == path).unwrap().1;
    assert_eq!(expected.as_bytes(), text);
    update.write().unwrap();
    let copy = root.join("web").join("media").join("dot-QXIDKSAI.svg");
    assert_eq!(fs::read(copy).unwrap(), fs::read(probe).unwrap());
    assert_eq!(
        fs::read_to_string(root.join(".dart_tool").join("ngx").join("media.txt")).unwrap(),
        "dot-QXIDKSAI.svg\nletters-2INZ4F7D.bin\n"
    );
}

/// `icu_lines_crlf.ngx.dart` is what the official compiler writes for the probe
/// `icu_lines` when the template file has the line endings of Windows. With the
/// option it writes the same as for the others.
#[test]
fn the_line_endings_of_icu_messages_are_normalized_when_the_project_asks_for_it() {
    let (_dir, root) = package();
    let template = root.join("lib").join("icu_lines.html");
    let text = fs::read_to_string(&template).unwrap();
    assert!(!text.contains('\r'));
    let library = root.join("lib").join("icu_lines.dart");
    let generated = || match compile(&Compiler::open(&root).unwrap(), &library) {
        Outcome::Generated { text, .. } => text,
        other => panic!("{other:?}"),
    };
    let normalized = fs::read_to_string(library.with_extension("ngx.dart")).unwrap();
    assert_eq!(normalized, generated());
    fs::write(&template, text.replace('\n', "\r\n")).unwrap();
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("icu_lines_crlf.ngx.dart");
    assert_eq!(fs::read_to_string(file).unwrap(), generated());
    let option = |value: &str| format!(r#"{{"i18nNormalizeLineEndingsInICUs": {value}}}"#);
    fs::write(root.join("ngx.json"), option("true")).unwrap();
    assert_eq!(normalized, generated());
    fs::write(root.join("ngx.json"), option("\"yes\"")).unwrap();
    assert!(Compiler::open(&root).is_err());
}

#[test]
fn a_name_imported_from_two_libraries_is_refused() {
    let (_dir, root) = package();
    let declarations = "import 'package:ngx_next/core.dart';\n\
        @Directive(selector: '[a]')\nclass Dir {}\nclass noErrorsSchema {}\n";
    for name in ["one", "two"] {
        fs::write(root.join(format!("lib/{name}.dart")), declarations).unwrap();
    }
    for (metadata, name) in [
        ("imports: [Dir]", "Dir"),
        ("schemas: [noErrorsSchema]", "noErrorsSchema"),
    ] {
        let library = format!(
            "import 'package:ngx_next/core.dart' hide noErrorsSchema;\nimport 'one.dart';\n\
             import 'two.dart';\n\
             @Component(selector: 'a-cmp', template: '', {metadata})\nclass A {{}}\n"
        );
        fs::write(root.join("lib").join("ambiguous.dart"), library).unwrap();
        let problems = refusal(&root, "ambiguous");
        assert!(
            problems
                .iter()
                .any(|p| p.contains(&format!("'{name}' is imported from both "))),
            "{metadata}: {problems:?}"
        );
    }
}

/// `rejected.json` holds templates and libraries that the official compiler
/// rejects. It writes a file even then, so a comparison of files does not show
/// that the generator accepts one of them.
#[test]
fn errors_of_the_official_compiler_are_refused() {
    let (_dir, root) = package();
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("rejected.json");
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
    let lists = ["templates", "libraries", "compat"];
    let all: Vec<&str> = lists.into_iter().flat_map(list).collect();
    let c = Compiler::open(&root).unwrap();
    let mut accepted = Vec::new();
    let mut member_errors: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (i, case) in all.iter().enumerate() {
        let Outcome::Refused(problems) = compile(&c, &root.join(format!("lib/case{i}.dart")))
        else {
            accepted.push(case);
            continue;
        };
        // After another error the two may not go on with the same things.
        let is_coded = |p: &Problem| {
            let codes = ["NGX0003", "NGX2339", "NG1006", "NG1010", "NG2028", "NG8002"];
            p.code.is_some_and(|c| codes.contains(&c))
        };
        if !problems.iter().all(is_coded) {
            continue;
        }
        let file = format!("lib/case{i}.dart:");
        for error in printed(&root, &problems) {
            let error = error.strip_prefix(&file).expect(&error).to_string();
            member_errors.entry(case).or_default().push(error);
        }
    }
    assert!(
        sources.len() > 540,
        "only {} cases were found",
        sources.len()
    );
    assert!(accepted.is_empty(), "accepted: {accepted:#?}");

    // The members that the generated code cannot read, and the misuses that have
    // a code of their own: the same errors, in the same places.
    let expected: BTreeMap<&str, Vec<String>> = cases["member_errors"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(case, errors)| {
            let errors = errors.as_array().unwrap().iter();
            let errors = errors.map(|e| e.as_str().unwrap().to_string());
            (case.as_str(), errors.collect())
        })
        .collect();
    assert_eq!(expected, member_errors);
}

/// `tests/eager` has what the official compiler writes with
/// `"defaultChangeDetection": "eager"` where it is not what it writes without it.
#[test]
fn components_are_eager_when_the_project_asks_for_it() {
    let (_dir, root) = package();
    fs::write(
        root.join("ngx.json"),
        r#"{"defaultChangeDetection": "eager"}"#,
    )
    .unwrap();
    let c = Compiler::open(&root).unwrap();
    let eager = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("eager");
    let mut differ = 0;
    for source in discover_sources(&root).unwrap() {
        let name = source.file_stem().unwrap().to_str().unwrap();
        if name.starts_with("refused_") {
            continue;
        }
        let relative = source.strip_prefix(root.join("lib")).unwrap();
        let own = eager.join(relative.with_extension("ngx.dart"));
        differ += usize::from(own.exists());
        let expected = fs::read_to_string(&own)
            .or_else(|_| fs::read_to_string(source.with_extension("ngx.dart")));
        match (compile(&c, &source), expected) {
            (Outcome::Generated { text, .. }, Ok(expected)) => {
                assert_eq!(expected, text, "eager: {name}.ngx.dart")
            }
            (Outcome::Nothing(_), Err(_)) => {}
            (other, _) => panic!("eager: {name}: {other:?}"),
        }
    }
    assert!(differ >= 40, "{differ}");
    fs::write(
        root.join("ngx.json"),
        r#"{"defaultChangeDetection": "lazy"}"#,
    )
    .unwrap();
    let error = Compiler::open(&root)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        error.contains("\"defaultChangeDetection\" must be onPush or eager."),
        "{error}"
    );
}
