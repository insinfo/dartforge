//! `dartforge-jsprod` — compilation in the production profile.
//!
//! A separate binary, not a `dartforge` subcommand, because
//! `crates/cli/src/main.rs` was another agent's territory
//! (`docs/historico/briefs/BRIEF-JS-PRODUCAO.md` §0.2).

use std::path::PathBuf;

use dartforge_elements::parallel::Memory;
use dartforge_emit_js_production::{OptimizationLevel, Options, WorldReport, compile};

/// The process compiles one program and ends.
#[global_allocator]
static ALLOCATOR: dartforge_allocator::PoolAllocator = dartforge_allocator::PoolAllocator;

const USAGE: &str = "usage: dartforge-jsprod <input.dart> -o <output.js> \
[-O1|-O2|-O3|-O4] \
[--sdk <lib>] [--packages <package_config.json>] [--dart-sdk-js <file>] \
[--no-prune] [--no-members] [--no-user-prune] [--minify|--no-minify] [--verify-stub] [--own-sdk|--sdk-ddc] [--enable-asserts] \
[--omit-implicit-checks] [--trust-primitives] [--omit-late-names|--no-omit-late-names] [--legacy-browsers] [--timings] [--memory=fast|low] [--jobs=N] \
[-Dname=value] [--language-version x.y] [--enable-experiment=a,b]

Optimization levels, as dart2js (the default here is -O2):
  -O1  closed world and the optimizations that keep the semantics, not minified
  -O2  -O1 plus minification and --omit-late-names
  -O3  -O2 plus --omit-implicit-checks: no implicit downcasts, no covariant or
       dynamic-call argument checks (unsafe: see docs/JS-PRODUCAO-TAMANHO.md §21)
  -O4  -O3 plus --trust-primitives: no index range checks (unsafe)

--legacy-browsers writes a file for browsers without the syntax this compiler uses
by default (??=, ??, ?. and the spread of an object; the default file needs
Chrome 85, Firefox 79 or Safari 14). The file has no syntax newer than ES2017 and
defines globalThis when the browser lacks it, and the newer library functions that
the file uses (at, flat, flatMap, trimStart, trimEnd, Object.fromEntries,
Promise.prototype.finally, queueMicrotask, Symbol.asyncIterator). A regular
expression that the browser refuses, as one with lookbehind, runs on an engine of
ours, only in the file of a program that may need it. Any other browser API that
the program calls through interop, replaceAll for one, is not provided
(docs/JS-PRODUCAO.md, section 4.1). Not available with --sdk-ddc or
--verify-stub.

--verify-stub (or DARTFORGE_JSPROD_VERIFY=stub) emits what the analysis finds
dead as a stub that stops the program with exit code 97. It uses the pruned
DDC SDK and cannot be combined with --own-sdk.

