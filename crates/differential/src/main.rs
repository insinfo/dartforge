//! `dartforge-differential [options]` — corpus report.
//! `dartforge-differential contract [-o docs/CONTRATO-DDC.md]` — generates the contract document.
//!
//! Some lines this binary prints are parsed by CI (`.github/actions/harness`,
//! `.github/workflows/*.yml`, `scripts/ci-scoreboard.ps1`): `(N programs in X s)`,
//! the `determinism…: ` verdicts and, on stderr in determinism mode, the lines
//! with `worker`, `line N:`, `  a: `/`  b: ` and `warning`. Change them together
//! with those consumers.

use std::path::PathBuf;
use std::time::Duration;

use dartforge_differential::{
    Environment, Limiter, Options, Program, ProgramIr, contract, corpus, dartforge_native_ir,
    emit_corpus_ir, format_ir_report, format_report, in_parallel, ir_differences, list, run_corpus,
};

const USAGE: &str = "usage:
  dartforge-differential [--native|--wasm [--gc-stress] [--optimize]] [--production [--level N]] [--corpus DIR] [--filter TEXT] [--no-forge] [--no-cache] [--jobs N] [--limit SEC] [--exec-limit SEC] [--quiet]
      runs dart run × [ddc+node or native] × dartforge on each program and prints the report
      (two oracle SDKs: DARTFORGE_DART_SDK, the 3.6.2 floor, and DARTFORGE_DART_SDK_3_13;
      each program goes to the smallest SDK that covers its `// requer-dart: x.y` and
      `// @dart=x.y`, and DartForge receives the same --language-version; `// erro-de-compilacao`
      marks a negative program; `PENDENTES` in the corpus directory lists what still fails
      because of an unimplemented feature — docs/VERSOES-LINGUAGEM.md §5)
      (--gc-stress: the native executable runs with DARTFORGE_GC_STRESS=1, collecting before
      every allocation, or fewer with a very deep stack — a program only passes if it also
      passes this way; docs/NATIVO-PLANO.md G7)
      (--optimize: the native executable is the production one, `aot --optimize` — LTO and
      method-table pruning; docs/NATIVO-PODA-DE-TABELAS.md)
      (exit code 0 if all match; 1 if any fails)
      --shard K/N runs only shard K of N of the corpus (index % N == K-1;
      works in every mode — it is how CI splits the native corpus across machines)
      --production adds the fourth executor: the production profile
      (dartforge-jsprod, single pruned file) — the report then compares
      VM × our development × our production (docs/JS-PRODUCAO.md)
      --level N runs the production profile at -ON (1-4, default 2, the
      dart2js levels); at 3 and 4 the programs listed in
      crates/differential/production_levels.tsv (they rely on a check the
      level drops) are reported as excluded (docs/JS-PRODUCAO-TAMANHO.md §21)
      --jit runs the native backend through the ORCv2 JIT (dartforge-run-ir, next
      to this binary or in DARTFORGE_RUN_IR) instead of AOT; --jit-aot
      also runs the AOT of the SAME IR, lists every program where the two
      diverge (JIT≠AOT) and measures the time of each profile (docs/JIT.md)
      --matrix FILE appends to FILE (TSV) the state of each program in the
      profile — supported, rejected, divergent, not measured; the profile is `--profile NAME`, otherwise aot,
      aot-gc-stress, jit or js-dev (and js-prod with --production). scripts/matrix.py
      merges the files into docs/MATRIZ.md (V02)
  dartforge-differential contract [--corpus DIR] [-o FILE]
      compiles each program with dartdevc and writes docs/CONTRATO-DDC.md
  dartforge-differential verify [--corpus DIR] [--filter TEXT]
      only the oracles: each program must run under dart run and match ddc+node;
      a `// vm-wrong:` program's expected output must differ from the VM's and
      be exactly what dart2js -O2 prints; that of a `// sdk-wrong:` program
      must differ from what the VM, dart2js -O2 and ddc+node print; on a
      `// prod-follows-dart2js:` program the VM, ddc and dart2js -O1 differ
  dartforge-differential determinism [--native [--run]] [--production] [--filter TEXT] [--workers 1,4,8]
      runs the same corpus with each number of workers and requires an
      identical report. With --native it compares the LLVM IR emitted for each
      program, without Clang, linking or running (DARTFORGE_IR_PARALLEL_MAX limits
      the concurrent emissions; default 2); --run goes back to compiling and
      running everything and comparing the report (and the IR, with DARTFORGE_KEEP_IR=1)";

