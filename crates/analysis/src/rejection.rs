//! Which programs the compilers refuse, and how they say so.
//!
//! The CFE (what the VM, `dart compile`, `dart2js`, DDC and `frontend_server`
//! run) refuses a program on
//! any compile-time error and lists all of them as
//! `path:line:column: Error: message`. The verifiers that find those errors are
//! the ones `dartforge analyze` runs, which follow the analyzer; [`errors`] runs
//! the ones whose diagnostics are errors of the language and keeps those the CFE
//! gives too (`analyzer_only.rs` has the analyzer's own). `compile-js`,
//! `dartforge-jsprod`, the resident session (`dartforge dev`, `serve`) and the
//! native compiler (`compile-native`, `run`) all decide through this module, so a
//! program is refused by all or by none — but for the numbers, which are of
//! another kind on the web ([`TypeTable::web_target`]).
//!
//! The text of a message is the analyzer's and may differ from the CFE's for the
//! same error; the position is the analyzer's range, which for a call or a
//! member access may start a few columns before the CFE's offset.

use crate::simple_bounds::{self, SimpleBounds};
use dartforge_diagnostics::codes::compile_time_error;
use dartforge_diagnostics::{Diagnostic, ErrorType, Severity, Span};
use dartforge_elements::model::{ClassKind, LibraryId, Program, UnitId, UnitRole};
use dartforge_frontend::ast::DeclKind;
use dartforge_intern::Interner;
use dartforge_types::{BodyTypes, CoreTypes, OutlineTypes, TypeTable};
use std::collections::{HashMap, HashSet};
use std::path::Path;

mod analyzer_only;
mod interop;

pub use analyzer_only::NOT_IN_THE_CFE;

/// A compile-time error, with its place in a file.
///
/// Its `Display` is the CFE's line, with the source line and a caret below when
/// they are known:
///
/// ```
/// use dartforge_analysis::rejection::CompileError;
/// let e = CompileError::in_source("/a/b.dart", "int x = 'a';\n", 8, "No.", Some("invalid_assignment"));
/// assert_eq!((e.line, e.column), (1, 9));
/// assert_eq!(e.to_string(), "/a/b.dart:1:9: Error: No.\nint x = 'a';\n        ^");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    /// Absolute path of the file; empty when the error is not in one (no SDK
    /// library, an unreadable entry point).
    pub file: String,
    /// 1-based line; 0 without a file.
    pub line: usize,
    /// 1-based column in UTF-16 code units, as the CFE counts; 0 without a file.
    pub column: usize,
    /// The error, on one line.
    pub message: String,
    /// The analyzer's name of the error (`invalid_assignment`), when it has one.
    pub code: Option<&'static str>,
    /// The text of the line, without its terminator.
    pub source_line: String,
}

impl CompileError {
    /// An error at byte `offset` of `source`, the text of `file`.
    pub fn in_source(
        file: &str,
        source: &str,
        offset: usize,
        message: &str,
        code: Option<&'static str>,
    ) -> CompileError {
        let (line, column, start) = line_and_column(source, offset);
        let text = &source[start..];
        let end = text.find(['\n', '\r']).unwrap_or(text.len());
        CompileError {
            file: file.to_string(),
            line,
            column,
            message: message.replace(['\n', '\r'], " "),
            code,
            source_line: text[..end].to_string(),
        }
    }

    /// An error with no place in a file.
    pub fn without_place(message: impl Into<String>) -> CompileError {
        CompileError {
            file: String::new(),
            line: 0,
            column: 0,
            message: message.into().replace(['\n', '\r'], " "),
            code: None,
            source_line: String::new(),
        }
    }

    /// The first line of the `Display`: `path:line:column: Error: message`, or
    /// `Error: message` without a file.
    pub fn headline(&self) -> String {
        self.headline_with("Error")
    }

    fn headline_with(&self, severity: &str) -> String {
        if self.file.is_empty() {
            format!("{severity}: {}", self.message)
        } else {
            format!(
                "{}:{}:{}: {severity}: {}",
                self.file, self.line, self.column, self.message
            )
        }
    }
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.headline())?;
        if !self.source_line.is_empty() {
            // Tabs stay tabs, so that the caret lands under the column.
            let mut units = 0;
            let indent: String = self
                .source_line
                .chars()
                .take_while(|c| {
                    units += c.len_utf16();
                    units < self.column
                })
                .map(|c| if c == '\t' { '\t' } else { ' ' })
                .collect();
            write!(f, "\n{}\n{indent}^", self.source_line)?;
        }
        Ok(())
    }
}

