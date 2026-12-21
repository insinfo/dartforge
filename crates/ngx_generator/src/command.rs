//! The command line of the generator: one generation, or a resident process
//! that answers requests.
//!
//! The resident process speaks `dfdev/1` (`docs/DEV-PROTOCOLO.md`), the protocol
//! of `dartforge dev --protocol`, with the same messages and the same meaning of
//! their fields. The output directory of the protocol is the package itself.

use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use serde_json::{Value, json};

use crate::cache::Store;
use crate::diagnostics::Problem;
use crate::incremental::{
    self, Change, Generator, Options, Refusal, Start, Update, Warnings, Written,
};
use crate::paths;

/// Name and version of the protocol, in the `hello`.
pub const PROTOCOL: &str = "dfdev/1";

/// The arguments that [`run`] accepts.
pub const USAGE: &str =
    "usage: dartforge ngx [<package directory>] [--protocol] [--partial] [--sass] [--no-cache]
                    [--no-global-styles] [--threads <n>] [-c <name>[,<name>...]] [--codegen-only]

Writes the .ngx.dart files of an ngx_next package, as `ngx build` does.

  --protocol     stay in memory and answer dfdev/1 requests on stdin and stdout
  --partial      when a library is refused, write the others and list it; the
                 default is to write nothing
  --sass         compile Sass, which is not proven equal to the official one
  --no-cache     generate everything, and leave nothing for the next time
  --no-global-styles
                 do not compile the .scss, .sass and .less files of web/ to the .css
                 files next to them (`ngx serve` compiles and serves them itself)
  --threads <n>  threads that compile (default: one per processor)
  -c, --configuration <name>[,<name>...]
                 apply these configurations of ngx.json in order, as `ngx build -c`
  --codegen-only as `ngx build --codegen-only`: an application (\"browser\" in
                 ngx.json) does not get its default configuration; its output
                 (dart2js and dist/) is never written by this command";

/// What the command line asks for.
#[derive(Debug)]
struct Command {
    root: PathBuf,
    protocol: bool,
    partial: bool,
    options: Options,
}

impl Command {
    fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut root = None;
        let mut command = Command {
            root: PathBuf::from("."),
            protocol: false,
            partial: false,
            options: Options::default(),
        };
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            match a.to_str() {
                Some("--protocol") => command.protocol = true,
                Some("--partial") => command.partial = true,
                Some("--sass") => command.options.allow_sass = true,
                Some("--no-cache") => command.options.cache = false,
                Some("--codegen-only") => command.options.codegen_only = true,
                Some("--no-global-styles") => command.options.global_styles = false,
                Some("-c" | "--configuration") => {
                    let value = args
                        .next()
                        .ok_or("-c requires the names of configurations")?;
                    let value = value.to_string_lossy().into_owned();
                    command
                        .options
                        .configurations
                        .extend(crate::project::configurations([value.as_str()]));
                }
                Some("--threads") => {
                    command.options.threads = args
                        .next()
                        .and_then(|n| n.to_str()?.parse().ok())
                        .filter(|n| *n > 0)
                        .ok_or("--threads requires a positive number")?;
                }
                Some(a) if a.starts_with('-') => {
                    return Err(format!("unknown option {a}\n{USAGE}"));
                }
                _ if root.is_none() => root = Some(PathBuf::from(a)),
                _ => return Err(USAGE.into()),
            }
        }
        if let Some(root) = root {
            command.root = root;
        }
        Ok(command)
    }
}

/// Runs the command with the arguments after its name.
///
/// # Errors
///
/// Returns an error for a wrong command line, a package that cannot be read, a
/// file that cannot be written and, without `--partial`, a refused library.
pub fn run(args: impl IntoIterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
    let args: Vec<OsString> = args.into_iter().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let mut command = Command::parse(args)?;
    if command.protocol {
        // As `ngx watch`: no application output, and no default configuration
        // of an application.
        command.options.codegen_only = true;
        let mut session = Session::new(&command.root, command.options, command.partial)?;
        session.serve(io::stdin().lock(), &mut io::stdout().lock())?;
        return Ok(());
    }
    let start = Instant::now();
    let done = generate(&command)?;
    println!(
        "ngx: {} written, {} unchanged, {} deleted, {} refused ({} ms)",
        done.written,
        done.unchanged,
        done.deleted,
        libraries(done.refused),
        milliseconds(start),
    );
    // `ngx build` of an application goes on with its output, which is not
    // done here.
    let options = &command.options;
    if !options.codegen_only
        && let Ok(root) = paths::canonical(&command.root)
        && let Ok((_, true)) =
            crate::application::configurations(&root, &options.configurations, false)
    {
        eprintln!("unsupported: {}", crate::application::PUBLICATION_REFUSED);
    }
    Ok(())
}

