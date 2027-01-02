//! Byte-for-byte comparison and the text report.
//!
//! Several report lines are parsed by CI (`scripts/ci-scoreboard.ps1`,
//! `.github/actions/harness/action.yml`, `.github/workflows/*.yml`): the
//! status tags `DART!` and `FAIL`, the scoreboard lines (`DartForge …: N/M
//! ok`, `Pending (PENDENTES): …`, `DDC×VM: …`), the failure-group headings
//! (`Failures by first stderr line …`), the `--jit-aot` section
//! (`JIT × AOT: …`, `JIT≠AOT `, `Post-IR times`, `  JIT `/`  AOT `,
//! `  ratio `, `  timed out in both`) and the IR report footer
//! (`N programs: …`). Change them together with those consumers.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Write;

use dartforge_emit_native::summary::IrSummary;

use crate::corpus::Program;
use crate::process::{Output, TIMEOUT_CODE};

/// Result of a program across the executors. `forge` is `None` with
/// `--no-forge`; `production` only exists with `--production`.
#[derive(Debug, Clone)]
pub struct ProgramResult {
    pub program: Program,
    pub dart: Output,
    pub ddc: Output,
    pub forge: Option<Output>,
    /// `forge` is the native backend, not the development JS.
    pub native: bool,
    /// The JS production profile (`dartforge-jsprod`, single pruned file).
    pub production: Option<Output>,
    /// The production profile's own reference, when it is not the one of the
    /// development profile: `dart2js -O1` with `// prod-follows-dart2js:`, or
    /// the web VM when a combined native/JS run uses a direct native VM.
    pub production_oracle: Option<Output>,
    /// With `--jit`/`--jit-aot`: `forge` came from the ORCv2 JIT, and this
    /// holds its time and, with `--jit-aot`, the AOT of the same IR.
    pub jit: Option<JitRun>,
    /// `--wasm`: dart2wasm's output, the second reference of the WebAssembly
    /// target (`dart` stays the VM's). A program passes when it matches either:
    /// where they differ, both are the behavior of a Dart implementation —
    /// dart2wasm for what the web platform lacks (`dart:io`, isolates,
    /// `dart:ffi`), the VM for implementation details dart2wasm changes
    /// (internal class names, error texts, JavaScript string casing).
    pub alternative: Option<Output>,
}

/// What JIT mode records for a program, besides the output.
#[derive(Debug, Clone)]
pub struct JitRun {
    /// The emitter produced IR (otherwise no profile ran anything).
    pub has_ir: bool,
    /// Wall-clock time of the executor process: loading `LLVM-C.dll`, opening
    /// the session, generating the code and running the program.
    pub time: std::time::Duration,
    /// Only the program's run inside the executor (`execute_ns` of
    /// `--timings`), when the executor got to run it.
    pub run_time: Option<std::time::Duration>,
    /// With `--jit-aot`: the same IR text through the AOT driver.
    pub aot: Option<AotFromSameIr>,
}

/// The AOT executable linked from the same IR the JIT ran.
#[derive(Debug, Clone)]
pub struct AotFromSameIr {
    pub output: Output,
    /// Clang + linking (`driver::compile_and_link`), measured around the call.
    pub link_time: std::time::Duration,
    /// Running the executable.
    pub run_time: std::time::Duration,
    /// The object came from the object cache (then Clang did not run).
    pub object_from_cache: bool,
}

/// Where two outputs diverge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Divergence {
    /// Identical stdout, different exit code.
    ExitCode,
    /// First (1-based) stdout line that differs (or that exists on one side only).
    Line(usize),
}

/// Removes from the grouping key whatever changes from run to run.
///
/// Two reasons. The first is determinism: the report must be identical with 1,
/// 4 and 8 workers, and a process or thread id in the message makes the text
/// change on its own. The second is usefulness: a runtime panic carries
/// `thread '<unnamed>' (11220) panicked at ...`, and the number split ONE
/// defect into several groups of two programs, hiding its real size.
///
/// Only numbers in parentheses right after `thread` and paths of the runtime
/// cache (which have the source hash in the name) are normalized; the rest of
/// the line stays as it is, because it is what identifies the defect.
pub fn failure_key(s: &Output) -> String {
    let mut lines = s
        .stderr
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty());
    let Some(first) = lines.next() else {
        return "(empty stderr)".to_string();
    };
    // A Rust panic has the useful message on the SECOND line; the first is
    // `thread '<unnamed>' (11220) panicked at <path>:346:14:`, which only
    // names the runtime cache file. Grouping by it puts 89 programs in a
    // single group and hides which defect it is.
    if first.starts_with("thread '")
        && first.contains("panicked at")
        && let Some(msg) = lines.next()
    {
        return format!("runtime panic: {}", stabilize_key(msg));
    }
    stabilize_key(first)
}

