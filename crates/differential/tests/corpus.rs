//! Corpus tests (they need `dart` and `node` on the PATH; run with `--ignored`):
//!
//! ```
//! cargo test -p dartforge-differential --test corpus -- --ignored --nocapture
//! ```

use dartforge_differential::corpus::{sdk_wrong_text_failure, upstream_number};
use dartforge_differential::{
    Environment, Options, format_report, is_registered, list, run_corpus,
};

fn programs(env: &Environment) -> Vec<dartforge_differential::Program> {
    let p = list(&env.root.join("corpus/js"), None);
    assert!(
        p.len() >= 120,
        "the corpus has {} programs; minimum 120",
        p.len()
    );
    p
}

/// Every `// sdk-wrong:` marker names a registered official defect and cites
/// the specification (the check that needs no `dart` or `node`).
#[test]
fn sdk_wrong_markers_name_registered_defects() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let defects = std::fs::read_to_string(root.join("docs/BUGS-DART-UPSTREAM.md")).unwrap();
    let mut problems = Vec::new();
    for dir in ["corpus/js", "corpus/modern", "corpus/native"] {
        for p in list(&root.join(dir), None) {
            let Some(text) = &p.sdk_wrong else { continue };
            if let Some(failure) = sdk_wrong_text_failure(text) {
                problems.push(format!("{}: {failure}", p.name));
            } else if !upstream_number(text).is_some_and(|n| is_registered(&defects, n)) {
                problems.push(format!("{}: {text}: not registered", p.name));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The whole harness on the corpus: prints the report (DartForge included when
/// the binary exists): both oracles must be valid, except for an explicitly
/// declared web-only program rejected by the VM's platform library check.
#[test]
#[ignore]
fn corpus_has_valid_oracles() {
    let env = Environment::detect();
    let programs = programs(&env);
    let op = Options {
        with_forge: env.dartforge_bin.is_some(),
        threads: 0,
        ..Default::default()
    };
    let results = run_corpus(&env, &programs, op, |_| {});
    print!("{}", format_report(&results));
    let invalid: Vec<String> = results
        .iter()
        .filter_map(|r| {
            r.oracle_failure()
                .map(|failure| format!("{}: {failure}", r.program.name))
        })
        .collect();
    assert!(
        invalid.is_empty(),
        "programs with invalid oracles:\n{}",
        invalid.join("\n")
    );
    let vm_valid = results.iter().filter(|r| r.dart.code == 0).count();
    println!(
        "Validated {} programs: {vm_valid} valid VM oracle results, {} declared VM platform rejections; DDC oracle valid for all but the declared DDC defects.",
        results.len(),
        results.len() - vm_valid
    );
}

/// `dartdevc`+Node reproduces the VM on 100% of the corpus, except the
/// programs whose header declares `// diverge-ddc: reason` or
/// `// ddc-wrong: reason` — those must actually diverge — and the
/// `// sdk-wrong:` ones, where both are wrong. The markers with an expected
/// output must hold too: the VM differs from it and `dart2js -O2` prints it
/// exactly (`vm-wrong`), or none of the three official tools prints it
/// (`sdk-wrong`).
#[test]
#[ignore]
fn ddc_matches_dart_run() {
    let env = Environment::detect();
    let programs = programs(&env);
    let results = run_corpus(
        &env,
        &programs,
        Options {
            with_forge: false,
            threads: 0,
            ..Default::default()
        },
        |_| {},
    );
    let mut problems = Vec::new();
    for r in &results {
        if let Some(failure) = r.oracle_failure() {
            problems.push(format!("{}: {failure}", r.program.name));
            continue;
        }
        if let Some(failure) = dartforge_differential::check_marker(&env, r) {
            problems.push(format!("{}: {failure}", r.program.name));
        }
        if r.program.sdk_wrong.is_some() {
            continue;
        }
        let declared = r
            .program
            .diverge_ddc
            .as_deref()
            .or(r.program.ddc_wrong.as_deref());
        match (r.ddc_vs_dart(), declared) {
            (Some(d), None) => problems.push(format!(
                "{}: DDC ≠ VM ({d:?}); ddc stderr: {}",
                r.program.name,
                r.ddc.first_stderr_line()
            )),
            (None, Some(m)) => problems.push(format!(
                "{}: declares a divergence ({m}) but the outputs match",
                r.program.name
            )),
            _ => {}
        }
    }
    let declared: Vec<&str> = results
        .iter()
        .filter_map(|r| r.program.diverge_ddc.as_deref())
        .collect();
    println!(
        "{} programs; {} with a declared divergence: {:?}",
        results.len(),
        declared.len(),
        declared
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