/// What a generation did, in numbers.
#[derive(Debug, PartialEq)]
struct Done {
    written: usize,
    unchanged: usize,
    deleted: usize,
    refused: usize,
}

fn generate(command: &Command) -> Result<Done, Box<dyn Error>> {
    let (options, partial) = (&command.options, command.partial);
    let root =
        paths::canonical(&command.root).map_err(|e| format!("{}: {e}", command.root.display()))?;
    let refused = |n: usize| {
        format!(
            "{} refused; nothing was written (--partial writes the others)",
            libraries(n)
        )
    };
    let store = store_of(&root, options);
    let (mut generator, mut update) =
        match incremental::start(&root, options, store.as_ref(), Some(partial))? {
            Start::Generated(generator, update) => (generator, update),
            Start::Same(report) => {
                log(report.warnings.iter().chain(&report.refused));
                if report.refused_libraries > 0 && !partial {
                    return Err(refused(report.refused_libraries).into());
                }
                return Ok(Done {
                    written: 0,
                    unchanged: report.files,
                    deleted: 0,
                    refused: report.refused_libraries,
                });
            }
        };
    let writes = update.refused.is_empty() || partial;
    if writes {
        generator.restore(&mut update);
    }
    log(update.warnings.iter().flat_map(|w| &w.problems));
    log(update.refused.iter().flat_map(|r| &r.problems));
    let done = if writes {
        Some(update.write_noting(Some(&mut generator)))
    } else {
        None
    };
    if let Some(store) = &store {
        generator.save(store);
    }
    let files = generator.count();
    // The process ends here: the memory does not have to be given back piece by
    // piece.
    std::mem::forget(generator);
    let done = done.ok_or_else(|| refused(update.refused.len()))??;
    Ok(Done {
        written: done.written.len(),
        unchanged: files - done.written.len(),
        deleted: done.deleted.len(),
        refused: update.refused.len(),
    })
}

fn store_of(root: &Path, options: &Options) -> Option<Store> {
    options.cache.then(|| Store::of(root, options)).flatten()
}

fn libraries(n: usize) -> String {
    format!("{n} {}", if n == 1 { "library" } else { "libraries" })
}

fn milliseconds(start: Instant) -> f64 {
    (start.elapsed().as_secs_f64() * 10_000.0).round() / 10.0
}

/// Lists problems on stderr, also in the protocol: a client gets the warnings only
/// when it asks for them.
fn log<'a>(problems: impl Iterator<Item = &'a Problem>) {
    for problem in problems {
        eprintln!("{problem}");
    }
}

/// The resident generator of a package.
pub struct Session {
    root: PathBuf,
    options: Options,
    partial: bool,
    /// `None` until the first request that could read the package.
    generator: Option<Box<Generator>>,
    /// Where the state is left for the next process.
    store: Option<Store>,
    /// Whether the state is other than what was left there.
    is_unsaved: bool,
    /// Outputs that are not on disk yet, because of a refused request or an
    /// error of the file system.
    pending: BTreeMap<PathBuf, Option<Arc<[u8]>>>,
    /// The changes that the generator did not take, because it could not read
    /// the package.
    owed: Changes,
    /// The warnings of the last request that succeeded.
    warnings: Vec<Warnings>,
}

/// What a request says that changed.
#[derive(Debug, PartialEq)]
enum Changes {
    Files(Vec<PathBuf>),
    /// The request does not say: everything is generated again.
    Unknown,
}

impl Changes {
    /// Both changes, the earlier ones first.
    fn and(self, later: Changes) -> Changes {
        match (self, later) {
            (Changes::Files(mut a), Changes::Files(b)) => {
                a.extend(b);
                Changes::Files(a)
            }
            _ => Changes::Unknown,
        }
    }
}

impl Session {
    /// A session for the package at `root`. Nothing is read before the first
    /// request.
    ///
    /// With `partial`, a refused library does not keep the others from being
    /// written; the answers list it in `refused`.
    ///
    /// # Errors
    ///
    /// Returns an error when `root` is not a directory.
    pub fn new(root: &Path, options: Options, partial: bool) -> Result<Self, Box<dyn Error>> {
        let path = paths::canonical(root).map_err(|e| format!("{}: {e}", root.display()))?;
        if !path.is_dir() {
            return Err(format!("{}: not a directory", root.display()).into());
        }
        Ok(Session {
            root: path,
            options,
            partial,
            generator: None,
            store: None,
            is_unsaved: false,
            pending: BTreeMap::new(),
            owed: Changes::Files(Vec::new()),
            warnings: Vec::new(),
        })
    }