pub fn stabilize_key(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while !rest.is_empty() {
        // `runtime_cc150463840c488f.rs` -> `runtime_<hash>.rs`
        if let Some(tail) = rest.strip_prefix("runtime_") {
            let hex: usize = tail.chars().take_while(|c| c.is_ascii_hexdigit()).count();
            if hex > 0 {
                out.push_str("runtime_<hash>");
                rest = &tail[hex..];
                continue;
            }
        }
        // `thread '<unnamed>' (11220) panicked` -> `thread '<unnamed>' (N) panicked`
        if let Some(tail) = rest.strip_prefix('(') {
            let dig: usize = tail.chars().take_while(|c| c.is_ascii_digit()).count();
            if dig > 0 && tail[dig..].starts_with(')') {
                out.push_str("(N)");
                rest = &tail[dig + 1..];
                continue;
            }
        }
        let c = rest.chars().next().unwrap();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// `None` when stdout and exit code are identical.
pub fn compare(expected: &Output, actual: &Output) -> Option<Divergence> {
    if expected.stdout != actual.stdout {
        return Some(Divergence::Line(first_differing_line(
            &expected.stdout,
            &actual.stdout,
        )));
    }
    if expected.code != actual.code {
        return Some(Divergence::ExitCode);
    }
    None
}

/// `--wasm`: DartForge printed what the VM prints up to the point where the
/// program needs what the web platform lacks, and failed there as dart2wasm
/// does (an uncaught error with the same message). dart2wasm itself may differ
/// from the VM before that point in implementation details.
fn fails_like(vm: &Output, dart2wasm: &Output, forge: &Output) -> bool {
    let message = |o: &Output| o.stderr.lines().nth(1).map(str::to_owned);
    forge.code == 255
        && dart2wasm.code == 255
        && forge.stderr.starts_with("Unhandled exception:")
        && message(forge).is_some()
        && message(forge) == message(dart2wasm)
        && vm.stdout.starts_with(&forge.stdout)
}

/// dart2wasm's output under the reference policy (docs/PLANO-WASM-MVP.md):
/// where dart2wasm departs from the VM in an implementation detail, DartForge
/// follows the VM — the cast message (`type 'X' is not a subtype of type 'Y'`,
/// with dart2wasm's capital `Type`) and the class of a string that came from
/// JavaScript (`JSStringImpl`, a VM `String`). What a program that only
/// dart2wasm runs (`dart:js_interop`) is compared with.
fn dart2wasm_by_policy(o: &Output) -> Output {
    let text = |t: &str| {
        t.replace("Type '", "type '")
            .replace("JSStringImpl", "String")
    };
    Output {
        stdout: text(&o.stdout),
        stderr: text(&o.stderr),
        code: o.code,
    }
}

fn first_differing_line(a: &str, b: &str) -> usize {
    let mut la = a.split_inclusive('\n');
    let mut lb = b.split_inclusive('\n');
    let mut n = 1;
    loop {
        match (la.next(), lb.next()) {
            (Some(x), Some(y)) if x == y => n += 1,
            _ => return n,
        }
    }
}

impl ProgramResult {
    /// DartForge's reference output (the VM, or DDC if the header declares a
    /// divergence, or, in every mode, the versioned expected output of a
    /// `// vm-wrong:` or `// sdk-wrong:` program: the VM, or every official
    /// tool, is the one that violates the language).
    pub fn reference(&self) -> Cow<'_, Output> {
        if let Some(expected) = self.expected() {
            expected
        } else if !self.native && self.program.reference_is_ddc() {
            Cow::Borrowed(&self.ddc)
        } else {
            Cow::Borrowed(&self.dart)
        }
    }

    /// The versioned expected output of a `// vm-wrong:` or `// sdk-wrong:`
    /// program, with the line ending of the main executor: the native VM on
    /// Windows writes `print` with `\r\n`, and so does the native back end;
    /// the file has `\n`. A VM that refuses the program writes no line, and
    /// then the line ending is that of the native back end.
    pub fn expected(&self) -> Option<Cow<'_, Output>> {
        let expected = self.program.expected.as_ref()?;
        let writes = match &self.forge {
            Some(forge) if !self.dart.stdout.contains('\n') => forge,
            _ => &self.dart,
        };
        Some(if self.native && writes.stdout.contains("\r\n") {
            Cow::Owned(Output {
                stdout: expected.stdout.replace('\n', "\r\n"),
                ..expected.clone()
            })
        } else {
            Cow::Borrowed(expected)
        })
    }

    /// DDC × VM divergence (only relevant when the header does not declare it).
    pub fn ddc_vs_dart(&self) -> Option<Divergence> {
        compare(&self.dart, &self.ddc)
    }

    /// DartForge × reference divergence; also `None` when DartForge was not run.
    pub fn forge_vs_reference(&self) -> Option<Divergence> {
        let forge = self.forge.as_ref()?;
        let divergence = compare(&self.reference(), forge)?;
        // Every official tool is wrong, dart2wasm included.
        if self.program.sdk_wrong.is_some() {
            return Some(divergence);
        }
        match &self.alternative {
            Some(other) if compare(other, forge).is_none() => None,
            Some(other) if fails_like(&self.reference(), other, forge) => None,
            Some(other) if compare(&dart2wasm_by_policy(other), forge).is_none() => None,
            _ => Some(divergence),
        }
    }

    /// `--wasm`: the program matches dart2wasm and not the VM.
    pub fn matches_only_dart2wasm(&self) -> bool {
        match (&self.forge, &self.alternative) {
            (Some(forge), Some(other)) => {
                compare(&self.reference(), forge).is_some()
                    && (compare(other, forge).is_none()
                        || compare(&dart2wasm_by_policy(other), forge).is_none())
            }
            _ => false,
        }
    }

    /// The production profile's reference: the reference with the one
    /// difference the profile declares, the names of `late` variables left
    /// out of the `LateInitializationError` messages, as `dart2js -O2`
    /// (`omitLateNames`; `docs/JS-PRODUCAO-TAMANHO.md` §13.5). Off when the
    /// compiler keeps them (`DARTFORGE_JSPROD_LATE_NAMES=0`). The report names
    /// every program where it applied. The lines of `// prod-list-class:` have
    /// the class of the list.
    pub fn production_reference(&self) -> Cow<'_, Output> {
        let r = self
            .program
            .expected
            .as_ref()
            .or(self.production_oracle.as_ref())
            .or(self.program.prod_follows_vm.as_ref().map(|_| &self.dart))
            .map_or_else(|| self.reference(), Cow::Borrowed);
        let r = if self.program.prod_list_class.is_empty() {
            r
        } else {
            Cow::Owned(Output {
                stdout: with_list_class(&r.stdout, &self.program.prod_list_class),
                stderr: r.stderr.clone(),
                code: r.code,
            })
        };
        // `-O1` keeps the names, as `dart2js -O1`.
        if std::env::var("DARTFORGE_JSPROD_LATE_NAMES").is_ok_and(|v| v == "0")
            || crate::levels::level() < 2
        {
            return r;
        }
        match omit_late_names(&r.stdout) {
            Some(stdout) => Cow::Owned(Output {
                stdout,
                stderr: r.stderr.clone(),
                code: r.code,
            }),
            None => r,
        }
    }

    /// Production × reference divergence.
    pub fn production_vs_reference(&self) -> Option<Divergence> {
        self.production
            .as_ref()
            .and_then(|f| compare(&self.production_reference(), f))
    }

    /// Production × development divergence. This is the one the production
    /// profile cares about most: if it shows up, it was pruning (or the
    /// assembly of the single file) that changed the behavior, not emission.
    pub fn production_vs_forge(&self) -> Option<Divergence> {
        match (&self.forge, &self.production) {
            (Some(d), Some(p)) => compare(d, p),
            _ => None,
        }
    }

    /// `true` when DartForge reproduces the reference — in both profiles that
    /// were run.
    pub fn ok(&self) -> bool {
        self.forge.is_some()
            && self.marker_failure().is_none()
            && self.forge_vs_reference().is_none()
            && self.production.as_ref().is_none_or(|_| {
                self.production_vs_reference().is_none()
                    || crate::levels::excluded(&self.program.name).is_some()
            })
    }
}

/// `text` with `JSArray<` in place of the first `List<` of each of `lines`.
fn with_list_class(text: &str, lines: &[usize]) -> String {
    text.split_inclusive('\n')
        .enumerate()
        .map(|(i, line)| {
            if lines.contains(&(i + 1)) {
                line.replacen("List<", "JSArray<", 1)
            } else {
                line.to_string()
            }
        })
        .collect()
}

/// The column of the expected output, with the marker that declares it.
fn expected_title(program: &crate::Program) -> &'static str {
    if program.sdk_wrong.is_some() {
        "expected (sdk-wrong)"
    } else {
        "expected (vm-wrong)"
    }
}

/// `LateInitializationError: Field 'x' has …` → `Field '' has …` (and
/// `Local`), the messages of `dart2js -O2` without the `late` names. `None`
/// when the text has no such message.
pub fn omit_late_names(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;
    while let Some(i) = rest.find("LateInitializationError: ") {
        let after = &rest[i + "LateInitializationError: ".len()..];
        let Some(kind) = ["Field '", "Local '"]
            .into_iter()
            .find(|k| after.starts_with(k))
        else {
            out.push_str(&rest[..i + 1]);
            rest = &rest[i + 1..];
            continue;
        };
        let name_start = i + "LateInitializationError: ".len() + kind.len();
        let line_end = rest[name_start..]
            .find('\n')
            .map_or(rest.len(), |e| name_start + e);
        match rest[name_start..line_end].find("' has ") {
            Some(q) => {
                out.push_str(&rest[..name_start]);
                changed |= q > 0;
                rest = &rest[name_start + q..];
            }
            None => {
                out.push_str(&rest[..name_start]);
                rest = &rest[name_start..];
            }
        }
    }
    out.push_str(rest);
    changed.then_some(out)
}