--memory=fast uses every processor (the default); --memory=low uses at most two
threads and gives the memory of each phase back when it ends. Without the option,
DARTFORGE_MEMORY_PROFILE chooses.
--jobs=N limits the threads (default: DARTFORGE_JOBS, or what the memory profile
says). The result is the same for any profile and any N";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut sdk: Option<PathBuf> = None;
    let mut packages: Option<PathBuf> = None;
    let mut dart_sdk_js: Option<PathBuf> = None;
    let mut op = Options::default();
    // As `dart2js`: the first level wins, the flags it implies are combined
    // with the individual ones, and the `--no-…` flags win over both.
    let mut level: Option<OptimizationLevel> = None;
    let (mut minify, mut no_minify) = (false, false);
    let (mut omit_late_names, mut no_omit_late_names) = (false, false);
    let (mut omit_implicit_checks, mut trust_primitives) = (false, false);
    let mut language = dartforge_elements::sdk::LanguageOptions::default();
    let mut timings = false;
    if let Ok(name) = std::env::var("DARTFORGE_MEMORY_PROFILE")
        && Memory::parse(&name).is_none()
    {
        return Err(format!(
            "DARTFORGE_MEMORY_PROFILE={name}: expected fast or low"
        ));
    }
    let mut i = 0;
    while i < args.len() {
        let next = |i: &mut usize| -> Result<PathBuf, String> {
            *i += 1;
            args.get(*i)
                .map(PathBuf::from)
                .ok_or_else(|| USAGE.to_string())
        };
        match args[i].as_str() {
            "-o" => output = Some(next(&mut i)?),
            "--sdk" => sdk = Some(next(&mut i)?),
            "--packages" => packages = Some(next(&mut i)?),
            "--dart-sdk-js" => dart_sdk_js = Some(next(&mut i)?),
            "--timings" => timings = true,
            other if other.starts_with("--memory=") => {
                match Memory::parse(&other["--memory=".len()..]) {
                    Some(m) => dartforge_elements::parallel::set_memory(m),
                    None => return Err(format!("{other}: expected fast or low\n{USAGE}")),
                }
            }
            other if other.starts_with("--jobs=") => {
                let jobs = other["--jobs=".len()..].parse::<usize>();
                match jobs {
                    Ok(n) if n > 0 => dartforge_elements::parallel::set_jobs(n),
                    _ => return Err(format!("{other}: expected a positive number\n{USAGE}")),
                }
            }
            "--no-prune" => op.prune_sdk = false,
            "--no-members" => op.per_member = false,
            "--no-user-prune" => op.prune_user = false,
            "--no-minify" => no_minify = true,
            "--minify" => minify = true,
            "--omit-late-names" => omit_late_names = true,
            "--no-omit-late-names" => no_omit_late_names = true,
            "--omit-implicit-checks" | "--omit-checks" => omit_implicit_checks = true,
            "--trust-primitives" => trust_primitives = true,
            "--legacy-browsers" => op.legacy_browsers = true,
            other if other.starts_with("-O") => {
                let l = OptimizationLevel::parse(other)?;
                match level {
                    Some(previous) => eprintln!(
                        "warning: optimization level '{other}' ignored due to preceding '-O{}'",
                        previous.number()
                    ),
                    None => level = Some(l),
                }
            }
            "--own-sdk" => op.own_sdk = true,
            "--sdk-ddc" => op.own_sdk = false,
            "--enable-asserts" => op.asserts = true,
            "--verify-stub" => {
                op.stub = true;
                op.own_sdk = false;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            other
                if other.starts_with("--language-version")
                    || other.starts_with("--enable-experiment")
                    || other.starts_with("-D")
                    || other == "--define"
                    || other.starts_with("--define=") =>
            {
                let mut rest = args[i + 1..].iter().map(String::as_str);
                let before = rest.len();
                language.read_option(other, &mut rest)?;
                i += before - rest.len();
            }
            other if input.is_none() && !other.starts_with('-') => {
                input = Some(PathBuf::from(other))
            }
            other => return Err(format!("unknown argument: {other}\n{USAGE}")),
        }
        i += 1;
    }
    op = op.with_level(level.unwrap_or(OptimizationLevel::O2));
    op.minify = (op.minify || minify) && !no_minify;
    op.omit_late_names = (op.omit_late_names || omit_late_names) && !no_omit_late_names;
    op.omit_implicit_checks |= omit_implicit_checks;
    op.trust_primitives |= trust_primitives;
    // The verifier's stub mode only exists on the DDC path (`Options::default`,
    // docs/JS-PRODUCAO-SDK-PROPRIO.md section 12): with the own SDK its output
    // stops at startup. `--verify-stub` turns the own SDK off, so both are on
    // only after a later `--own-sdk`, or with `DARTFORGE_JSPROD_VERIFY=stub`.
    if op.stub && op.own_sdk {
        return Err("--verify-stub only exists with the DDC SDK: not with --own-sdk".into());
    }
    if op.legacy_browsers && !op.own_sdk {
        return Err("--legacy-browsers needs the own SDK (not --sdk-ddc nor --verify-stub)".into());
    }
    let (Some(input), Some(output)) = (input, output) else {
        return Err(USAGE.to_string());
    };
    let runtime = dart_sdk_js.unwrap_or_else(dartforge_emit_js::default_dart_sdk_js);

    // Deep bodies recurse deeply, as in `compile-js`: a dedicated stack.
    let (e2, s2, p2, r2) = (
        input.clone(),
        sdk.clone(),
        packages.clone(),
        runtime.clone(),
    );
    let mut prod = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            if op.own_sdk {
                dartforge_emit_js_production::compile_own_sdk(
                    &e2,
                    s2.as_deref(),
                    p2.as_deref(),
                    op,
                    &language,
                )
            } else {
                compile(&e2, s2.as_deref(), p2.as_deref(), &r2, op, &language)
            }
        })
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "the compilation aborted")??;

    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    // The parts of the deferred imports go next to the main file, as
    // `dart2js`'s: `main.dart.js_1.part.js`.
    let file = output
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    prod.name_parts(&file);
    std::fs::write(&output, &prod.js).map_err(|e| format!("{}: {e}", output.display()))?;
    for (n, text) in &prod.parts {
        let part = output.with_file_name(format!("{file}_{n}.part.js"));
        std::fs::write(&part, text).map_err(|e| format!("{}: {e}", part.display()))?;
    }
    for c in &prod.cycles {
        eprintln!("warning: import cycle between modules: {c}");
    }
    let kb = |n: usize| n as f64 / 1024.0;
    println!(
        "{} -> {} ({:.0} KB; {} modules; user {:.0} KB; runtime {:.0} -> {:.0} KB, {}/{} live units)",
        input.display(),
        output.display(),
        kb(prod.js.len()),
        prod.modules,
        kb(prod.user),
        kb(prod.sdk_before),
        kb(prod.sdk_after),
        prod.sdk_live,
        prod.sdk_units,
    );
    if !prod.parts.is_empty() {
        println!(
            "parts: {} ({:.0} KB)",
            prod.parts.len(),
            kb(prod.parts.iter().map(|(_, t)| t.len()).sum())
        );
    }
    if prod.before_compaction != prod.js.len() {
        println!(
            "compaction: {:.0} -> {:.0} KB",
            kb(prod.before_compaction),
            kb(prod.js.len())
        );
    }
    if timings {
        let total = prod.total.as_secs_f64();
        let mb = |bytes: u64| match bytes {
            0 => String::new(),
            b => format!("{:.0} MB", b as f64 / 1e6),
        };
        println!(
            "{:<28}{:>11}{:>7}{:>12}{:>12}",
            "phase", "time", "", "in use", "peak"
        );
        let line = |name: &str, time: std::time::Duration, memory: u64, peak: u64| {
            let t = time.as_secs_f64();
            let row = format!(
                "{name:<28}{t:>9.3} s{:>6.1}%{:>12}{:>12}",
                100.0 * t / total,
                mb(memory),
                mb(peak)
            );
            println!("{}", row.trim_end());
        };
        for p in &prod.phases {
            line(p.name, p.time, p.memory, p.peak);
        }
        line(
            "total",
            prod.total,
            0,
            dartforge_instrument::peak_memory().unwrap_or(0),
        );
    }
    if let Some((origin, t)) = prod.index {
        let from = match origin {
            dartforge_emit_js_production::cache::Origin::Cache => "from the cache",
            dartforge_emit_js_production::cache::Origin::Built => "built",
        };
        println!(
            "runtime: index {from} in {:.0} ms; pruning {:.0} ms",
            t.as_secs_f64() * 1000.0,
            prod.prune_time.as_secs_f64() * 1000.0
        );
    }
    if let Some(m) = &prod.world {
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
        let e = &m.stats;
        println!(
            "world: classes {}/{} instantiated + {} type only; functions {}/{}; {} selectors; {} round(s), {} whole; world {:.0} ms, emission {:.0} ms, verifier {:.0} ms",
            e.instantiated_classes,
            e.user_classes,
            e.type_classes,
            e.live_functions,
            e.user_functions,
            e.selectors,
            m.rounds,
            m.whole_rounds,
            ms(m.world_time),
            ms(m.emit_time),
            ms(m.verify_time),
        );
        let fixes = std::env::var("DARTFORGE_JSPROD_FIXES").ok();
        for line in verifier_lines(m, fixes.as_deref()) {
            eprintln!("verifier: {line}");
        }
        if let Some(n) = m.inconsistencies {
            println!("world check: {n} inconsistency(ies)");
        }
        if m.pruning_disabled {
            eprintln!(
                "warning: the reachability analysis did not converge in {} round(s): the file went out without pruning the user code",
                m.rounds
            );
            // `DARTFORGE_JSPROD_STRICT=1`: not converging is an error (the
            // production CI).
            if std::env::var("DARTFORGE_JSPROD_STRICT").is_ok_and(|v| v == "1") {
                return Err(
                    "the reachability analysis did not converge (DARTFORGE_JSPROD_STRICT=1)".into(),
                );
            }
        }
    }
    Ok(())
}