    /// Answers the requests of `input` on `output` until an `end` or the end of
    /// `input`. The first line written is the `hello`. A line that is not a
    /// request gets an `error` and the conversation goes on.
    ///
    /// # Errors
    ///
    /// Returns an error when reading or writing the conversation fails.
    pub fn serve(&mut self, input: impl BufRead, output: &mut impl Write) -> io::Result<()> {
        let hello = json!({
            "t": "hello",
            "protocol": PROTOCOL,
            "compiler": env!("CARGO_PKG_VERSION"),
            "input": self.root.to_string_lossy(),
            "output": self.root.to_string_lossy(),
            // `compile` with `"warnings": true` gets them in `compiled`.
            "features": ["warnings"],
        });
        send(output, &hello)?;
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let answer = match Request::read(&line) {
                Ok(Request::End) => {
                    send(output, &json!({"t": "end"}))?;
                    break;
                }
                Ok(Request::Compile {
                    id,
                    changes,
                    warnings,
                }) => {
                    let is_first = self.generator.is_none();
                    send(output, &self.answer(&id, changes, warnings))?;
                    if is_first {
                        // The process may be killed.
                        self.save();
                    }
                    continue;
                }
                Err((id, message)) => json!({"t": "error", "id": id, "message": message}),
            };
            send(output, &answer)?;
        }
        self.save();
        Ok(())
    }

    fn save(&mut self) {
        if let (Some(generator), Some(store), true) =
            (&mut self.generator, &self.store, self.is_unsaved)
        {
            generator.save(store);
            self.is_unsaved = false;
        }
    }

    fn answer(&mut self, id: &Value, changes: Changes, with_warnings: bool) -> Value {
        let start = Instant::now();
        let (done, diagnostics, refused) = match self.compile(changes) {
            Ok((done, refused)) => (Some(done), Vec::new(), refused),
            Err(Failure::Refused(refused)) => {
                let problems = refused.iter().flat_map(|r| &r.problems);
                (None, self.diagnostics(problems), refused)
            }
            Err(Failure::Other(message)) => (None, vec![general_diagnostic(&message)], Vec::new()),
        };
        let success = done.is_some();
        let mut done = done.unwrap_or_default();
        done.written.append(&mut done.copied);
        let sources: Vec<PathBuf> = refused.into_iter().map(|r| r.source).collect();
        let mut answer = json!({
            "t": "compiled",
            "id": id,
            "success": success,
            "diagnostics": diagnostics,
            "changed": self.relative(&done.written),
            "removed": self.relative(&done.deleted),
            "entry": null,
            "refused": self.relative(&sources),
            "ms": milliseconds(start),
        });
        // Only for a client that asked: the others never see the field.
        if with_warnings {
            answer["warnings"] = Value::Array(self.warning_values());
        }
        answer
    }

    /// The warnings of the last request that succeeded, of every library, in
    /// the order of their paths.
    fn warning_values(&self) -> Vec<Value> {
        let mut sources: BTreeMap<PathBuf, String> = BTreeMap::new();
        let mut out = Vec::new();
        for warnings in &self.warnings {
            let library = paths::native(&self.root.join(&warnings.source));
            for p in &warnings.problems {
                let file = paths::native(&self.root.join(&p.path));
                let text = sources
                    .entry(file.clone())
                    .or_insert_with(|| std::fs::read_to_string(&file).unwrap_or_default());
                let mut value = diagnostic(&file, p, text);
                value["library"] = Value::String(library.to_string_lossy().into_owned());
                out.push(value);
            }
        }
        out
    }

    /// Generates what `changes` affects and writes it, with what earlier
    /// requests left.
    fn compile(&mut self, changes: Changes) -> Result<(Written, Vec<Refusal>), Failure> {
        let owed = std::mem::replace(&mut self.owed, Changes::Files(Vec::new()));
        let changes = owed.and(changes);
        let first = self.generator.is_none();
        let result = if let Some(generator) = &mut self.generator {
            match &changes {
                Changes::Files(files) => generator.update(files),
                Changes::Unknown => generator.rebuild(),
            }
        } else {
            self.store = store_of(&self.root, &self.options);
            let started = incremental::start(&self.root, &self.options, self.store.as_ref(), None);
            started.map(|started| match started {
                Start::Generated(generator, update) => {
                    self.generator = Some(generator);
                    update
                }
                Start::Same(_) => Update::default(),
            })
        };
        self.is_unsaved = true;
        let mut update = match result {
            Ok(update) => update,
            Err(e) => {
                self.owed = changes;
                return Err(Failure::Other(e.0));
            }
        };
        if let (Some(generator), Changes::Unknown, false) = (&self.generator, &changes, first) {
            // The generated files may have been edited or deleted too.
            let all = generator.outputs().map(|(p, t)| (p, Some(Arc::from(t))));
            self.pending.extend(all);
        }
        if let Some(generator) = &mut self.generator
            && (update.refused.is_empty() || self.partial)
        {
            generator.restore(&mut update);
        }
        let changed = std::mem::take(&mut update.changes);
        self.pending
            .extend(changed.into_iter().map(|c| (c.path, c.text)));
        if !update.refused.is_empty() {
            if !self.partial {
                return Err(Failure::Refused(update.refused));
            }
            log(update.refused.iter().flat_map(|r| &r.problems));
        }
        let warnings = std::mem::take(&mut update.warnings);
        log(warnings.iter().flat_map(|w| &w.problems));
        let pending = std::mem::take(&mut self.pending);
        let update = Update {
            changes: pending
                .into_iter()
                .map(|(path, text)| Change { path, text })
                .collect(),
            ..update
        };
        match update.write_noting(self.generator.as_deref_mut()) {
            Ok(done) => {
                self.warnings = warnings;
                Ok((done, update.refused))
            }
            Err(e) => {
                let changes = update.changes.into_iter().map(|c| (c.path, c.text));
                self.pending = changes.collect();
                Err(Failure::Other(format!("cannot write the output: {e}")))
            }
        }
    }

    /// The paths as the protocol shows them: relative to the package, with `/`.
    fn relative(&self, paths: &[PathBuf]) -> Vec<String> {
        paths
            .iter()
            .map(|p| {
                let p = p.strip_prefix(&self.root).unwrap_or(p);
                p.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/")
            })
            .collect()
    }

    fn diagnostics<'a>(&self, problems: impl Iterator<Item = &'a Problem>) -> Vec<Value> {
        let mut sources: BTreeMap<PathBuf, String> = BTreeMap::new();
        problems
            .map(|p| {
                let file = paths::native(&self.root.join(&p.path));
                let text = sources
                    .entry(file.clone())
                    .or_insert_with(|| std::fs::read_to_string(&file).unwrap_or_default());
                diagnostic(&file, p, text)
            })
            .collect()
    }
}