const COLUMN_WIDTH: usize = 38;
const LINES_BEFORE: usize = 2;
const LINES_AFTER: usize = 6;
const WHOLE_LINES: usize = 8;
const WHOLE_WIDTH: usize = 600;

fn truncate(s: &str, n: usize) -> String {
    let mut t: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        t.pop();
        t.push('…');
    }
    t
}

/// Three stdouts side by side, a window around line `focus` (1-based).
pub fn side_by_side(columns: &[(&str, &str)], focus: usize) -> String {
    let lines: Vec<Vec<&str>> = columns.iter().map(|(_, s)| s.lines().collect()).collect();
    let max = lines.iter().map(Vec::len).max().unwrap_or(0);
    let start = focus.saturating_sub(1).saturating_sub(LINES_BEFORE);
    let end = (focus + LINES_AFTER).min(max);
    let mut out = String::new();
    let head: Vec<String> = columns
        .iter()
        .map(|(n, _)| format!("{:<w$}", truncate(n, COLUMN_WIDTH), w = COLUMN_WIDTH))
        .collect();
    let _ = writeln!(out, "         {}", head.join(" | "));
    for i in start..end {
        let mark = if i + 1 == focus { ">" } else { " " };
        let cells: Vec<String> = lines
            .iter()
            .map(|l| {
                format!(
                    "{:<w$}",
                    truncate(l.get(i).copied().unwrap_or("∅"), COLUMN_WIDTH),
                    w = COLUMN_WIDTH
                )
            })
            .collect();
        let _ = writeln!(out, "  {mark}{:>4}  {}", i + 1, cells.join(" | "));
    }
    if end < max {
        let _ = writeln!(out, "         … ({} lines in total)", max);
    }
    // The columns cut long lines, and a later difference may be outside the window: the
    // first different lines come whole too, so that a proof in the cloud says the cause.
    let cell = |l: &[&'_ str], i: usize| l.get(i).copied().unwrap_or("∅").to_string();
    let different: Vec<usize> = (0..max)
        .filter(|&i| lines.iter().any(|l| cell(l, i) != cell(&lines[0], i)))
        .collect();
    for &i in different.iter().take(WHOLE_LINES) {
        for ((name, _), l) in columns.iter().zip(&lines) {
            let text = truncate(&cell(l, i), WHOLE_WIDTH);
            let _ = writeln!(out, "       {:>4} {name}: {text}", i + 1);
        }
    }
    if different.len() > WHOLE_LINES {
        let _ = writeln!(out, "         … ({} different lines)", different.len());
    }
    out
}

/// The report: one line per program, details on failures, summary and grouping.
pub fn format_report(results: &[ProgramResult]) -> String {
    let mut out = String::new();
    let with_forge = results.iter().any(|r| r.forge.is_some());
    let native = results.first().is_some_and(|r| r.native);
    let mut ok = 0usize;
    let mut ddc_warnings = 0usize;
    let mut ok_prod = 0usize;
    let mut excluded_prod: Vec<String> = Vec::new();
    let mut excluded_passing: Vec<String> = Vec::new();
    let with_production = results.iter().any(|r| r.production.is_some());
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut prod_groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut pending_failing = 0usize;
    let mut pending_passed: Vec<String> = Vec::new();
    // Native: the unsupported constructs of each program that did not
    // compile, all the diagnostics (the failure key only shows the first).
    let mut constructs: Vec<(&str, Vec<String>)> = Vec::new();
    for r in results {
        let name = &r.program.name;
        if r.forge.is_none()
            && let Some(failure) = r.oracle_failure()
        {
            let _ = writeln!(out, "ORACLE! {name} ({failure})");
        }
        if let Some(failure) = r.marker_failure() {
            let tag = if r.program.sdk_wrong.is_some() {
                "SDKWRONG!"
            } else {
                "VMWRONG!"
            };
            let _ = writeln!(out, "{tag} {name} ({failure})");
        }
        if r.dart.code != 0 {
            let _ = writeln!(
                out,
                "DART!  {name}  (dart run exited with {}: {})",
                r.dart.code,
                truncate(r.dart.first_stderr_line(), 90)
            );
        }
        if !native && r.program.sdk_wrong.is_none() {
            match (r.ddc_vs_dart(), r.program.expects_ddc_difference()) {
                (Some(d), false) => {
                    ddc_warnings += 1;
                    let _ = writeln!(out, "DDC≠VM {name}  ({})", describe(d));
                    let _ = write!(
                        out,
                        "{}",
                        side_by_side(
                            &[("dart run", &r.dart.stdout), ("ddc+node", &r.ddc.stdout)],
                            focus(d)
                        )
                    );
                    let _ = writeln!(
                        out,
                        "       exit codes: dart={} ddc={}  ddc stderr: {}",
                        r.dart.code,
                        r.ddc.code,
                        truncate(r.ddc.first_stderr_line(), 80)
                    );
                }
                (None, true) => {
                    let reason = r
                        .program
                        .diverge_ddc
                        .as_deref()
                        .or(r.program.ddc_wrong.as_deref())
                        .unwrap_or_default();
                    let _ = writeln!(
                        out,
                        "WARN   {name}  header declares a DDC divergence but the outputs match: {reason}"
                    );
                }
                _ => {}
            }
        }
        let Some(forge) = &r.forge else { continue };
        // A `// vm-wrong:` or `// sdk-wrong:` marker that does not hold (the
        // `VMWRONG!` or `SDKWRONG!` line above says why) fails the program in both profiles, whatever the
        // outputs, pending or excluded: no comparison against an expected
        // output that is not the reference, and no place in the scoreboards.
        if r.marker_failure().is_some() {
            let marker = r.program.expected_marker().unwrap_or("vm-wrong");
            let _ = writeln!(out, "FAIL   {name}  ({marker} marker)");
            groups
                .entry(format!("{marker} marker"))
                .or_default()
                .push(name.clone());
            continue;
        }
        if r.program.pending {
            // A feature not implemented yet (`PENDENTES`): failing is
            // expected and does not enter the groups; passing fails the run,
            // so that the list gets updated.
            if r.ok() {
                ok += 1;
                pending_passed.push(name.clone());
                let _ = writeln!(
                    out,
                    "PASSED {name}  (listed in PENDENTES: remove it from the list)"
                );
            } else {
                pending_failing += 1;
                let _ = writeln!(out, "PEND   {name}");
            }
            continue;
        }
        match r.forge_vs_reference() {
            None => {
                ok += 1;
                if r.production.is_none() {
                    let _ = writeln!(out, "ok     {name}");
                }
            }
            Some(d) => {
                // What is missing may only be late.
                let late = if forge.code == TIMEOUT_CODE {
                    ", timed out"
                } else {
                    ""
                };
                let _ = writeln!(out, "FAIL   {name}  ({}{late})", describe(d));
                let mut columns: Vec<(&str, &str)> = if native {
                    vec![
                        ("dart run", &r.dart.stdout),
                        ("dartforge native", &forge.stdout),
                    ]
                } else {
                    vec![
                        ("dart run", &r.dart.stdout),
                        ("ddc+node", &r.ddc.stdout),
                        ("dartforge", &forge.stdout),
                    ]
                };
                if let Some(expected) = &r.program.expected {
                    columns.insert(0, (expected_title(&r.program), &expected.stdout));
                }
                let _ = write!(out, "{}", side_by_side(&columns, focus(d)));
                let codes = if native {
                    format!("exit codes: dart={} forge={}", r.dart.code, forge.code)
                } else {
                    format!(
                        "exit codes: dart={} ddc={} forge={}",
                        r.dart.code, r.ddc.code, forge.code
                    )
                };
                let _ = writeln!(out, "       {codes}");
                let key = truncate(&failure_key(forge), 120);
                let _ = writeln!(out, "       stderr: {key}");
                groups.entry(key).or_default().push(name.clone());
                if native {
                    let cs = dartforge_emit_native::error_constructs(&forge.stderr);
                    if !cs.is_empty() {
                        let _ = writeln!(out, "       constructs: {}", describe_constructs(&cs));
                        constructs.push((name.as_str(), cs));
                    }
                }
            }
        }
        let Some(prod) = &r.production else { continue };
        let exclusion = crate::levels::excluded(name);
        match (r.production_vs_reference(), exclusion) {
            (Some(d), Some(e)) => {
                excluded_prod.push(name.clone());
                let _ = writeln!(
                    out,
                    "EXCL   {name}  (-O{} drops the {}: {}; {})",
                    e.level,
                    e.check,
                    e.reason,
                    describe(d)
                );
            }
            (None, Some(e)) => {
                ok_prod += 1;
                excluded_passing.push(name.clone());
                let _ = writeln!(
                    out,
                    "ok     {name}  (excluded from -O{} for the {}, but it matches: review production_levels.tsv)",
                    e.level, e.check
                );
            }
            (None, None) => {
                ok_prod += 1;
                if matches!(r.production_reference(), std::borrow::Cow::Owned(_)) {
                    let _ = writeln!(
                        out,
                        "ok     {name}  (late names omitted in production, as dart2js -O2)"
                    );
                } else {
                    let _ = writeln!(out, "ok     {name}");
                }
            }
            (Some(d), None) => {
                // Tells apart the defect that matters: production differing
                // from the other executor is a **pruning** defect; production
                // differing only from the VM, with the other one equal, is
                // too — but grouping is done by the failure key.
                let blame = if r.production_vs_forge().is_some() {
                    "production≠executor"
                } else if r.program.expected.is_some() {
                    "production≠expected"
                } else {
                    "production≠VM"
                };
                let _ = writeln!(out, "PROD!  {name}  ({}, {blame})", describe(d));
                let label = if native {
                    "dartforge native"
                } else {
                    "dartforge dev"
                };
                let mut columns: Vec<(&str, &str)> = vec![
                    ("dart run", &r.dart.stdout),
                    (label, &forge.stdout),
                    ("dartforge prod", &prod.stdout),
                ];
                if let Some(expected) = &r.program.expected {
                    columns.insert(0, (expected_title(&r.program), &expected.stdout));
                }
                let _ = write!(out, "{}", side_by_side(&columns, focus(d)));
                let _ = writeln!(
                    out,
                    "       exit codes: dart={} other={} prod={}",
                    r.dart.code, forge.code, prod.code
                );
                // The same key as the main executor, and for the same reason:
                // a `dartforge-jsprod` that panics carries the thread id on
                // the first line, which would split one defect into several
                // groups and make the report change from run to run.
                let key = truncate(&failure_key(prod), 120);
                let _ = writeln!(out, "       stderr: {key}");
                prod_groups.entry(key).or_default().push(name.clone());
            }
        }
    }
    let total = results.len();
    let _ = writeln!(out);
    // The scoreboard lines below are parsed by CI (see the module docs).
    if with_forge {
        let jit = results.iter().any(|r| r.jit.is_some());
        let label = if jit {
            "DartForge JIT:             "
        } else if native {
            "DartForge native:          "
        } else {
            "DartForge development:     "
        };
        let _ = writeln!(out, "{label}{ok}/{total} ok");
        // `--wasm`: where the program follows dart2wasm instead of the VM.
        let only_dart2wasm: Vec<&str> = results
            .iter()
            .filter(|r| r.matches_only_dart2wasm())
            .map(|r| r.program.name.as_str())
            .collect();
        if !only_dart2wasm.is_empty() {
            let _ = writeln!(
                out,
                "  as dart2wasm, not the VM: {} — {}",
                only_dart2wasm.len(),
                only_dart2wasm.join(", ")
            );
        }
    }
    if with_production {
        let level = crate::levels::level();
        if excluded_prod.is_empty() && level == 2 {
            let _ = writeln!(out, "DartForge production:      {ok_prod}/{total} ok");
        } else {
            let _ = writeln!(
                out,
                "DartForge production:      {ok_prod}/{} ok at -O{level} ({} excluded: {})",
                total - excluded_prod.len(),
                excluded_prod.len(),
                excluded_prod.join(", ")
            );
        }
        if !excluded_passing.is_empty() {
            let _ = writeln!(
                out,
                "  excluded but matching at -O{level}: {}",
                excluded_passing.join(", ")
            );
        }
    }
    if pending_failing + pending_passed.len() > 0 {
        let _ = writeln!(
            out,
            "Pending (PENDENTES): {} still fail, {} passed{}",
            pending_failing,
            pending_passed.len(),
            if pending_passed.is_empty() {
                String::new()
            } else {
                format!(" — remove from the list: {}", pending_passed.join(", "))
            }
        );
    }
    if !native {
        let not_compared =
            |r: &ProgramResult| r.program.expects_ddc_difference() || r.program.sdk_wrong.is_some();
        let _ = writeln!(
            out,
            "DDC×VM: {}/{total} match (not counting {} with a declared divergence or DDC defect)",
            total - ddc_warnings - results.iter().filter(|r| not_compared(r)).count(),
            results.iter().filter(|r| not_compared(r)).count()
        );
    }
    // Two groupings, because the causes differ: a failure of the main
    // executor is a construct missing in the emitter; a production failure is
    // pruning or the assembly of the single file.
    let forge_title = if results.iter().any(|r| r.jit.is_some()) {
        "of DartForge JIT"
    } else if native {
        "of DartForge native"
    } else {
        "of DartForge"
    };
    for (title, groups) in [
        (forge_title, groups),
        ("of the production profile", prod_groups),
    ] {
        if groups.is_empty() {
            continue;
        }
        let mut list: Vec<(String, Vec<String>)> = groups.into_iter().collect();
        list.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
        let _ = writeln!(
            out,
            "
Failures by first stderr line {title} (priority = group size):"
        );
        for (key, names) in list {
            let _ = writeln!(out, "  {:>4}  {key}", names.len());
            let _ = writeln!(out, "        {}", names.join(", "));
        }
    }
    out.push_str(&constructs_section(&constructs));
    out.push_str(&jit_aot_section(results));
    out
}

/// A program's distinct constructs, in order of first occurrence, with the
/// count when they repeat: ``closure ×3, chamada `sort` ``.
fn describe_constructs(cs: &[String]) -> String {
    let mut distinct: Vec<(&str, usize)> = Vec::new();
    for c in cs {
        match distinct.iter_mut().find(|(d, _)| *d == c) {
            Some((_, n)) => *n += 1,
            None => distinct.push((c, 1)),
        }
    }
    let parts: Vec<String> = distinct
        .iter()
        .map(|(c, n)| {
            if *n > 1 {
                format!("{c} ×{n}")
            } else {
                (*c).to_string()
            }
        })
        .collect();
    parts.join(", ")
}

/// The "constructs (all diagnostics)" section: the exact matrix of what is missing.
///
/// The failure key groups by the first line, which is the program's **first**
/// unsupported construct; it hides the others. This section has every
/// diagnostic of each program: per construct, how many programs use it and
/// how many occurrences they add up to, and — the number that orders the
/// work — the programs blocked **only** by it (the ones that would start
/// compiling if it alone were added). Order: programs, then occurrences, then
/// the text. Empty when no program has a construct diagnostic.
pub fn constructs_section(programs: &[(&str, Vec<String>)]) -> String {
    let mut by: BTreeMap<&str, (Vec<&str>, usize)> = BTreeMap::new();
    let mut only: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, cs) in programs {
        let mut distinct: Vec<&str> = cs.iter().map(String::as_str).collect();
        distinct.sort_unstable();
        distinct.dedup();
        for c in cs {
            by.entry(c.as_str()).or_default().1 += 1;
        }
        for c in &distinct {
            by.entry(*c).or_default().0.push(name);
        }
        if let [single] = distinct[..] {
            only.entry(single).or_default().push(name);
        }
    }
    if by.is_empty() {
        return String::new();
    }
    let mut list: Vec<(&str, Vec<&str>, usize)> =
        by.into_iter().map(|(c, (p, n))| (c, p, n)).collect();
    list.sort_by(|a, b| {
        b.1.len()
            .cmp(&a.1.len())
            .then(b.2.cmp(&a.2))
            .then(a.0.cmp(b.0))
    });
    let mut out = String::new();
    let _ = writeln!(
        out,
        "\nConstructs (all diagnostics): {} programs with diagnostics, {} distinct constructs, {} blocked by a single construct",
        programs.len(),
        list.len(),
        only.values().map(Vec::len).sum::<usize>()
    );
    let _ = writeln!(out, "   programs  occurrences  only it  construct");
    for (c, progs, n) in &list {
        let only_it = only.get(c).map_or(&[][..], Vec::as_slice);
        let _ = writeln!(
            out,
            "  {:>9}  {:>11}  {:>7}  {c}",
            progs.len(),
            n,
            only_it.len()
        );
        if !only_it.is_empty() {
            let _ = writeln!(out, "             only it: {}", only_it.join(", "));
        }
    }
    out
}