/// Digest of all the emitted LLVM IR, to compare runs.
///
/// Each program's `.ll` stays in `<output>/.df_tmp/*.ll` when
/// `DARTFORGE_KEEP_IR` is set. Sorts by path before hashing, otherwise the
/// directory read order would enter the digest and the test would report a
/// difference where there is none.
fn digest_ir(root: &std::path::Path) -> u64 {
    let mut files: Vec<PathBuf> = Vec::new();
    fn collect(dir: &std::path::Path, acc: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect(&p, acc);
            } else if p.extension().is_some_and(|x| x == "ll") {
                acc.push(p);
            }
        }
    }
    collect(root, &mut files);
    files.sort();
    let mut h: u64 = 0xcbf29ce484222325;
    for a in &files {
        let name = a
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let contents = std::fs::read(a).unwrap_or_default();
        for b in name.as_bytes().iter().chain(contents.iter()) {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// Prints the first differing line of `a` and `b` on stderr. The `line N:`,
/// `a: ` and `b: ` lines are picked up by CI (see the module docs).
fn print_first_difference(a: &str, b: &str) {
    let mut la = a.lines();
    let mut lb = b.lines();
    let mut n = 1;
    loop {
        match (la.next(), lb.next()) {
            (Some(x), Some(y)) if x == y => n += 1,
            (x, y) => {
                eprintln!("  line {n}:");
                eprintln!("    a: {}", x.unwrap_or("(end)"));
                eprintln!("    b: {}", y.unwrap_or("(end)"));
                return;
            }
        }
    }
}

/// Determinism of the native backend without running (PESQUISA-OTIMIZACAO
/// §11): with each number of workers, emits the LLVM IR of all programs and
/// requires the same digest (or the same error) program by program. The IR is
/// the input of the object cache key: if it changes with the completion order,
/// the cache misses and Clang runs for nothing. The executable is a function
/// of the IR, of the Clang version and of the runtime `.lib`; what can change
/// with the completion order is our code, and it shows up entirely in the IR.
/// The executable's correctness is the business of `--native` without
/// `determinism` (ESTADO.md §3.2).
fn ir_determinism(env: &Environment, programs: &[Program], workers: &[usize]) {
    let limiter = Limiter::from_env();
    eprintln!(
        "IR mode: emission only (no Clang, linking or running), at most {} concurrent emission(s)",
        limiter.max()
    );
    let mut reference: Option<(usize, Vec<ProgramIr>)> = None;
    let mut first: Option<(String, usize)> = None;
    for n in workers {
        let start = std::time::Instant::now();
        let current = emit_corpus_ir(env, programs, *n, &limiter);
        let sec = start.elapsed().as_secs_f64();
        // The `worker(s)` lines are picked up by CI (see the module docs).
        match &reference {
            None => {
                eprintln!(
                    "{n} worker(s): reference ({} programs, {sec:.1} s)",
                    programs.len()
                );
                reference = Some((*n, current));
            }
            Some((n0, r0)) => {
                let diff = ir_differences(r0, &current);
                if diff.is_empty() {
                    eprintln!("{n} worker(s): identical to {n0} ({sec:.1} s)");
                    continue;
                }
                eprintln!(
                    "{n} worker(s): LLVM IR DIFFERENT from {n0} in {} program(s) ({sec:.1} s):",
                    diff.len()
                );
                for d in &diff {
                    eprintln!("  {d}");
                }
                if first.is_none() {
                    first = r0
                        .iter()
                        .zip(&current)
                        .find(|(x, y)| x != y)
                        .map(|(x, _)| (x.name.clone(), *n));
                }
            }
        }
    }
    let Some((_, r0)) = reference else { return };
    print!("{}", format_ir_report(&r0));
    // The verdict lines are parsed by CI (see the module docs).
    match first {
        None => println!("determinism (IR): identical with {workers:?} workers"),
        Some((name, n)) => {
            if let Some(p) = programs.iter().find(|p| p.name == name) {
                investigate_divergence(env, p, n, &limiter);
            }
            println!("determinism (IR): FAILED");
            std::process::exit(1);
        }
    }
}

/// For the first divergent program: emits it alone and then `n` times in
/// parallel, writes both texts to `target/differential/determinism/` and
/// shows the first differing line. If the difference does not reproduce with
/// the program in isolation, it depends on the rest of the corpus (state
/// shared between emissions), and that is said too.
fn investigate_divergence(env: &Environment, program: &Program, n: usize, limiter: &Limiter) {
    let dir = env.work_dir.join("determinism");
    let _ = std::fs::create_dir_all(&dir);
    let text = |r: Result<String, String>| r.unwrap_or_else(|e| format!("ERROR: {e}\n"));
    let alone = text(limiter.run(|| dartforge_native_ir(env, program)));
    let copies = vec![program.clone(); n.max(1)];
    let concurrent = in_parallel(
        &copies,
        n,
        |p| text(limiter.run(|| dartforge_native_ir(env, p))),
        |_| {},
    );
    let other = concurrent
        .iter()
        .find(|t| **t != alone)
        .unwrap_or(&concurrent[0]);
    let (a, b) = (
        dir.join(format!("{}.1.ll", program.name)),
        dir.join(format!("{}.{n}.ll", program.name)),
    );
    let _ = std::fs::write(&a, &alone);
    let _ = std::fs::write(&b, other);
    eprintln!(
        "{}: emitted alone into {} and {n}× in parallel into {}",
        program.name,
        a.display(),
        b.display()
    );
    if *other == alone {
        eprintln!("  identical in isolation: the difference depends on the rest of the corpus");
    } else {
        print_first_difference(&alone, other);
    }
}

fn main() {
    dartforge_emit_native::verify_addresses();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut env = Environment::detect();
    let mut corpus = env.root.join("corpus/js");
    let mut filter: Option<String> = None;
    let mut shard: Option<(usize, usize)> = None;
    let mut op = Options::default();
    let mut doc_output = env.root.join("docs/CONTRATO-DDC.md");
    let mut quiet = false;
    let mut mode = "report";
    let mut workers: Vec<usize> = vec![1, 4, 8];
    let mut execute = false;
    let mut matrix: Option<PathBuf> = None;
    let mut profile: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "contract" | "verify" | "determinism" => {
                mode = match args[i].as_str() {
                    "contract" => "contract",
                    "verify" => "verify",
                    _ => "determinism",
                }
            }
            "--workers" => {
                i += 1;
                workers = args[i]
                    .split(',')
                    .map(|n| n.trim().parse().expect("--workers 1,4,8"))
                    .collect();
            }
            "--corpus" => {
                i += 1;
                // Absolute: `dartforge` and `dart run` run in the program's
                // directory, and a path relative to the root would not be
                // found from there.
                corpus = std::path::absolute(&args[i]).unwrap_or_else(|_| PathBuf::from(&args[i]));
            }
            "--filter" => {
                i += 1;
                filter = Some(args[i].clone());
            }
            "--shard" => {
                i += 1;
                shard = Some(corpus::parse_shard(&args[i]).unwrap_or_else(|e| {
                    eprintln!("{e}");
                    std::process::exit(2)
                }));
            }
            "--matrix" => {
                i += 1;
                matrix = Some(PathBuf::from(&args[i]));
            }
            "--profile" => {
                i += 1;
                profile = Some(args[i].clone());
            }
            "-o" => {
                i += 1;
                doc_output = PathBuf::from(&args[i]);
            }
            "--jobs" => {
                i += 1;
                op.threads = args[i].parse().expect("--jobs N");
            }
            "--limit" => {
                i += 1;
                env.timeout = Duration::from_secs(args[i].parse().expect("--limit SEC"));
            }
            "--exec-limit" => {
                i += 1;
                env.native_timeout =
                    Duration::from_secs(args[i].parse().expect("--exec-limit SEC"));
            }
            "--no-forge" => op.with_forge = false,
            "--native" => op.native = true,
            // The native mode compiled to WebAssembly (`compile-wasm`), run by
            // `dartforge-wasm-run` (DARTFORGE_WASM_RUN or next to this binary).
            "--wasm" => {
                // As `compile-wasm` and `dart compile wasm`: always optimized.
                (op.native, op.wasm) = (true, true);
                env.optimize = true;
            }
            // JIT: the same native mode (VM as the reference), run by
            // dartforge-run-ir; --jit-aot also links the AOT of the same IR.
            "--jit" => (op.native, op.jit) = (true, true),
            "--jit-aot" => (op.native, op.jit, op.jit_aot) = (true, true, true),
            "--gc-stress" => env.gc_stress = true,
            "--optimize" => env.optimize = true,
            "--run" => execute = true,
            "--production" => op.with_production = true,
            // The production profile's optimization level (`-O1`…`-O4`).
            "--level" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse::<u8>().ok()) {
                    Some(n @ 1..=4) => dartforge_differential::levels::set_level(n),
                    _ => {
                        eprintln!("--level takes 1, 2, 3 or 4\n{USAGE}");
                        std::process::exit(2);
                    }
                }
            }
            "--no-cache" => env.use_cache = false,
            "--quiet" => quiet = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return;
            }
            other => {
                eprintln!("unknown argument: {other}\n{USAGE}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    // In native mode each program becomes a process that allocates on its own
    // heap; six in parallel have already taken the whole machine's memory.
    // While the native backend is not stable, the default is two — whoever
    // wants more passes `--jobs` explicitly and takes the risk.
    // The same goes for the JS production profile: each program becomes a
    // `dartforge-jsprod` process, which loads the SDK and classifies the 7 MB
    // of `dart_sdk.js`. The machine has 7.7 GB and is shared.
    if (op.native || op.with_production) && op.threads == 0 {
        op.threads = 2;
    }
    if op.wasm {
        dartforge_emit_native::target::select(dartforge_emit_native::target::NativeTarget::Wasm32)
            .expect("select the WebAssembly destination before any compilation");
    }
    let mut programs: Vec<_> = list(&corpus, filter.as_deref())
        .into_iter()
        .map(|p| match env.oracle(&p).map(|sdk| sdk.version) {
            Ok(version) => p.with_sdk(version),
            Err(_) => p,
        })
        .collect();
    if let Some((k, n)) = shard {
        programs = corpus::shard(programs, k, n);
        eprintln!("shard {k}/{n}: {} programs", programs.len());
    }
    if programs.is_empty() {
        eprintln!("no programs in {}", corpus.display());
        std::process::exit(2);
    }
    match mode {
        "contract" => {
            let doc = contract::generate(&env, &programs);
            std::fs::write(&doc_output, doc).expect("write the document");
            println!("{} programs → {}", programs.len(), doc_output.display());
        }
        "determinism" if op.native && !execute => ir_determinism(&env, &programs, &workers),
        "determinism" => {
            // Without `--native`, or with `--run`: the whole report.
            // mold's determinism test (PESQUISA-OTIMIZACAO §11): the same
            // input and the same configuration must give the same output with
            // any number of workers. Here that applies to the report and, in
            // native mode, to the emitted LLVM IR — if the completion order
            // changes the IR, the hash-keyed object cache misses and Clang
            // runs for nothing, which is precisely what dominates compile time.
            // The `.ll` only survives with DARTFORGE_KEEP_IR set, and the
            // variable has to come from the environment: `set_var` is `unsafe`
            // since the 2024 edition (another thread may be reading the
            // environment) and the workspace denies `unsafe_code`. Without it,
            // the IR comparison is skipped and that is said here.
            let compare_ir = op.native && std::env::var_os("DARTFORGE_KEEP_IR").is_some();
            if op.native && !compare_ir {
                // Picked up by CI (`warning`; see the module docs).
                eprintln!("warning: set DARTFORGE_KEEP_IR=1 to also compare the emitted LLVM IR");
            }
            let mut reference: Option<(usize, String, u64)> = None;
            let mut same = true;
            for n in &workers {
                op.threads = *n;
                let results = run_corpus(&env, &programs, op, |_| {});
                let text = format_report(&results);
                let ir = if compare_ir {
                    digest_ir(&env.work_dir.join("native"))
                } else {
                    0
                };
                // The `worker(s)` lines are picked up by CI (see the module docs).
                match &reference {
                    None => {
                        eprintln!("{n} worker(s): reference ({} programs)", programs.len());
                        reference = Some((*n, text, ir));
                    }
                    Some((n0, t0, ir0)) => {
                        let report_ok = *t0 == text;
                        let ir_ok = *ir0 == ir;
                        if report_ok && ir_ok {
                            eprintln!("{n} worker(s): identical to {n0}");
                        } else {
                            same = false;
                            if !report_ok {
                                eprintln!("{n} worker(s): REPORT DIFFERENT from {n0}");
                                print_first_difference(t0, &text);
                            }
                            if !ir_ok {
                                eprintln!(
                                    "{n} worker(s): LLVM IR DIFFERENT from {n0} ({ir0:016x} != {ir:016x})"
                                );
                            }
                        }
                    }
                }
            }
            // The verdict lines are parsed by CI (see the module docs).
            if same {
                println!("determinism: identical output with {workers:?} workers");
            } else {
                println!("determinism: FAILED");
                std::process::exit(1);
            }
        }
        _ => {
            if mode == "verify" {
                op.with_forge = false;
            }
            if op.with_forge {
                match &env.dartforge_bin {
                    Some(b) => eprintln!("dartforge: {}", b.display()),
                    None => {
                        eprintln!("dartforge: binary not found; using `cargo run -p dartforge-cli`")
                    }
                }
            }
            let start = std::time::Instant::now();
            let results = run_corpus(&env, &programs, op, |r| {
                if quiet {
                    return;
                }
                // The same status tags as the report (`report.rs`).
                let status = if r.program.pending && r.forge.is_some() {
                    if r.ok() { "PASSED" } else { "PEND" }
                } else if r.production.is_some() {
                    if r.ok() {
                        "ok"
                    } else if r.forge_vs_reference().is_some() {
                        "FAIL"
                    } else {
                        "PROD!"
                    }
                } else if r.forge.is_some() {
                    if r.ok() { "ok" } else { "FAIL" }
                } else if r.dart.code != 0 {
                    "DART!"
                } else if r.native {
                    "DART"
                } else if r.ddc_as_declared() {
                    "ok"
                } else {
                    "DDC≠VM"
                };
                eprintln!("  {status:<6} {}", r.program.name);
            });
            print!("{}", format_report(&results));
            // Parsed by CI (see the module docs).
            println!(
                "({} programs in {:.1} s)",
                results.len(),
                start.elapsed().as_secs_f64()
            );
            if let Some(file) = &matrix {
                // The four native combinations (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md
                // §7.1): the roots mode and the exceptions mode come from the
                // environment, which the emitter reads (`DARTFORGE_ROOTS`,
                // `DARTFORGE_EXCEPTIONS`); the default (shadow stack, checks)
                // does not enter the name. The profile names are values of the
                // TSV read by `scripts/matrix.py`.
                let suffix = {
                    let mut m = String::new();
                    if std::env::var("DARTFORGE_ROOTS").is_ok_and(|v| v == "maps") {
                        m.push_str("-maps");
                    }
                    if std::env::var("DARTFORGE_EXCEPTIONS").is_ok_and(|v| v == "tables") {
                        m.push_str("-tables");
                    }
                    m
                };
                let name =
                    profile
                        .clone()
                        .unwrap_or_else(|| match (op.native, op.jit, env.gc_stress) {
                            (true, true, _) => format!("jit{suffix}"),
                            (true, false, true) => format!("aot{suffix}-gc-stress"),
                            (true, false, false) if env.optimize => {
                                format!("aot{suffix}-optimized")
                            }
                            (true, false, false) => format!("aot{suffix}"),
                            (false, ..) => "js-dev".to_string(),
                        });
                let lines = dartforge_differential::matrix::tsv(&results, &name);
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(file)
                    .unwrap_or_else(|e| panic!("{}: {e}", file.display()));
                std::io::Write::write_all(&mut f, lines.as_bytes()).expect("write the matrix");
            }
            let all_ok = if op.with_forge {
                // A pending program (`PENDENTES`) must fail; the others, pass.
                // A broken `// vm-wrong:` or `// sdk-wrong:` marker fails the run either way: a
                // pending program would hide it.
                results
                    .iter()
                    .all(|r| r.marker_failure().is_none() && r.ok() != r.program.pending)
            } else if op.native {
                let mut ok = true;
                for r in &results {
                    if let Some(failure) = r.marker_failure() {
                        println!("MARKER {}: {failure}", r.program.name);
                        ok = false;
                    }
                }
                ok && results.iter().all(|r| r.oracle_failure().is_none())
            } else {
                // `verify` also checks each marker with an expected output: the
                // VM must still differ from it, and dart2js -O2 must print it
                // exactly (`// vm-wrong:`), or neither they nor dartdevc print
                // it (`// sdk-wrong:`).
                let mut ok = true;
                for r in &results {
                    if let Some(failure) = dartforge_differential::check_marker(&env, r) {
                        println!("MARKER {}: {failure}", r.program.name);
                        ok = false;
                    }
                }
                ok && results
                    .iter()
                    .all(|r| r.oracle_failure().is_none() && r.ddc_as_declared())
            };
            if !all_ok {
                std::process::exit(1);
            }
        }
    }
}