/// Why a request has no output.
enum Failure {
    Refused(Vec<Refusal>),
    Other(String),
}

fn send(output: &mut impl Write, message: &Value) -> io::Result<()> {
    // `serde_json` escapes line breaks: the message is one line.
    writeln!(output, "{message}")?;
    output.flush()
}

/// An error that is not in a file.
fn general_diagnostic(message: &str) -> Value {
    json!({
        "severity": "error",
        "file": null,
        "line": null,
        "column": null,
        "code": null,
        "message": message,
        "rendered": format!("Error: {message}"),
    })
}

/// A problem in `file`, whose content is `text`.
fn diagnostic(file: &Path, problem: &Problem, text: &str) -> Value {
    let message = if problem.unsupported {
        format!(
            "{} is not supported by this generator yet.",
            problem.message
        )
    } else {
        problem.message.clone()
    };
    let file = file.to_string_lossy();
    let (line, column) = (problem.line, problem.column);
    // A warning as the stderr says it: `warning NG8113: ...` or `warning: ...`.
    let (severity, kind) = match (problem.is_warning, problem.code) {
        (false, _) => ("error", "Error".to_string()),
        (true, Some(code)) => ("warning", format!("warning {code}")),
        (true, None) => ("warning", "warning".to_string()),
    };
    let mut rendered = format!("{file}:{line}:{column}: {kind}: {message}");
    if let Some(source) = text.lines().nth(line.saturating_sub(1))
        && !source.is_empty()
    {
        let mut units = 0;
        let indent: String = source
            .chars()
            .take_while(|c| {
                units += c.len_utf16();
                units < column
            })
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        rendered.push_str(&format!("\n{source}\n{indent}^"));
    }
    json!({
        "severity": severity,
        "file": file,
        "line": line,
        "column": column,
        "code": problem.code.or(problem.unsupported.then_some("ngx_unsupported")),
        "message": message,
        "rendered": rendered,
    })
}