/// The 1-based line and UTF-16 column of byte `offset` of `source`, and the byte
/// where the line starts. A line ends at `\n`, `\r\n` or a lone `\r`.
fn line_and_column(source: &str, offset: usize) -> (usize, usize, usize) {
    let mut offset = offset.min(source.len());
    while !source.is_char_boundary(offset) {
        offset -= 1;
    }
    let bytes = source.as_bytes();
    let (mut line, mut start) = (1, 0);
    for i in 0..offset {
        let ends = match bytes[i] {
            b'\n' => true,
            b'\r' => bytes.get(i + 1) != Some(&b'\n'),
            _ => false,
        };
        if ends {
            line += 1;
            start = i + 1;
        }
    }
    let column = source[start..offset].encode_utf16().count() + 1;
    (line, column, start)
}

/// Is `d`, reported by inference in `unit`, of a code that the constant
/// evaluation decides?
fn of_the_evaluation(program: &Program, unit: UnitId, d: &Diagnostic) -> bool {
    let code = d.code.or_else(|| {
        let source = &program.unit(unit).source;
        let text = source.get(d.span.start..d.span.end).unwrap_or("");
        dartforge_types::coded::encode_types(d, text).code
    });
    code.is_some_and(|c| dartforge_types::const_eval::CODES.contains(&c.info().name))
}

