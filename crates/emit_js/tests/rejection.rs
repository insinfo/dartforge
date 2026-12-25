//! The programs the JS compilers refuse are the ones the CFE refuses.
//!
//! `rejection/cfe_3_6_2.txt` has programs with the verdict the official compiler
//! gave them. The ones it accepts must pass with no error, which matters more
//! than the rest: they are the programs an analyzer-like checker would refuse.

use dartforge_elements::model::LibraryId;
use dartforge_elements::sdk::SdkLayout;
use dartforge_emit_js::rejection::{self, CompileError};
use dartforge_types::{CoreTypes, TypeTable};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// The errors of `files`, loaded as the roots of one program.
fn errors(files: &[PathBuf], packages: Option<&Path>) -> Vec<CompileError> {
    let sdk = SdkLayout::load(&SdkLayout::discover().expect("an SDK"), "dartdevc").unwrap();
    let mut interner = dartforge_intern::Interner::new();
    let roots: Vec<&Path> = files.iter().map(PathBuf::as_path).collect();
    let (program, load) = dartforge_elements::load::load_lenient_entries(
        &roots,
        &sdk,
        packages,
        &mut interner,
        None,
        None,
        None,
    );
    let mut table = TypeTable::new();
    table.for_compile = true;
    table.web_target = true;
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, diags, units) =
        dartforge_types::resolve_outline_with_units(&program, &interner, &mut table, &core);
    let user: Vec<LibraryId> = (0..program.libraries.len() as u32)
        .map(LibraryId)
        .filter(|l| !program.library(*l).is_sdk)
        .collect();
    let (bodies, body_diags, body_units) = dartforge_types::infer_library_bodies_with_units(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &user,
        true,
    );
    let typed = (units.iter().map(|u| Some(*u)).zip(diags))
        .chain(body_units.iter().copied().zip(body_diags))
        .collect();
    let mut found = rejection::load_errors(&program, &load);
    found.extend(dartforge_emit_js::js_errors(
        &mut rejection::Analyzed {
            program: &program,
            interner: &interner,
            table: &mut table,
            core: &core,
            outline: &outline,
            bodies: &bodies,
            libraries: &user,
            inferred: &user.iter().copied().collect(),
            bounds: None,
        },
        typed,
    ));
    found
}

fn check() {
    let cases = include_str!("rejection/cfe_3_6_2.txt");
    let tmp = tempfile::tempdir().unwrap();
    // Errors carry the canonical path of their file.
    let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
    let mut files = Vec::new();
    let mut verdicts = Vec::new();
    for (i, case) in cases.split("\n=== ").skip(1).enumerate() {
        let (verdict, source) = case.split_once('\n').unwrap();
        let file = dir.join(format!("case_{i}.dart"));
        std::fs::write(&file, source).unwrap();
        files.push(file);
        verdicts.push((verdict, source));
    }
    let mut found: HashMap<String, Vec<CompileError>> = HashMap::new();
    for e in errors(&files, None) {
        found.entry(e.file.clone()).or_default().push(e);
    }
    let mut wrong = Vec::new();
    for (file, (verdict, source)) in files.iter().zip(&verdicts) {
        let ours = found.remove(&*file.to_string_lossy()).unwrap_or_default();
        let as_expected = match verdict.split(' ').next() {
            Some("accepted" | "missed") => ours.is_empty(),
            Some("refused") => !ours.is_empty(),
            // A program of many independent errors: none of the lines escapes.
            Some("every") => (verdict.split(' ').skip(1))
                .all(|l| ours.iter().any(|e| e.line == l.parse::<usize>().unwrap())),
            _ => panic!("unknown verdict {verdict}"),
        };
        if !as_expected {
            let ours: Vec<String> = ours.iter().map(CompileError::headline).collect();
            wrong.push(format!("{verdict}:\n{source}\nours: {ours:#?}"));
        }
    }
    assert!(verdicts.len() > 400, "only {} cases", verdicts.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    assert!(found.is_empty(), "errors outside the cases: {found:#?}");
}

/// `rejection/js_interop_3_6_2.txt`: programs with every error of JavaScript
/// interop that `dart2js` gives them, at its place and with its text.
fn check_interop() {
    let cases = include_str!("rejection/js_interop_3_6_2.txt");
    let tmp = tempfile::tempdir().unwrap();
    let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
    std::fs::create_dir_all(dir.join("js/lib")).unwrap();
    std::fs::write(dir.join("js/lib/js.dart"), PACKAGE_JS).unwrap();
    let packages = dir.join("package_config.json");
    let config = r#"{"configVersion": 2, "packages": [
        {"name": "js", "rootUri": "js/", "packageUri": "lib/", "languageVersion": "2.19"},
        {"name": "cases", "rootUri": "./", "languageVersion": "3.6"}]}"#;
    std::fs::write(&packages, config).unwrap();
    let mut files = Vec::new();
    let mut expected = Vec::new();
    for case in cases.split("\n=== ").skip(1) {
        let (name, rest) = case.split_once('\n').unwrap();
        let (source, errors) = rest.split_once("--- errors").unwrap();
        let file = dir.join(format!("{}.dart", name.trim_end_matches(" ~")));
        std::fs::write(&file, source).unwrap();
        files.push(file);
        let mut errors: Vec<&str> = (errors
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#')))
        .collect();
        errors.sort_unstable();
        expected.push((name, source, errors));
    }
    let mut found: HashMap<String, Vec<String>> = HashMap::new();
    for e in errors(&files, Some(&packages)) {
        let text = format!("{}:{} {}", e.line, e.column, e.message);
        found.entry(e.file).or_default().push(text);
    }
    let mut wrong = Vec::new();
    for (file, (name, source, expected)) in files.iter().zip(&expected) {
        let mut ours = found.remove(&*file.to_string_lossy()).unwrap_or_default();
        ours.sort_unstable();
        // `~`: the errors of constants, whose places differ.
        let same = if name.ends_with(" ~") {
            let texts = |l: &[String]| -> BTreeSet<String> {
                let text = |m: &String| m.split_once(' ').unwrap().1.to_owned();
                l.iter().map(text).collect()
            };
            let expected: Vec<String> = expected.iter().map(|m| m.to_string()).collect();
            texts(&ours) == texts(&expected)
        } else {
            ours == *expected
        };
        if !same {
            wrong.push(format!(
                "{name}:\n{source}\nexpected: {expected:#?}\nours: {ours:#?}"
            ));
        }
    }
    assert!(files.len() > 200, "only {} cases", files.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    assert!(found.is_empty(), "errors outside the cases: {found:#?}");
}

/// The annotations of `package:js` 0.6.
const PACKAGE_JS: &str = "class JS { final String? name; const JS([this.name]); }
class _Anonymous { const _Anonymous(); }
class _StaticInterop { const _StaticInterop(); }
const _Anonymous anonymous = _Anonymous();
const _StaticInterop staticInterop = _StaticInterop();
class _TrustTypes { const _TrustTypes(); }
const _TrustTypes trustTypes = _TrustTypes();
class JSExport { final String name; const JSExport([this.name = '']); }
";

#[test]
fn the_verdicts_are_the_cfes() {
    with_stack(check);
}

#[test]
fn the_interop_errors_are_those_of_dart2js() {
    with_stack(check_interop);
}

/// The inference of the batch recurses more than a test thread's stack holds.
fn with_stack(test: fn()) {
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}