/// The `--jit-aot` section: JIT × AOT agreement program by program, and the times.
///
/// The contract of `crates/jit` is that the same IR gives the same stdout and
/// the same exit code in both profiles, **including when both fail**. That is
/// why the comparison is between the two, and not of each one with the VM
/// (that is the scoreboard). The line `JIT × AOT: … N divergentes` is what CI
/// requires to be zero.
///
/// A program that times out **in both** does not count as a divergence: the
/// partial stdout of an endless loop depends on how long each one ran (and the
/// JIT has the code generation slack). It is listed separately.
///
/// The times are wall-clock, only of programs that finished in both
/// profiles. «JIT until run» is the executor process minus the program's run
/// (`execute_ns`): DLL loading, session, IR parsing and code generation —
/// what corresponds to AOT's Clang + linking.
fn jit_aot_section(results: &[ProgramResult]) -> String {
    let pairs: Vec<(&ProgramResult, &Output, &JitRun, &AotFromSameIr)> = results
        .iter()
        .filter_map(|r| {
            let jit = r.jit.as_ref()?;
            Some((r, r.forge.as_ref()?, jit, jit.aot.as_ref()?))
        })
        .collect();
    if pairs.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut divergent = Vec::new();
    let mut both_timed_out = Vec::new();
    for (r, jit, _, aot) in &pairs {
        if jit.code == TIMEOUT_CODE && aot.output.code == TIMEOUT_CODE {
            both_timed_out.push(r.program.name.as_str());
        } else if jit.stdout != aot.output.stdout || jit.code != aot.output.code {
            divergent.push((*r, *jit, &aot.output));
        }
    }
    let without_ir = pairs.iter().filter(|(_, _, j, _)| !j.has_ir).count();
    // Parsed by CI (see the module docs).
    let _ = writeln!(
        out,
        "
JIT × AOT: {}/{} identical, {} divergent ({} without IR, equal by construction; {} timed out in both)",
        pairs.len() - divergent.len(),
        pairs.len(),
        divergent.len(),
        without_ir,
        both_timed_out.len()
    );
    if !both_timed_out.is_empty() {
        let _ = writeln!(out, "  timed out in both: {}", both_timed_out.join(", "));
    }
    for (r, jit, aot) in &divergent {
        let _ = writeln!(
            out,
            "JIT≠AOT {}  (exit codes: jit={} aot={})",
            r.program.name, jit.code, aot.code
        );
        let first = first_differing_line(&jit.stdout, &aot.stdout);
        let _ = write!(
            out,
            "{}",
            side_by_side(&[("jit", &jit.stdout), ("aot", &aot.stdout)], first)
        );
        let _ = writeln!(
            out,
            "       jit stderr: {}",
            truncate(&failure_key(jit), 110)
        );
        let _ = writeln!(
            out,
            "       aot stderr: {}",
            truncate(&failure_key(aot), 110)
        );
    }

    // Only the ones that finished in both and have the run measured in the executor.
    let measured: Vec<_> = pairs
        .iter()
        .filter(|(_, jit, j, a)| {
            j.has_ir
                && j.run_time.is_some()
                && jit.code != TIMEOUT_CODE
                && a.output.code != TIMEOUT_CODE
        })
        .collect();
    if measured.is_empty() {
        return out;
    }
    let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
    let summary = |mut v: Vec<f64>| -> String {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sum: f64 = v.iter().sum();
        let p = |q: f64| v[((v.len() as f64 - 1.0) * q).round() as usize];
        format!(
            "median {:>8.1} ms  p95 {:>8.1} ms  sum {:>8.1} s",
            p(0.5),
            p(0.95),
            sum / 1000.0
        )
    };
    let run_time = |j: &JitRun| j.run_time.unwrap_or_default();
    let until_run: Vec<f64> = measured
        .iter()
        .map(|(_, _, j, _)| ms(j.time.saturating_sub(run_time(j))))
        .collect();
    let jit_run: Vec<f64> = measured
        .iter()
        .map(|(_, _, j, _)| ms(run_time(j)))
        .collect();
    let jit_total: Vec<f64> = measured.iter().map(|(_, _, j, _)| ms(j.time)).collect();
    let link: Vec<f64> = measured
        .iter()
        .map(|(_, _, _, a)| ms(a.link_time))
        .collect();
    let aot_run: Vec<f64> = measured.iter().map(|(_, _, _, a)| ms(a.run_time)).collect();
    let aot_total: Vec<f64> = measured
        .iter()
        .map(|(_, _, _, a)| ms(a.link_time + a.run_time))
        .collect();
    let from_cache = measured
        .iter()
        .filter(|(_, _, _, a)| a.object_from_cache)
        .count();
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    // The heading, the `  JIT `/`  AOT ` prefixes and the `  ratio ` line are
    // matched by CI (see the module docs).
    let _ = writeln!(
        out,
        "
Post-IR times, {} programs that finished in both profiles ({} with an object from the object cache):",
        measured.len(),
        from_cache
    );
    let _ = writeln!(
        out,
        "  {:<51}{}",
        "JIT until run (DLL + session + IR + codegen)",
        summary(until_run.clone())
    );
    let _ = writeln!(
        out,
        "  {:<51}{}",
        "AOT Clang + linking",
        summary(link.clone())
    );
    let _ = writeln!(
        out,
        "  {:<51}{}",
        "JIT program run (inside the process)",
        summary(jit_run)
    );
    let _ = writeln!(
        out,
        "  {:<51}{}",
        "AOT .exe run (whole process)",
        summary(aot_run)
    );
    let _ = writeln!(
        out,
        "  {:<51}{}",
        "JIT total (executor process)",
        summary(jit_total.clone())
    );
    let _ = writeln!(
        out,
        "  {:<51}{}",
        "AOT total (Clang + linking + run)",
        summary(aot_total.clone())
    );
    let _ = writeln!(
        out,
        "  ratio (sums): Clang+linking / JIT until run = {:.1}x; AOT total / JIT total = {:.1}x",
        sum(&link) / sum(&until_run).max(f64::EPSILON),
        sum(&aot_total) / sum(&jit_total).max(f64::EPSILON)
    );
    let _ = writeln!(
        out,
        "\nPer-program times (ms): jit-until-run  jit-run  aot-link  aot-run  name"
    );
    for (r, _, j, a) in &measured {
        let cache = if a.object_from_cache {
            "  (object from cache)"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "  {:>10.1} {:>13.1} {:>12.1} {:>13.1}  {}{cache}",
            ms(j.time.saturating_sub(run_time(j))),
            ms(run_time(j)),
            ms(a.link_time),
            ms(a.run_time),
            r.program.name
        );
    }
    out
}

