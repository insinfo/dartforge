//! `dfdev/1`: the resident compiler driven by another process.
//!
//! A development server that already watches the files (and knows when a batch
//! of changes is complete) asks for each compilation instead of letting the
//! session poll. One JSON object per line on stdin and stdout, with the
//! conventions of `dfexec/1` (`docs/BUILD-PROTOCOLO.md`): `"t"` is the type of
//! the message and `"id"` the number the requester chose. stderr is a free log.
//! The contract is in `docs/DEV-PROTOCOLO.md`.
//!
//! ```text
//! ← {"t":"hello","protocol":"dfdev/1",…}
//! → {"t":"compile","id":1}
//! ← {"t":"compiled","id":1,"success":true,"diagnostics":[],"changed":["main.js"],…}
//! → {"t":"compile","id":2,"changed":["/app/lib/a.dart"],"removed":[]}
//! ← {"t":"compiled","id":2,"success":false,"diagnostics":[{…}],"changed":[],…}
//! → {"t":"end"}
//! ← {"t":"end"}
//! ```

use crate::Session;
use dartforge_emit_js::rejection::CompileError;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::PathBuf;

/// Name and version of the protocol, in the `hello`.
pub const PROTOCOL: &str = "dfdev/1";

/// Answers the requests of `input` on `output` until an `end` or the end of
/// `input` (the requester left). The first line written is the `hello`; nothing
/// is compiled before the first `compile`.
///
/// A line that is not a request gets an `error` and the conversation goes on.
///
/// # Errors
/// When reading or writing fails.
pub fn serve(
    session: &mut Session,
    input: impl BufRead,
    output: &mut impl Write,
) -> std::io::Result<()> {
    let hello = json!({
        "t": "hello",
        "protocol": PROTOCOL,
        "compiler": env!("CARGO_PKG_VERSION"),
        "input": session.input().to_string_lossy(),
        "output": session.output().to_string_lossy(),
        // No optional feature: a `"warnings": true` in `compile` is ignored.
        "features": [],
    });
    send(output, &hello)?;
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let answer = match Request::read(&line) {
            Ok(Request::End) => return send(output, &json!({"t": "end"})),
            Ok(Request::Compile { id, changed }) => compile(session, &id, changed),
            Err((id, message)) => json!({"t": "error", "id": id, "message": message}),
        };
        send(output, &answer)?;
        session.settle();
    }
    Ok(())
}

fn send(output: &mut impl Write, message: &Value) -> std::io::Result<()> {
    // `serde_json` escapes line breaks: the message is one line.
    writeln!(output, "{message}")?;
    output.flush()
}

/// What the requester asks for.
#[derive(Debug, PartialEq)]
enum Request {
    /// `changed`: the files of `changed` and `removed`; `None` when the request
    /// has neither and the session looks for the changes itself.
    Compile {
        id: Value,
        changed: Option<Vec<PathBuf>>,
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
                let mut changed: Option<Vec<PathBuf>> = None;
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
                    changed.get_or_insert_default().extend(files);
                }
                Ok(Request::Compile { id, changed })
            }
            Some(t) => Err((id, format!("unknown request \"{t}\""))),
            None => Err((id, "a request needs \"t\"".into())),
        }
    }
}

fn compile(session: &mut Session, id: &Value, changed: Option<Vec<PathBuf>>) -> Value {
    let start = std::time::Instant::now();
    let changed = changed.unwrap_or_else(|| session.changes());
    for p in &changed {
        session.file_changed(p);
    }
    let result = session.compile();
    let ms = (start.elapsed().as_secs_f64() * 10_000.0).round() / 10.0;
    match result {
        Ok(report) => json!({
            "t": "compiled",
            "id": id,
            "success": true,
            "diagnostics": [],
            "changed": report.changed_modules,
            "removed": report.removed_modules,
            "entry": "main.mjs",
            "ms": ms,
        }),
        Err(failure) => json!({
            "t": "compiled",
            "id": id,
            "success": false,
            "diagnostics": failure.errors.iter().map(diagnostic).collect::<Vec<_>>(),
            "changed": [],
            "removed": [],
            "entry": "main.mjs",
            "ms": ms,
        }),
    }
}

/// An error as the protocol shows it; `rendered` is the CFE's text.
fn diagnostic(e: &CompileError) -> Value {
    let placed = !e.file.is_empty();
    json!({
        "severity": "error",
        "file": placed.then_some(&e.file),
        "line": placed.then_some(e.line),
        "column": placed.then_some(e.column),
        "code": e.code,
        "message": e.message,
        "rendered": e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_read_or_refused_with_their_id() {
        let compile = |line: &str| match Request::read(line) {
            Ok(Request::Compile { changed, .. }) => changed,
            other => panic!("{other:?}"),
        };
        assert_eq!(compile(r#"{"t":"compile","id":1}"#), None);
        assert_eq!(
            compile(r#"{"t":"compile","id":1,"changed":[]}"#),
            Some(vec![])
        );
        assert_eq!(
            compile(r#"{"t":"compile","id":1,"changed":["a"],"removed":["b"]}"#),
            Some(vec![PathBuf::from("a"), PathBuf::from("b")])
        );
        // A client that asks for warnings gets the answer of the others.
        assert_eq!(compile(r#"{"t":"compile","id":1,"warnings":true}"#), None);
        assert_eq!(Request::read(r#"{"t":"end"}"#), Ok(Request::End));
        let id = |line: &str| Request::read(line).unwrap_err().0;
        assert_eq!(id("not json"), Value::Null);
        assert_eq!(id(r#"{"id":7}"#), json!(7));
        assert_eq!(id(r#"{"t":"dance","id":7}"#), json!(7));
        assert_eq!(id(r#"{"t":"compile","id":7,"changed":"a"}"#), json!(7));
        assert_eq!(id(r#"{"t":"compile"}"#), Value::Null);
    }
}