fn verifier_lines(report: &WorldReport, setting: Option<&str>) -> Vec<String> {
    let Some(value) = setting else {
        return Vec::new();
    };
    let limit = value.parse().unwrap_or(20usize);
    // Signature passes can rediscover a dependency. Keep discovery order.
    let mut seen = rustc_hash::FxHashSet::default();
    let fixes: Vec<_> = report.fixes.iter().filter(|s| seen.insert(*s)).collect();
    let mut lines = Vec::new();
    if fixes.len() > limit {
        lines.push(format!(
            "{} dependencies; DARTFORGE_JSPROD_FIXES=N shows more",
            fixes.len()
        ));
    }
    lines.extend(fixes.into_iter().take(limit).cloned());
    for s in report.no_element.iter().take(20) {
        lines.push(format!("pending reference with no element: {s}"));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifier_output_is_opt_in_and_counts_each_dependency_once() {
        let report = WorldReport {
            fixes: ["b", "a", "b", "c", "a"].map(String::from).into(),
            no_element: vec!["lib.C.m".to_string()],
            ..Default::default()
        };
        assert!(verifier_lines(&report, None).is_empty());
        let lines = verifier_lines(&report, Some("2"));
        assert_eq!(lines.len(), 4);
        assert!(lines[0].starts_with("3 dependencies"));
        assert_eq!(&lines[1..3], ["b", "a"]);
        assert!(lines[3].ends_with("lib.C.m"));
    }
}