/// The LLVM IR emitted for a program, summarized (determinism mode without running).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramIr {
    pub name: String,
    /// The IR summary, or the whole emission error message — an error is a
    /// result too, and it too must be the same with any number of workers.
    pub result: Result<IrSummary, String>,
}

/// One line per program, in corpus order: `<hash> <bytes> <name>` or
/// `ERROR <name>: <failure key>`, and the footer with the count. It has no
/// times or paths, so it can be compared between runs and between emitter
/// versions (a `diff` of two reports says which programs changed IR).
pub fn format_ir_report(programs: &[ProgramIr]) -> String {
    let mut out = String::new();
    let mut with_ir = 0usize;
    let mut constructs: Vec<(&str, Vec<String>)> = Vec::new();
    for p in programs {
        match &p.result {
            Ok(r) => {
                with_ir += 1;
                let _ = writeln!(out, "{} {:>9} {}", r.hex(), r.bytes, p.name);
            }
            Err(e) => {
                let key = truncate(
                    &failure_key(&Output {
                        stdout: String::new(),
                        stderr: e.clone(),
                        code: 1,
                    }),
                    120,
                );
                let _ = writeln!(out, "ERROR {}: {key}", p.name);
                let cs = dartforge_emit_native::error_constructs(e);
                if !cs.is_empty() {
                    constructs.push((p.name.as_str(), cs));
                }
            }
        }
    }
    // Parsed by CI (see the module docs).
    let _ = writeln!(
        out,
        "
{} programs: {with_ir} with IR, {} with an emission error",
        programs.len(),
        programs.len() - with_ir
    );
    out.push_str(&constructs_section(&constructs));
    out
}