/// The errors of a load ([`dartforge_elements::load`]), which are all fatal.
pub fn load_errors(program: &Program, diagnostics: &[Diagnostic]) -> Vec<CompileError> {
    let sources: HashMap<&Path, &str> = program
        .units
        .iter()
        .filter_map(|u| Some((u.path.as_deref()?, u.source.as_str())))
        .collect();
    let mut out: Vec<CompileError> = Vec::new();
    for d in diagnostics {
        let code = d.code.map(|c| c.info().name);
        let e = match &d.place {
            None => CompileError::without_place(d.message.clone()),
            Some(p) => {
                // The loader repeats the place in the text.
                let prefix = format!("{}:{}: ", p.file, d.span.start);
                let message = d.message.strip_prefix(&prefix).unwrap_or(&d.message);
                match sources.get(Path::new(&*p.file)) {
                    Some(s) => CompileError::in_source(&p.file, s, p.span.start, message, code),
                    None => {
                        let source = std::fs::read_to_string(&*p.file).unwrap_or_default();
                        CompileError::in_source(&p.file, &source, p.span.start, message, code)
                    }
                }
            }
        };
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

/// Is `e` the import or export of an internal library of the SDK, which
/// `LanguageOptions::internal_libraries` allows?
pub fn is_internal_library(e: &CompileError) -> bool {
    matches!(
        e.code,
        Some("import_internal_library" | "export_internal_library")
    )
}

/// The line that ends a refused compilation: how many errors there are and the
/// analyzer's names of them, which the CFE's format has no place for.
///
/// ```
/// use dartforge_analysis::rejection::{CompileError, summary};
/// let e = CompileError::in_source("/a/b.dart", "int x = 'a';\n", 8, "No.", Some("invalid_assignment"));
/// assert_eq!(summary(&[e.clone(), e]), "2 compilation error(s): invalid_assignment");
/// ```
pub fn summary(errors: &[CompileError]) -> String {
    let codes: std::collections::BTreeSet<&str> = errors.iter().filter_map(|e| e.code).collect();
    let count = format!("{} compilation error(s)", errors.len());
    if codes.is_empty() {
        count
    } else {
        format!("{count}: {}", Vec::from_iter(codes).join(", "))
    }
}

/// What the type phases produced for a program, for [`errors`].
pub struct Analyzed<'a> {
    /// The loaded program.
    pub program: &'a Program,
    /// Its names.
    pub interner: &'a Interner,
    /// The types of `outline` and `bodies`.
    pub table: &'a mut TypeTable,
    /// The core types.
    pub core: &'a CoreTypes,
    /// The declarations' types.
    pub outline: &'a OutlineTypes,
    /// The bodies of at least `libraries`, inferred recording the local
    /// declarations (the constant evaluation reads them).
    pub bodies: &'a BodyTypes,
    /// The libraries to judge (the user's; the SDK's are not judged).
    pub libraries: &'a [LibraryId],
    /// The libraries whose bodies `bodies` has: a constant of another one is
    /// unknown, not wrong.
    pub inferred: &'a HashSet<LibraryId>,
    /// `simple_bounds` of the program, when the caller keeps it: it depends only
    /// on the declarations.
    pub bounds: Option<&'a SimpleBounds>,
}

/// A diagnostic and the unit it is in, when its emitter knew it.
pub type Found = (Option<UnitId>, Diagnostic);

/// The compile-time errors of `a.libraries`: those among `typed` (what
/// resolving the outline and inferring the bodies reported) and those of the
/// declaration and constant verifiers, in the order of the program's units and,
/// in each, of the source. Empty when the official compilers accept the program.
pub fn errors(a: &mut Analyzed<'_>, typed: Vec<Found>) -> Vec<CompileError> {
    check(a, typed, 0).0
}

/// Type diagnostics to report only when compilation succeeds.
#[derive(Default)]
pub struct Warnings {
    /// The warnings of dart2js that are not about types, with no limit.
    of_the_checks: Vec<(UnitId, Diagnostic)>,
    entries: Vec<Found>,
    outline: usize,
    /// See [`Warnings::cyclic`].
    cyclic: bool,
}

impl Warnings {
    /// Whether a constant of the program needs itself, in some path that its
    /// evaluation may take. Then an edit in one library can make an error in another
    /// one, whose text did not change.
    pub fn cyclic(&self) -> bool {
        self.cyclic
    }

    /// Keeps, of the warnings that the checks gave, those of the libraries that `kept`
    /// says.
    pub fn retain_of_the_checks(&mut self, program: &Program, kept: impl Fn(LibraryId) -> bool) {
        self.of_the_checks
            .retain(|(u, _)| kept(program.unit(*u).library));
    }

    /// Print the requested warnings and return the outline and body counts.
    ///
    /// ```
    /// use dartforge_analysis::rejection::Warnings;
    /// assert_eq!(Warnings::default().print(&Default::default()), (0, 0));
    /// ```
    pub fn print(&self, program: &Program) -> (usize, usize) {
        for line in self.of_the_checks(program) {
            eprintln!("{line}");
        }
        let total = self.entries.len();
        if total == 0 {
            return (0, 0);
        }
        let limit = std::env::var("DARTFORGE_WARNINGS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20usize);
        for line in self.lines(program, limit) {
            eprintln!("{line}");
        }
        eprintln!("({total} type warning(s); DARTFORGE_WARNINGS=N shows more)");
        if std::env::var("DARTFORGE_WARNINGS_SUMMARY").is_ok() {
            let mut counts = HashMap::new();
            for (_, d) in &self.entries {
                *counts.entry(&d.message).or_insert(0usize) += 1;
            }
            let mut counts: Vec<_> = counts.into_iter().collect();
            counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
            for (m, n) in counts.iter().take(30) {
                eprintln!("{n:6}  {m}");
            }
        }
        (self.outline, total - self.outline)
    }

    /// The warnings that dart2js gives with its own checks of JavaScript interop,
    /// as `path:line:column: Warning: message`.
    ///
    /// ```
    /// use dartforge_analysis::rejection::Warnings;
    /// assert_eq!(Warnings::default().of_the_checks(&Default::default()).count(), 0);
    /// ```
    pub fn of_the_checks(&self, program: &Program) -> impl Iterator<Item = String> {
        self.of_the_checks
            .iter()
            .map(|(unit, d)| located(program, *unit, d).headline_with("Warning"))
    }

    fn lines(&self, program: &Program, limit: usize) -> impl Iterator<Item = String> {
        self.entries.iter().take(limit).map(move |(unit, d)| {
            let mut warning = match unit {
                Some(u) => located(program, *u, d),
                None => CompileError::without_place(&d.message),
            };
            if let Some(c) = d.code {
                warning.message = format!("{}: {}", c.info().name, warning.message);
            }
            warning.headline_with("Warning")
        })
    }
}

fn typed_diagnostics(
    program: &Program,
    libraries: &[LibraryId],
    typed: Vec<Found>,
    outline_count: usize,
) -> (Vec<(UnitId, Diagnostic)>, Warnings) {
    let mut found: Vec<(UnitId, Diagnostic)> = Vec::new();
    let mut warnings = Warnings::default();
    for (i, (unit, d)) in typed.into_iter().enumerate() {
        let unit = unit.or_else(|| containing_unit(program, libraries, d.span));
        match unit {
            Some(u)
                if program.library(program.unit(u).library).is_sdk
                    || program.unit(u).role == UnitRole::Patch =>
            {
                continue;
            }
            // Inference also looks at constants, knowing less of their values:
            // the evaluation below is the one that judges them.
            Some(u) if !of_the_evaluation(program, u, &d) => found.push((u, d.clone())),
            // With no unit to show, a language error still refuses the program.
            None if rejects(&d, "") => found.push((UnitId(0), d.clone())),
            _ => {}
        }
        warnings.outline += usize::from(i < outline_count);
        warnings.entries.push((unit, d));
    }
    (found, warnings)
}

/// Like [`errors`], retaining user diagnostics for a successful compilation.
/// The first `outline_count` diagnostics are from outline resolution.
///
/// ```
/// use dartforge_analysis::rejection::{Analyzed, check};
/// fn compile(a: &mut Analyzed<'_>) {
///     let (errors, warnings) = check(a, Vec::new(), 0);
///     if errors.is_empty() {
///         warnings.print(a.program);
///     }
/// }
/// ```
pub fn check(
    a: &mut Analyzed<'_>,
    typed: Vec<Found>,
    outline_count: usize,
) -> (Vec<CompileError>, Warnings) {
    let (program, libraries) = (a.program, a.libraries);
    let mut judged = vec![false; program.libraries.len()];
    for l in libraries {
        judged[l.0 as usize] = !program.library(*l).is_sdk;
    }
    let (mut found, mut warnings) = typed_diagnostics(program, libraries, typed, outline_count);
    let libraries: Vec<LibraryId> = libraries
        .iter()
        .copied()
        .filter(|l| judged[l.0 as usize])
        .collect();
    declaration_errors(a, &libraries, &mut found);
    let (constants, cyclic) = dartforge_types::const_eval::verify_program(
        program, a.interner, a.table, a.core, a.outline, a.bodies, a.inferred, &libraries,
    );
    found.extend(constants);
    warnings.cyclic = cyclic;

    if a.table.web_target {
        interop::errors(a, &libraries, &mut found);
        // A literal over 64 bits has that error on every target, and only it.
        let too_large: HashSet<(UnitId, usize)> = (found.iter())
            .filter(|(_, d)| named(d, "integer_literal_out_of_range"))
            .map(|(u, d)| (*u, d.span.start))
            .collect();
        for lib in &libraries {
            for &u in &program.library(*lib).units {
                let inexact = inexact_integers(program, a, u).into_iter();
                found.extend(
                    inexact
                        .filter(|d| !too_large.contains(&(u, d.span.start)))
                        .map(|d| (u, d)),
                );
            }
        }
    }
    // The CFE checks the argument of a constant constructor once. For `(1)` one
    // of the two errors is at the parentheses and the other inside.
    let without_parentheses = |u: UnitId, d: &Diagnostic| {
        let source = &program.unit(u).source;
        let (mut start, mut end) = (d.span.start, d.span.end);
        while let Some(inside) = (source.get(start..end))
            .and_then(|s| s.strip_prefix('('))
            .and_then(|s| s.strip_suffix(')'))
        {
            let text = inside.trim();
            start += 1 + (inside.len() - inside.trim_start().len());
            end = start + text.len();
        }
        (u, start, end)
    };
    let arguments: HashSet<(UnitId, usize, usize)> = (found.iter())
        .filter(|(_, d)| named(d, "argument_type_not_assignable"))
        .map(|(u, d)| without_parentheses(*u, d))
        .collect();
    found.retain(|(u, d)| {
        !(named(d, "const_constructor_param_type_mismatch")
            && arguments.contains(&without_parentheses(*u, d)))
    });

    let mut kept: Vec<(UnitId, Diagnostic)> = Vec::new();
    for (unit, d) in found {
        let u = program.unit(unit);
        if !judged[u.library.0 as usize] || u.role == UnitRole::Patch {
            continue;
        }
        let text = u.source.get(d.span.start..d.span.end).unwrap_or("");
        let d = dartforge_types::coded::encode_types(&d, text);
        if rejects(&d, text) && !analyzer_only::analyzer_only(program, a.interner, unit, &d) {
            kept.push((unit, d));
        }
    }
    kept.sort_by(|(u, d), (v, e)| {
        (u, d.span.start, d.span.end).cmp(&(v, e.span.start, e.span.end))
    });
    kept.dedup_by(|(u, d), (v, e)| u == v && d.span == e.span && d.message == e.message);
    (warnings.of_the_checks, kept) =
        (kept.into_iter()).partition(|(_, d)| d.code.is_none() && d.severity == Severity::Warning);
    let errors = kept
        .iter()
        .map(|(unit, d)| located(program, *unit, d))
        .collect();
    (errors, warnings)
}

fn located(program: &Program, unit: UnitId, d: &Diagnostic) -> CompileError {
    let u = program.unit(unit);
    let file = program.unit_path(unit);
    // `language error: path:offset: message` (`types::codes`).
    let message = d
        .message
        .strip_prefix(dartforge_types::codes::LANGUAGE_ERROR)
        .unwrap_or(&d.message);
    let prefix = format!("{file}:{}: ", d.span.start);
    let message = message.strip_prefix(&prefix).unwrap_or(message);
    CompileError::in_source(
        &file,
        &u.source,
        d.span.start,
        message,
        d.code.map(|c| c.info().name),
    )
}

/// Whether `d` is the error that the analyzer calls `name`.
fn named(d: &Diagnostic, name: &str) -> bool {
    d.code.is_some_and(|c| c.info().name == name)
}

/// The `int` literals of `unit` that no JavaScript number represents
/// (`9007199254740993`), which only the web targets of the CFE refuse.
fn inexact_integers(program: &Program, a: &Analyzed<'_>, unit: UnitId) -> Vec<Diagnostic> {
    let u = program.unit(unit);
    let types = a.bodies.units.get(unit.0 as usize);
    let mut out = Vec::new();
    for (i, e) in u.ast.exprs.iter().enumerate() {
        let dartforge_frontend::ast::ExprKind::Int(span) = e.kind else {
            continue;
        };
        let text = u.source.get(span.start..span.end).unwrap_or("");
        let Some(nearest) = nearest_js_integer(text) else {
            continue;
        };
        let id = dartforge_frontend::ast::ExprId(i as u32);
        // In a `double` context the literal is a `double`.
        if types.and_then(|t| t.get_type(id)) == Some(a.core.double) {
            continue;
        }
        out.push(Diagnostic::new(
            format!(
                "{}The integer literal {text} can't be represented exactly in JavaScript. Try changing the literal to something that can be represented in JavaScript. In JavaScript {nearest} is the nearest value that can be represented exactly.",
                dartforge_types::codes::LANGUAGE_ERROR
            ),
            span,
        ));
    }
    out
}

/// The JavaScript number nearest to the integer literal `text`, written in the
/// same base, when it is not the literal's own value. `None` too for a literal
/// over 64 bits, which is an error on every target.
fn nearest_js_integer(text: &str) -> Option<String> {
    let digits = text.replace('_', "");
    let hex = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"));
    let value = match hex {
        Some(h) => u64::from_str_radix(h, 16).ok()?,
        None => digits.parse().ok()?,
    };
    let nearest = value as f64 as u128;
    (nearest != u128::from(value)).then(|| match hex {
        Some(_) => format!("0x{nearest:x}"),
        None => nearest.to_string(),
    })
}

/// Is `d` an error the CFE refuses the program on? `text` is the source in its
/// range.
fn rejects(d: &Diagnostic, text: &str) -> bool {
    if dartforge_types::codes::is_compile_error(&d.message) {
        return true;
    }
    let Some(code) = d.code else { return false };
    let info = code.info();
    d.severity == Severity::Error
        && matches!(
            info.error_type,
            ErrorType::CompileTimeError
                | ErrorType::CheckedModeCompileTimeError
                | ErrorType::SyntacticError
        )
        // The synthetic identifier of a syntax error is not a name.
        && !(text.is_empty() && info.name.starts_with("undefined_"))
}

/// The unit of `libraries` whose source can have `span`, when there is only one.
fn containing_unit(program: &Program, libraries: &[LibraryId], span: Span) -> Option<UnitId> {
    let mut units = libraries
        .iter()
        .flat_map(|l| program.library(*l).units.iter().copied())
        .filter(|u| span.end <= program.unit(*u).source.len());
    let first = units.next()?;
    units.next().is_none().then_some(first)
}

/// The verifiers of declarations: duplicate names, clauses, members, overrides,
/// missing implementations, initialization, bounds…, as the `analyze` engine
/// runs them (`dartforge_parity::analysis`), without those that only warn.
fn declaration_errors(
    a: &mut Analyzed<'_>,
    libraries: &[LibraryId],
    found: &mut Vec<(UnitId, Diagnostic)>,
) {
    use dartforge_types as t;
    let Analyzed {
        program,
        interner,
        table,
        core,
        outline,
        bodies,
        bounds,
        ..
    } = a;
    let (program, interner, core, outline, bodies) =
        (*program, *interner, *core, *outline, *bodies);
    let decisions = t::phase_mixins::decisions(
        program,
        interner,
        table,
        core,
        outline,
        libraries,
        Some(bodies),
    );
    let computed;
    let bounds = match *bounds {
        Some(b) => b,
        None => {
            computed = simple_bounds::compute(program);
            &computed
        }
    };
    let judge = |table: &mut TypeTable, lib: LibraryId| {
        let mut found = Vec::new();
        library_errors(
            program, interner, table, core, outline, bodies, bounds, lib, &mut found,
        );
        found
    };
    // A library is judged on its own, and the types a judgement adds to the
    // table show in no diagnostic's identity: each thread has a table. The copy
    // only pays for a whole program, not for the edit of a resident session.
    let jobs = match libraries.len() {
        0..32 => 1,
        _ => dartforge_elements::parallel::jobs(),
    };
    if jobs == 1 {
        let _decisions = Decisions::set(decisions);
        let _interfaces = t::inheritance::SharedInterfaces::new();
        for &lib in libraries {
            found.extend(judge(table, lib));
        }
        return;
    }
    let table: &TypeTable = table;
    let parts = dartforge_elements::parallel::run(jobs, libraries.len(), 4, |queue, out| {
        let _decisions = Decisions::set(decisions.clone());
        let mut table = table.clone();
        let _interfaces = t::inheritance::SharedInterfaces::new();
        while let Some(range) = queue.take() {
            out.extend(range.map(|i| (i, judge(&mut table, libraries[i]))));
        }
    });
    found.extend(parts.into_iter().flatten());
}

/// The mixin decisions of this thread, which the clauses' gate reads; they are
/// cleared on every way out.
struct Decisions;

impl Decisions {
    fn set(decisions: crate::clauses::MixinDecisions) -> Decisions {
        crate::clauses::set_mixin_decisions(Some(decisions));
        Decisions
    }
}

impl Drop for Decisions {
    fn drop(&mut self) {
        crate::clauses::set_mixin_decisions(None);
    }
}

/// [`declaration_errors`] of one library.
#[allow(clippy::too_many_arguments)]
fn library_errors(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
    bounds: &SimpleBounds,
    lib: LibraryId,
    found: &mut Vec<(UnitId, Diagnostic)>,
) {
    use dartforge_types as t;
    let library = program.library(lib);
    let ids: Vec<UnitId> = library
        .units
        .iter()
        .copied()
        .filter(|u| program.unit(*u).role != UnitRole::Patch)
        .collect();
    let units: Vec<crate::Unit<'_>> = ids
        .iter()
        .map(|u| crate::Unit {
            ast: &program.unit(*u).ast,
            unit: &program.unit(*u).unit,
            source: &program.unit(*u).source,
        })
        .collect();
    let wildcard = library
        .features
        .has(dartforge_frontend::features::Feature::WildcardVariables);
    let new_syntax =
        program.library_reference(lib) == dartforge_diagnostics::AnalyzerReference::V3_13;
    let paths: Vec<String> = ids.iter().map(|u| program.unit_path(*u)).collect();
    let mut by_index =
        crate::duplicates::duplicates_with_paths(&units, &paths, interner, wildcard, !new_syntax);
    by_index.extend(crate::enums::without_constants(&units));
    by_index.extend(crate::constructors::check(&units, interner));
    found.extend(by_index.into_iter().map(|(i, d)| (ids[i], d)));
    for (i, u) in units.iter().enumerate() {
        let mut here = crate::externals::initializers(*u);
        here.extend(crate::a_context::check(*u));
        here.extend(crate::c2_syntactic::check(*u, interner));
        here.extend(crate::records::check(u, interner, library.features));
        here.extend(crate::initialization::uninitialized_constants(
            u, interner, true,
        ));
        here.extend(crate::phases::colon_for_default_value(
            *u,
            library.features.version().major < 3,
        ));
        here.extend(crate::phases::built_in_as_type(
            *u,
            interner,
            library
                .features
                .has(dartforge_frontend::features::Feature::Augmentations)
                || library
                    .features
                    .has(dartforge_frontend::features::Feature::Macros),
        ));
        let unit = ids[i];
        here.extend(crate::operators::arity(*u, interner, &|scope, t| {
            Some(crate::members::is_void_annotation(
                program,
                interner.lookup("_"),
                unit,
                scope,
                t,
            ))
        }));
        found.extend(here.into_iter().map(|d| (ids[i], d)));
    }
    found.extend(crate::imports::deferred_extensions(program, lib));
    found.extend(crate::imports::internal_and_deferred_directives(
        program, lib,
    ));
    found.extend(crate::imports::ambiguous_exports(program, lib, interner));
    found.extend(crate::imports::deferred_types(program, lib, interner));
    found.extend(crate::modifiers::outside_library(program, lib, interner));
    found.extend(crate::modifiers::restricted_supertypes(
        program, lib, interner,
    ));
    // The CFE has a rule of its own for the superclass again in `implements`.
    let of_the_analyzer = |d: &Diagnostic| {
        d.code.is_some_and(|c| {
            c.info().unique == compile_time_error::IMPLEMENTS_SUPER_CLASS.info().unique
        })
    };
    found.extend(
        crate::clauses::check(program, lib, interner)
            .into_iter()
            .filter(|(_, d)| !of_the_analyzer(d)),
    );
    found.extend(implemented_superclasses(program, lib, interner));
    found.extend(crate::members::check(program, lib, interner));
    found.extend(simple_bounds::check(program, lib, interner, bounds));

    uninitialized_finals(
        program, interner, table, core, outline, lib, &ids, &units, found,
    );
    let classes = crate::clauses::inheritance_verifier_proceeds(program, lib, interner);
    found.extend(t::phase_inheritance::inconsistencies(
        program, interner, table, core, outline, &classes,
    ));
    found.extend(t::override_checks::invalid_overrides(
        program, interner, table, core, outline, &classes,
    ));
    found.extend(t::override_checks::enum_members(
        program, interner, table, core, outline, &classes,
    ));
    found.extend(t::override_checks::abstract_members(
        program, interner, table, core, outline, &classes,
    ));
    found.extend(t::override_checks::conflicting_members(
        program, interner, table, core, outline, lib,
    ));
    found.extend(t::override_checks::enum_statics(
        program, interner, table, core, outline, lib,
    ));
    found.extend(t::override_checks::default_values_with(
        program,
        interner,
        table,
        Some(core),
        outline,
        Some(bodies),
        lib,
    ));
    found.extend(t::override_checks::uninitialized_variables(
        program, interner, table, outline, lib,
    ));
    found.extend(t::override_checks::getters_and_setters(
        program, interner, table, core, outline, lib, &classes,
    ));
    found.extend(t::variance::variance(
        program, interner, table, outline, lib,
    ));
    found.extend(t::variance::non_covariant_positions_in_representation(
        program, table, outline, lib,
    ));
    found.extend(t::a_main::main_function(
        program, interner, table, core, outline, lib,
    ));
    let open = |id| crate::clauses::gate(program, lib, interner, id) == crate::clauses::Gate::Open;
    found.extend(t::phase_generics::generic_conflicts(
        program, interner, table, core, outline, lib, &open,
    ));
    found.extend(t::bound_checks::enum_instantiated_to_bounds(
        program, interner, table, core, outline, lib,
    ));
    found.extend(t::extension_types::verify(
        program, interner, table, core, outline, lib,
    ));
    for &u in &ids {
        let body = bodies.units.get(u.0 as usize);
        found.extend(
            t::bound_checks::arguments_out_of_bounds(
                program, interner, table, core, outline, body, u,
            )
            .into_iter()
            .map(|d| (u, d)),
        );
        if let Some(body) = body {
            found.extend(
                t::bound_checks::inferred_arguments_out_of_bounds(
                    program, interner, table, core, outline, body, u,
                )
                .into_iter()
                .map(|d| (u, d)),
            );
        }
    }
    applications_over_factories(program, interner, lib, found);
}

/// A mixin application, named or of a `with` clause, over a class that only has
/// factories: the CFE gives it a default constructor, whose `super()` finds none
/// (`installForwardingConstructors`, `kernel_target.dart`). The analyzer has no
/// message for some of them; this one is what it says of the others.
fn applications_over_factories(
    program: &Program,
    interner: &Interner,
    lib: LibraryId,
    found: &mut Vec<(UnitId, Diagnostic)>,
) {
    for &c in &program.index().library_classes[lib.0 as usize] {
        let class = program.class(c);
        let (Some(d), Some(s)) = (class.decl, class.supertype_class) else {
            continue;
        };
        let sup = program.class(s);
        if class.library != lib
            || !matches!(class.kind, ClassKind::Class | ClassKind::MixinApplication)
            || class.mixin_classes.is_empty()
            || sup.kind != ClassKind::Class
            || sup.constructors.is_empty()
            || (sup.constructors.values()).any(|&f| !program.function(f).factory)
        {
            continue;
        }
        let DeclKind::Class(k) = &program.unit(d.unit).ast.decl(d.decl).kind else {
            continue;
        };
        let at = |(u, e): &(UnitId, Diagnostic)| *u == d.unit && e.span == k.name.span;
        if !found.iter().any(at) {
            let names = [interner.resolve(class.name), interner.resolve(sup.name)];
            let code =
                dartforge_diagnostics::codes::compile_time_error::NO_GENERATIVE_CONSTRUCTORS_IN_SUPERCLASS;
            found.push((d.unit, Diagnostic::with_code(code, k.name.span, names)));
        }
    }
}

/// The classes and mixins of `lib` that implement their own superclass, on the
/// name of the declaration (the CFE's `ImplementsSuperClass`).
///
/// The superclass is that of the class the CFE builds. `class C extends A with M`
/// extends a class made for `A with M`, so `C` may implement `A`, which the
/// analyzer refuses. `class C = A with M` is that class itself. A mixin extends
/// its single `on` type, or `Object` without one; two `on` types make a class
/// of their own. The analyzer does not check mixins.
fn implemented_superclasses(
    program: &Program,
    lib: LibraryId,
    interner: &Interner,
) -> Vec<(UnitId, Diagnostic)> {
    let mut found = Vec::new();
    for &id in &program.index().library_classes[lib.0 as usize] {
        let class = program.class(id);
        let Some(decl) = class.decl else { continue };
        let name = match &program.unit(decl.unit).ast.decl(decl.decl).kind {
            DeclKind::Class(x) => x.name,
            DeclKind::Mixin(x) => x.name,
            _ => continue,
        };
        let superclass = match class.kind {
            ClassKind::Class if class.mixins.is_empty() => class.supertype_class,
            ClassKind::MixinApplication if class.mixins.len() == 1 => class.supertype_class,
            ClassKind::Mixin => match class.on.len() {
                0 => class.interface_classes.iter().copied().find(|&i| {
                    let i = program.class(i);
                    interner.resolve(i.name) == "Object"
                        && program.library(i.library).uri == "dart:core"
                }),
                1 => class.on_classes.first().copied(),
                _ => None,
            },
            _ => None,
        };
        if let Some(s) = superclass
            && class.interface_classes.contains(&s)
        {
            let superclass = interner.resolve(program.class(s).name);
            found.push((
                decl.unit,
                Diagnostic::with_code(
                    compile_time_error::IMPLEMENTS_SUPER_CLASS,
                    name.span,
                    [superclass],
                ),
            ));
        }
    }
    found
}

/// `final` fields and variables that nothing initializes, and the non-nullable
/// fields the constructors leave out (which need the type of each field).
#[allow(clippy::too_many_arguments)]
fn uninitialized_finals(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    lib: LibraryId,
    ids: &[UnitId],
    units: &[crate::Unit<'_>],
    found: &mut Vec<(UnitId, Diagnostic)>,
) {
    use dartforge_elements::model::VariableRef;
    let mut non_nullable: HashMap<(usize, usize), bool> = HashMap::new();
    for &v_id in &program.index().library_variables[lib.0 as usize] {
        let var = program.variable(v_id);
        let VariableRef::Field {
            unit,
            member,
            index,
        } = var.node
        else {
            continue;
        };
        if var.library != lib || var.static_ {
            continue;
        }
        let Some(ui) = ids.iter().position(|u| *u == unit) else {
            continue;
        };
        let dartforge_frontend::ast::MemberKind::Field(list) =
            &program.unit(unit).ast.member(member).kind
        else {
            continue;
        };
        let types = &outline.variables[v_id.0 as usize];
        let (Some(v), Some(ty)) = (
            list.variables.get(index),
            types.declared_type.or(types.inferred),
        ) else {
            continue;
        };
        let mut env = dartforge_types::subtyping::SubtypeEnv::new(table, &outline.hierarchy, core);
        let nullable = dartforge_types::subtyping::is_subtype(core.null, ty, &mut env);
        non_nullable.insert((ui, v.name.span.start), !nullable);
    }
    let uninitialized =
        crate::initialization::uninitialized_finals_with(units, interner, &|u, s| {
            non_nullable.get(&(u, s)).copied()
        });
    found.extend(uninitialized.into_iter().map(|(i, d)| (ids[i], d)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_are_utf16_and_lines_take_every_terminator() {
        let source = "a\r\nb\rc\n\u{1F600}\u{e9}x";
        assert_eq!(line_and_column(source, 0), (1, 1, 0));
        assert_eq!(line_and_column(source, 3), (2, 1, 3));
        assert_eq!(line_and_column(source, 5), (3, 1, 5));
        // A surrogate pair counts two, the accented letter one.
        assert_eq!(line_and_column(source, source.len() - 1), (4, 4, 7));
        // Past the end, and inside a character.
        assert_eq!(line_and_column(source, 99).0, 4);
        assert_eq!(line_and_column(source, 8), (4, 1, 7));
    }

    #[test]
    fn warning_limit_and_counts_exclude_sdk_parts() {
        use dartforge_elements::generated::GenerationBuilder;
        use dartforge_elements::load::load_lenient_entries;
        let root = std::env::current_dir().unwrap();
        let main = root.join("main.dart");
        let part = root.join("part.dart");
        let source = "// first\r\n//😀éx";
        let mut generation = GenerationBuilder::new();
        generation.put(main.clone(), source, "test", vec![]);
        generation.put(part.clone(), source, "test", vec![]);
        let (mut program, _) = load_lenient_entries(
            &[&main, &part],
            &Default::default(),
            None,
            &mut Interner::new(),
            None,
            None,
            Some(generation.finish(0).unwrap()),
        );
        let user = program.libraries[0].units[0];
        let sdk = program.libraries[1].units[0];
        program.libraries[1].is_sdk = true;
        program.units[sdk.0 as usize].role = UnitRole::Part;
        let diagnostic = |message: &str| {
            Diagnostic::new(
                message.to_owned(),
                Span {
                    start: source.len() - 1,
                    end: source.len(),
                },
            )
        };
        let typed = vec![
            (Some(sdk), diagnostic("sdk outline")),
            (Some(user), diagnostic("outline")),
            (Some(sdk), diagnostic("sdk body")),
            (Some(user), diagnostic("body")),
        ];
        let (_, warnings) = typed_diagnostics(&program, &[LibraryId(0)], typed, 2);
        assert_eq!((warnings.outline, warnings.entries.len()), (1, 2));
        let file = program.unit_path(user);
        assert_eq!(
            warnings.lines(&program, 1).collect::<Vec<_>>(),
            [format!("{file}:2:6: Warning: outline")]
        );
        assert_eq!(
            warnings.lines(&program, 2).last().unwrap(),
            format!("{file}:2:6: Warning: body")
        );
        assert!(warnings.lines(&Program::default(), 0).next().is_none());
    }

    #[test]
    fn only_inexact_integers_have_a_nearest_one() {
        for exact in [
            "0",
            "9007199254740992",
            "0x20000000000000",
            "1_000",
            "18446744073709551616",
        ] {
            assert_eq!(nearest_js_integer(exact), None, "{exact}");
        }
        assert_eq!(
            nearest_js_integer("9007199254740993").unwrap(),
            "9007199254740992"
        );
        assert_eq!(
            nearest_js_integer("0x7fffffffffffffff").unwrap(),
            "0x8000000000000000"
        );
    }

    #[test]
    fn caret_keeps_tabs() {
        let e = CompileError::in_source("a.dart", "\t\tx y\r\n", 4, "m", None);
        assert_eq!(e.to_string(), "a.dart:1:5: Error: m\n\t\tx y\n\t\t  ^");
    }
}
