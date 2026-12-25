//! The compile-time errors of many files, for comparing them with the CFE's.
//!
//! ```text
//! compile_errors LIST PACKAGES [--batch N] [--enable-experiment=a,b]
//! ```
//!
//! `LIST` has one Dart file per line. Each batch is loaded as one program whose
//! roots are its files, and goes through the phases of `compile-js` up to
//! [`dartforge_emit_js::rejection`]; the errors come out one per line, as
//! `code<TAB>path:line:column: Error: message`. A file with a load error
//! (syntax, a missing import) has only those.

use dartforge_elements::load::load_lenient_entries;
use dartforge_elements::sdk::SdkLayout;
use dartforge_emit_js::{LanguageOptions, rejection};
use dartforge_types::{CoreTypes, TypeTable};
use std::path::{Path, PathBuf};

fn main() {
    let child = std::thread::Builder::new().stack_size(1 << 30).spawn(run);
    child.expect("a thread").join().expect("the tool");
}

fn run() {
    let mut args = std::env::args().skip(1);
    let (list, packages) = match (args.next(), args.next()) {
        (Some(l), Some(p)) => (l, PathBuf::from(p)),
        _ => panic!("usage: compile_errors LIST PACKAGES [--batch N] [--enable-experiment=a,b]"),
    };
    let mut batch = 250;
    let mut language = LanguageOptions::default();
    let rest: Vec<String> = args.collect();
    let mut rest = rest.iter().map(String::as_str);
    while let Some(a) = rest.next() {
        if a == "--batch" {
            batch = rest.next().and_then(|v| v.parse().ok()).expect("a number");
        } else if !language.read_option(a, &mut rest).expect("an option") {
            panic!("unknown option {a}");
        }
    }
    let mut sdk = SdkLayout::load(&SdkLayout::discover().expect("an SDK"), "dartdevc").unwrap();
    language
        .apply(&mut sdk)
        .expect("a language version of the SDK");
    let files: Vec<PathBuf> = std::fs::read_to_string(list)
        .expect("the list")
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    for part in files.chunks(batch) {
        let roots: Vec<&Path> = part.iter().map(PathBuf::as_path).collect();
        for (code, line) in judge(&roots, &sdk, &packages) {
            println!("{code}\t{line}");
        }
        eprintln!("{} files", part.len());
    }
}

fn judge(roots: &[&Path], sdk: &SdkLayout, packages: &Path) -> Vec<(String, String)> {
    let mut interner = dartforge_intern::Interner::new();
    let cache = dartforge_elements::SdkCache::open_or_build(sdk, "dartdevc")
        .ok()
        .map(|(c, _)| c);
    let (program, load) =
        load_lenient_entries(roots, sdk, Some(packages), &mut interner, cache, None, None);
    let mut table = TypeTable::new();
    table.for_compile = true;
    table.web_target = true;
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, diags, units) =
        dartforge_types::resolve_outline_with_units(&program, &interner, &mut table, &core);
    let user: Vec<_> = (0..program.libraries.len() as u32)
        .map(dartforge_elements::model::LibraryId)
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
    let inferred = user.iter().copied().collect();
    let of_load = rejection::load_errors(&program, &load);
    let of_types = rejection::errors(
        &mut rejection::Analyzed {
            program: &program,
            interner: &interner,
            table: &mut table,
            core: &core,
            outline: &outline,
            bodies: &bodies,
            libraries: &user,
            inferred: &inferred,
            bounds: None,
        },
        typed,
    );
    let broken: std::collections::HashSet<String> =
        of_load.iter().map(|e| e.file.clone()).collect();
    let code = |e: &rejection::CompileError, of_load: bool| match (e.code, of_load) {
        (Some(c), _) => c.to_string(),
        (None, true) => "(load)".to_string(),
        (None, false) => "(none)".to_string(),
    };
    of_load
        .iter()
        .map(|e| (code(e, true), e.headline()))
        .chain(
            of_types
                .iter()
                .filter(|e| !broken.contains(&e.file))
                .map(|e| (code(e, false), e.headline())),
        )
        .collect()
}