/// Every program whose result differs between two runs (empty = identical).
/// Compares the whole result, including the full error message, and not just
/// the line the report shows.
pub fn ir_differences(a: &[ProgramIr], b: &[ProgramIr]) -> Vec<String> {
    let mut out = Vec::new();
    if a.len() != b.len() {
        out.push(format!("number of programs: {} × {}", a.len(), b.len()));
    }
    for (x, y) in a.iter().zip(b) {
        if x.name != y.name {
            out.push(format!("corpus order: {} × {}", x.name, y.name));
        } else if x.result != y.result {
            out.push(format!(
                "{}: {} × {}",
                x.name,
                describe_ir(&x.result),
                describe_ir(&y.result)
            ));
        }
    }
    out
}

fn describe_ir(r: &Result<IrSummary, String>) -> String {
    match r {
        Ok(r) => format!("{} ({} bytes)", r.hex(), r.bytes),
        Err(e) => format!("error «{}»", truncate(e.lines().next().unwrap_or(""), 80)),
    }
}

fn describe(d: Divergence) -> String {
    match d {
        Divergence::ExitCode => "exit code".into(),
        Divergence::Line(n) => format!("stdout line {n}"),
    }
}

fn focus(d: Divergence) -> usize {
    match d {
        Divergence::ExitCode => 1,
        Divergence::Line(n) => n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_names_are_omitted_only_in_late_messages() {
        let vm = "a\nLateInitializationError: Field 'x' has not been initialized.\nLateInitializationError: Local 'it's' has already been initialized.\nField 'y' has\n";
        assert_eq!(
            omit_late_names(vm).as_deref(),
            Some(
                "a\nLateInitializationError: Field '' has not been initialized.\nLateInitializationError: Local '' has already been initialized.\nField 'y' has\n"
            )
        );
        assert_eq!(
            omit_late_names("LateInitializationError: Field '' has not been initialized.\n"),
            None
        );
        assert_eq!(omit_late_names("nothing\n"), None);
    }

    #[test]
    fn the_lines_that_differ_come_whole() {
        let long = "x".repeat(60);
        let vm = format!("same\n{long} true\n{}last\n", "same\n".repeat(20));
        let ours = format!("same\n{long} false\n{}", "same\n".repeat(20));
        let text = side_by_side(&[("vm", &vm), ("native", &ours)], 2);
        for line in [
            format!("          2 vm: {long} true\n"),
            format!("          2 native: {long} false\n"),
            "         23 vm: last\n".to_string(),
            "         23 native: ∅\n".to_string(),
        ] {
            assert!(text.contains(&line), "{line}{text}");
        }
        assert!(!text.contains(" 3 vm"), "{text}");
    }

    fn s(stdout: &str, code: i32) -> Output {
        Output {
            stdout: stdout.into(),
            stderr: String::new(),
            code,
        }
    }

    /// A program only dart2wasm runs (`dart:js_interop`) passes with dart2wasm's
    /// output under the reference policy: the VM's cast text and `String` for a
    /// string that came from JavaScript; any other difference is a divergence.
    #[test]
    fn dart2wasm_output_follows_the_reference_policy() {
        let dart2wasm = s(
            "s: str JSStringImpl\nyi: threw _TypeError: Type 'Null' is not a subtype of type 'int' in type cast\n",
            0,
        );
        let forge = s(
            "s: str String\nyi: threw _TypeError: type 'Null' is not a subtype of type 'int' in type cast\n",
            0,
        );
        assert_eq!(compare(&dart2wasm_by_policy(&dart2wasm), &forge), None);
        assert!(compare(&dart2wasm, &forge).is_some());
        let other = s("s: str String\nyi: 3\n", 0);
        assert!(compare(&dart2wasm_by_policy(&dart2wasm), &other).is_some());
    }

    #[test]
    fn compares() {
        assert_eq!(compare(&s("a\nb\n", 0), &s("a\nb\n", 0)), None);
        assert_eq!(
            compare(&s("a\nb\n", 0), &s("a\nc\n", 0)),
            Some(Divergence::Line(2))
        );
        assert_eq!(
            compare(&s("a\nb\n", 0), &s("a\n", 0)),
            Some(Divergence::Line(2))
        );
        assert_eq!(
            compare(&s("a\n", 0), &s("a\n", 255)),
            Some(Divergence::ExitCode)
        );
        assert_eq!(
            compare(&s("a\nb", 0), &s("a\nb\n", 0)),
            Some(Divergence::Line(2))
        );
    }

    /// A `// vm-wrong:` program whose output matches but whose marker is
    /// obsolete fails in the body and in the scoreboard, in both profiles.
    #[test]
    fn a_broken_vm_wrong_marker_is_a_failure_in_the_report() {
        let mut program = Program::test("vmw");
        program.vm_wrong = Some("reason".into());
        program.expected = Some(s("TypeError\n", 0));
        let r = ProgramResult {
            program,
            dart: s("TypeError\n", 0),
            ddc: s("TypeError\n", 0),
            forge: Some(s("TypeError\n", 0)),
            native: false,
            production: Some(s("TypeError\n", 0)),
            production_oracle: None,
            jit: None,
            alternative: None,
        };
        let text = format_report(&[r]);
        assert!(
            text.contains("VMWRONG! vmw (declares vm-wrong but the VM prints"),
            "{text}"
        );
        assert!(text.contains("FAIL   vmw  (vm-wrong marker)"), "{text}");
        assert!(!text.contains("ok     vmw"), "{text}");
        assert!(text.contains("DartForge development:     0/1 ok"), "{text}");
    }

    /// A `// vm-wrong:` program in the native mode: the expected output is the
    /// reference, and the report shows it next to the VM's.
    #[test]
    fn a_native_vm_wrong_failure_shows_the_expected_output() {
        let mut program = Program::test("vmw");
        program.vm_wrong = Some("reason".into());
        program.expected = Some(s("TypeError\n", 0));
        let mut r = ProgramResult {
            program,
            dart: s("ok\n", 0),
            ddc: s("", 0),
            forge: Some(s("ok\n", 0)),
            native: true,
            production: None,
            production_oracle: None,
            jit: None,
            alternative: None,
        };
        let text = format_report(std::slice::from_ref(&r));
        assert!(text.contains("FAIL   vmw  (stdout line 1)"), "{text}");
        assert!(text.contains("expected (vm-wrong)"), "{text}");
        assert!(text.contains("dart run"), "{text}");
        r.forge = Some(s("TypeError\n", 0));
        let text = format_report(&[r]);
        assert!(text.contains("ok     vmw"), "{text}");
    }

    /// On Windows, of a program that the VM refuses: the line ending of the
    /// expected output is that of the native back end, and the text still counts.
    #[test]
    fn a_program_that_the_vm_refuses_on_windows() {
        let mut program = Program::test("sdkw");
        program.sdk_wrong = Some("UP30, language specification, \"Types\": reason".into());
        program.expected = Some(s("one\ntwo\n", 0));
        let mut r = ProgramResult {
            program,
            dart: s("", 254),
            ddc: s("", 0),
            forge: Some(s("one\r\ntwo\r\n", 0)),
            native: true,
            production: None,
            production_oracle: None,
            jit: None,
            alternative: None,
        };
        assert_eq!(r.forge_vs_reference(), None);
        r.forge = Some(s("one\r\nthree\r\n", 0));
        assert!(r.forge_vs_reference().is_some());
        r.forge = Some(s("one\ntwo\n", 0));
        assert_eq!(r.forge_vs_reference(), None);
    }

    /// A `// sdk-wrong:` program: the VM and DDC are not compared with each
    /// other, and a tool that prints the expected output fails the program.
    #[test]
    fn a_program_that_every_official_tool_gets_wrong() {
        let mut program = Program::test("sdkw");
        program.sdk_wrong = Some("UP30, language specification, \"Types\": reason".into());
        program.expected = Some(s("right\n", 0));
        let mut r = ProgramResult {
            program,
            dart: s("wrong\n", 0),
            ddc: s("other\n", 0),
            forge: Some(s("right\n", 0)),
            native: false,
            production: Some(s("wrong\n", 0)),
            production_oracle: None,
            jit: None,
            alternative: None,
        };
        let text = format_report(std::slice::from_ref(&r));
        assert!(!text.contains("DDC≠VM"), "{text}");
        assert!(text.contains("DDC×VM: 0/1 match (not counting 1"), "{text}");
        assert!(text.contains("PROD!  sdkw"), "{text}");
        assert!(text.contains("expected (sdk-wrong)"), "{text}");
        r.production = Some(s("right\n", 0));
        let text = format_report(std::slice::from_ref(&r));
        assert!(text.contains("ok     sdkw"), "{text}");
        r.ddc = s("right\n", 0);
        let text = format_report(&[r]);
        assert!(
            text.contains("SDKWRONG! sdkw (declares sdk-wrong but dartdevc prints"),
            "{text}"
        );
        assert!(text.contains("FAIL   sdkw  (sdk-wrong marker)"), "{text}");
    }

    #[test]
    fn report_groups() {
        let p = Program::test;
        let r = vec![
            ProgramResult {
                program: p("a"),
                dart: s("1\n", 0),
                ddc: s("1\n", 0),
                forge: Some(s("1\n", 0)),
                native: false,
                production: None,
                production_oracle: None,
                jit: None,
                alternative: None,
            },
            ProgramResult {
                program: p("b"),
                dart: s("1\n2\n", 0),
                ddc: s("1\n2\n", 0),
                forge: Some(Output {
                    stdout: "1\n".into(),
                    stderr: "erro: X\n".into(),
                    code: 1,
                }),
                native: false,
                production: None,
                production_oracle: None,
                jit: None,
                alternative: None,
            },
            ProgramResult {
                program: p("c"),
                dart: s("1\n", 0),
                ddc: s("1\n", 0),
                forge: Some(Output {
                    stdout: String::new(),
                    stderr: "erro: X\n".into(),
                    code: 1,
                }),
                native: false,
                production: None,
                production_oracle: None,
                jit: None,
                alternative: None,
            },
        ];
        let t = format_report(&r);
        assert!(t.contains("ok     a"), "{t}");
        assert!(t.contains("FAIL   b  (stdout line 2)"), "{t}");
        assert!(t.contains("DartForge development:     1/3 ok"), "{t}");
        assert!(t.contains("   2  erro: X"), "{t}");
        assert!(t.contains("b, c"), "{t}");
    }

    #[test]
    fn a_program_that_the_time_limit_ends_is_reported_as_such() {
        let mut result = ProgramResult {
            program: Program::test("slow"),
            dart: s("1\n2\n", 0),
            ddc: s("1\n2\n", 0),
            forge: Some(s("1\n", TIMEOUT_CODE)),
            native: true,
            production: None,
            production_oracle: None,
            jit: None,
            alternative: None,
        };
        let text = format_report(std::slice::from_ref(&result));
        assert!(
            text.contains("FAIL   slow  (stdout line 2, timed out)"),
            "{text}"
        );
        result.forge = Some(s("1\n", 255));
        let text = format_report(&[result]);
        assert!(text.contains("FAIL   slow  (stdout line 2)"), "{text}");
    }

    #[test]
    fn combined_native_and_web_runs_keep_separate_raw_references() {
        let mut result = ProgramResult {
            program: Program::test("stdio"),
            dart: s("value\r\n", 0),
            ddc: s("", 0),
            forge: Some(s("value\r\n", 0)),
            native: true,
            production: Some(s("value\n", 0)),
            production_oracle: Some(s("value\n", 0)),
            jit: None,
            alternative: None,
        };
        assert!(result.ok());
        assert!(!format_report(std::slice::from_ref(&result)).contains("late names omitted"));
        let matrix = crate::matrix::tsv(std::slice::from_ref(&result), "native");
        assert_eq!(matrix.matches("\tsupported\t").count(), 2, "{matrix}");
        result.forge = Some(s("value\n", 0));
        assert_eq!(result.forge_vs_reference(), Some(Divergence::Line(1)));
        result.forge = Some(s("value\r\n", 0));
        result.production = Some(s("value\r\n", 0));
        assert_eq!(result.production_vs_reference(), Some(Divergence::Line(1)));
    }

    /// On Windows the native VM and the native back end write `\r\n`; the
    /// expected output is versioned with `\n`, and production prints that.
    #[test]
    fn a_native_vm_wrong_program_has_the_line_ending_of_the_vm() {
        let mut program = Program::test("vmw");
        program.vm_wrong = Some("reason".into());
        program.expected = Some(s("TypeError\nok\n", 0));
        let mut r = ProgramResult {
            program,
            dart: s("ok\r\nok\r\n", 0),
            ddc: s("", 0),
            forge: Some(s("TypeError\r\nok\r\n", 0)),
            native: true,
            production: Some(s("TypeError\nok\n", 0)),
            production_oracle: None,
            jit: None,
            alternative: None,
        };
        assert!(r.ok());
        assert_eq!(r.marker_failure(), None);
        r.forge = Some(s("TypeError\nok\n", 0));
        assert_eq!(r.forge_vs_reference(), Some(Divergence::Line(1)));
        // The marker is obsolete when the VM prints the expected output.
        r.dart = s("TypeError\r\nok\r\n", 0);
        assert!(r.marker_failure().is_some());
    }

    fn ir(name: &str, result: Result<&str, &str>) -> ProgramIr {
        ProgramIr {
            name: name.into(),
            result: result.map(IrSummary::of).map_err(str::to_string),
        }
    }

    #[test]
    fn ir_report_format() {
        let r = vec![
            ir("01_a", Ok("define void @dart_main()")),
            ir(
                "02_b",
                Err("[emit-ir] the thread aborted: index out of range\ndetail"),
            ),
            ir("10_c", Ok("")),
        ];
        let t = format_ir_report(&r);
        let lines: Vec<&str> = t.lines().collect();
        let a = IrSummary::of("define void @dart_main()");
        assert_eq!(lines[0], format!("{}        24 01_a", a.hex()));
        assert_eq!(
            lines[1],
            "ERROR 02_b: [emit-ir] the thread aborted: index out of range"
        );
        assert_eq!(lines[2], "6c62272e07bb014262b821756295c58d         0 10_c");
        assert_eq!(lines[4], "3 programs: 2 with IR, 1 with an emission error");
    }

    fn cs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn constructs_described_in_order_with_count() {
        assert_eq!(
            describe_constructs(&cs(&["closure", "cascade", "closure"])),
            "closure ×2, cascade"
        );
    }

    #[test]
    fn constructs_section_counts_all_and_those_blocked_by_one() {
        let progs = vec![
            ("a", cs(&["closure", "cascade", "closure"])),
            ("b", cs(&["closure"])),
            ("c", cs(&["closure", "closure"])),
            ("d", cs(&["await"])),
        ];
        let t = constructs_section(&progs);
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(
            lines[1],
            "Constructs (all diagnostics): 4 programs with diagnostics, 3 distinct constructs, 3 blocked by a single construct"
        );
        assert_eq!(lines[3], "          3            5        2  closure");
        assert_eq!(lines[4], "             only it: b, c");
        assert_eq!(lines[5], "          1            1        1  await");
        assert_eq!(lines[6], "             only it: d");
        assert_eq!(lines[7], "          1            1        0  cascade");
        assert!(constructs_section(&[]).is_empty());
    }

    #[test]
    fn native_report_lists_the_failure_constructs() {
        let p = Program::test("a");
        // The stderr of the native emitter (other crate): its text is what
        // `error_constructs` parses.
        let error = "[compile-native] compile error: not supported by the native backend: closure\n\
                    compile error: not supported by the native backend: closure\n  \
                    not supported by the native backend: closure (a.dart:1:1)\n  \
                    not supported by the native backend: cascade (a.dart:2:1)\n";
        let r = vec![ProgramResult {
            program: p,
            dart: s("1\n", 0),
            ddc: s("", 0),
            forge: Some(Output {
                stdout: String::new(),
                stderr: error.into(),
                code: 1,
            }),
            native: true,
            production: None,
            production_oracle: None,
            jit: None,
            alternative: None,
        }];
        let t = format_report(&r);
        assert!(t.contains("       constructs: closure, cascade"), "{t}");
        assert!(
            t.contains("          1            1        0  cascade"),
            "{t}"
        );
    }

    #[test]
    fn ir_differences_lists_all() {
        let a = vec![
            ir("a", Ok("x")),
            ir("b", Ok("y")),
            ir("c", Err("e\n1")),
            ir("d", Ok("z")),
        ];
        assert!(ir_differences(&a, &a.clone()).is_empty());
        let b = vec![
            ir("a", Ok("x")),
            ir("b", Ok("Y")),
            ir("c", Err("e\n2")),
            ir("d", Ok("Z")),
        ];
        let d = ir_differences(&a, &b);
        assert_eq!(d.len(), 3, "{d:?}");
        assert!(
            d[0].starts_with("b: ") && d[1].starts_with("c: ") && d[2].starts_with("d: "),
            "{d:?}"
        );
        assert_eq!(ir_differences(&a, &b[..3]).len(), 3);
    }
}
