//! The programs the JS compilers refuse are the ones the CFE refuses.
//!
//! `rejection/cfe_3_6_2.txt` has programs with the verdict the official compiler
//! gave them. The ones it accepts must pass with no error, which matters more
//! than the rest: they are the programs an analyzer-like checker would refuse.
//! `rejection/cfe_3_14_5.txt` has the verdicts that change with the libraries of
//! 3.14.5 (`DARTFORGE_SDK_LIB_3_14`), the front end that goes with them.

use dartforge_elements::model::LibraryId;
use dartforge_elements::sdk::SdkLayout;
use dartforge_emit_js::rejection::{self, CompileError};
use dartforge_types::{CoreTypes, TypeTable};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[path = "rejection/integer_literals.rs"]
mod integer_literals;

/// The errors of `files`, loaded as the roots of one program for the web or for
/// a native target.
fn errors(files: &[PathBuf], sdk_lib: &Path, web: bool) -> Vec<CompileError> {
    let sdk = SdkLayout::load(sdk_lib, "dartdevc").unwrap();
    let mut interner = dartforge_intern::Interner::new();
    let roots: Vec<&Path> = files.iter().map(PathBuf::as_path).collect();
    let (program, load) = dartforge_elements::load::load_lenient_entries(
        &roots,
        &sdk,
        None,
        &mut interner,
        None,
        None,
        None,
    );
    let mut table = TypeTable::new();
    table.for_compile = true;
    table.web_target = web;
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
    found.extend(rejection::errors(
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

/// The cases of a file: the verdict and the source.
fn cases(text: &str) -> Vec<(&str, &str)> {
    (text.split("\n=== ").skip(1))
        .map(|case| case.split_once('\n').unwrap())
        .collect()
}

/// Checks the verdicts with the library `sdk_lib`; those of `changed` take the
/// place of the ones of 3.6.2.
fn check(sdk_lib: &Path, changed: &str) {
    let changed = cases(changed);
    let mut used = vec![0; changed.len()];
    let tmp = tempfile::tempdir().unwrap();
    // Errors carry the canonical path of their file.
    let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
    let mut files = Vec::new();
    let mut verdicts = Vec::new();
    for (i, (verdict, source)) in cases(include_str!("rejection/cfe_3_6_2.txt"))
        .into_iter()
        .enumerate()
    {
        let new = changed.iter().position(|(_, s)| {
            let s = s.trim_end();
            // The long programs, by their beginning: the accepted one of the
            // pair, since the refused one keeps its verdict.
            s.strip_suffix("\n...")
                .map_or(source.trim_end() == s, |start| {
                    verdict == "accepted" && source.starts_with(start)
                })
        });
        let verdict = new.map_or(verdict, |n| {
            used[n] += 1;
            changed[n].0
        });
        let file = dir.join(format!("case_{i}.dart"));
        std::fs::write(&file, source).unwrap();
        files.push(file);
        verdicts.push((verdict, source));
    }
    let mut found: HashMap<String, Vec<CompileError>> = HashMap::new();
    assert!(
        used.iter().all(|&n| n == 1),
        "changed cases found: {used:?}"
    );
    for e in errors(&files, sdk_lib, true) {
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

/// [`check`] in a thread of its own: the inference of the batch recurses more
/// than a test thread's stack holds.
fn check_in_thread(sdk_lib: PathBuf, changed: &'static str) {
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(move || check(&sdk_lib, changed))
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn the_verdicts_are_the_cfes() {
    check_in_thread(SdkLayout::discover().expect("an SDK"), "");
}

#[test]
fn the_verdicts_of_3_14_are_the_cfes() {
    let Some(lib) = std::env::var_os("DARTFORGE_SDK_LIB_3_14") else {
        eprintln!("DARTFORGE_SDK_LIB_3_14 not set; test skipped");
        return;
    };
    check_in_thread(lib.into(), include_str!("rejection/cfe_3_14_5.txt"));
}