/// A request of the protocol, read as `dartforge dev --protocol` reads it.
#[derive(Debug, PartialEq)]
enum Request {
    Compile {
        id: Value,
        changes: Changes,
        /// Whether the client wants the warnings (`"warnings": true`).
        warnings: bool,
    },
    End,
}

impl Request {
    /// Reads a line; the error has the request's `id`, when it could be read.
    fn read(line: &str) -> Result<Request, (Value, String)> {
        let v: Value = serde_json::from_str(line)
            .map_err(|e| (Value::Null, format!("not a JSON object: {e}")))?;
        let id = v.get("id").cloned().unwrap_or(Value::Null);
        match v.get("t").and_then(Value::as_str) {
            Some("end") => Ok(Request::End),
            Some("compile") => {
                if !id.is_u64() {
                    let message = "compile needs a non-negative integer \"id\"";
                    return Err((id, message.into()));
                }
                let mut changes = Changes::Unknown;
                for key in ["changed", "removed"] {
                    let Some(list) = v.get(key) else { continue };
                    let files = list.as_array().and_then(|l| {
                        l.iter()
                            .map(|p| p.as_str().map(PathBuf::from))
                            .collect::<Option<Vec<_>>>()
                    });
                    let Some(files) = files else {
                        return Err((id, format!("\"{key}\" must be a list of paths")));
                    };
                    changes = match changes {
                        Changes::Unknown => Changes::Files(files),
                        known => known.and(Changes::Files(files)),
                    };
                }
                let warnings = v.get("warnings") == Some(&Value::Bool(true));
                Ok(Request::Compile {
                    id,
                    changes,
                    warnings,
                })
            }
            Some(t) => Err((id, format!("unknown request \"{t}\""))),
            None => Err((id, "a request needs \"t\"".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        Command::parse(args.iter().map(OsString::from))
    }

    #[test]
    fn the_command_line_is_read_or_refused() {
        let c = parse(&["app", "--partial", "--sass", "--threads", "2"]).unwrap();
        assert_eq!(c.root, Path::new("app"));
        assert!(c.partial && c.options.allow_sass && !c.protocol);
        assert!(c.options.global_styles);
        assert!(
            !parse(&["--no-global-styles"])
                .unwrap()
                .options
                .global_styles
        );
        assert_eq!(c.options.threads, 2);
        let c = parse(&[]).unwrap();
        assert_eq!(c.root, Path::new("."));
        assert!(!c.partial && !c.options.allow_sass);
        for wrong in [
            &["--threads"][..],
            &["--threads", "0"],
            &["--watch"],
            &["a", "b"],
        ] {
            assert!(parse(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn requests_are_read_or_refused_with_their_id() {
        let changes = |line: &str| match Request::read(line) {
            Ok(Request::Compile { changes, .. }) => changes,
            other => panic!("{other:?}"),
        };
        let files = |l: &[&str]| Changes::Files(l.iter().map(PathBuf::from).collect());
        assert_eq!(changes(r#"{"t":"compile","id":1}"#), Changes::Unknown);
        assert_eq!(
            changes(r#"{"t":"compile","id":1,"changed":[]}"#),
            files(&[])
        );
        assert_eq!(
            changes(r#"{"t":"compile","id":1,"changed":["a"],"removed":["b"]}"#),
            files(&["a", "b"])
        );
        assert_eq!(Request::read(r#"{"t":"end"}"#), Ok(Request::End));
        let id = |line: &str| Request::read(line).unwrap_err().0;
        assert_eq!(id("not json"), Value::Null);
        assert_eq!(id(r#"{"id":7}"#), json!(7));
        assert_eq!(id(r#"{"t":"dance","id":7}"#), json!(7));
        assert_eq!(id(r#"{"t":"compile","id":7,"changed":"a"}"#), json!(7));
        assert_eq!(id(r#"{"t":"compile"}"#), Value::Null);
    }

    #[test]
    fn a_problem_is_rendered_with_its_line() {
        let problem = Problem::at("/a.dart", "x\n\t\u{1f600}b", 7, "No.".into(), false);
        let d = diagnostic(Path::new("/a.dart"), &problem, "x\n\t\u{1f600}b");
        assert_eq!(d["rendered"], "/a.dart:2:4: Error: No.\n\t\u{1f600}b\n\t ^");
        assert_eq!((&d["line"], &d["column"]), (&json!(2), &json!(4)));
    }
}

#[cfg(test)]
mod cache_tests;
