//! The errors of an integer literal in each place where it can be, for the
//! native and the web targets, against `integer_literals.txt`.

use super::errors;
use dartforge_elements::sdk::SdkLayout;
use dartforge_emit_js::rejection::CompileError;

/// An error of the official compilers: `p3 1+1 The integer literal …`.
struct Expected {
    /// 1-based line of the program.
    line: usize,
    /// The column of an error on the literal itself.
    column: Option<usize>,
    message: String,
    /// The literal is `(1)`.
    in_parentheses: bool,
}

impl Expected {
    fn read(row: &str, program: &str, literal: &str) -> Self {
        let (place, rest) = row.split_once(' ').unwrap();
        let (at, message) = rest.split_once(' ').unwrap();
        let (index, text) = (program.lines().enumerate())
            .find(|(_, l)| l.contains(&format!("void {place}()")))
            .unwrap();
        let column = (!at.starts_with('c')).then(|| {
            let (nth, inside) = at.split_once('+').unwrap_or((at, "0"));
            let nth = nth.parse::<usize>().unwrap() - 1;
            let start = text.match_indices("LITERAL").nth(nth).unwrap().0;
            let before = start - nth * "LITERAL".len() + nth * literal.len();
            before + inside.parse::<usize>().unwrap() + 1
        });
        let digits = literal.trim_start_matches(['-', '(']).trim_end_matches(')');
        Expected {
            line: index + 1,
            column,
            message: message.replace("LITERAL", digits),
            in_parentheses: literal.starts_with('('),
        }
    }

    /// Whether `e` is this error. The texts are the analyzer's in the errors of
    /// arguments, elements and returns, and so is the place of the error of an
    /// expression in parentheses: at them, and not inside.
    fn is(&self, e: &CompileError) -> bool {
        self.line == e.line
            && (self.column)
                .is_none_or(|c| c == e.column || self.in_parentheses && c == e.column + 1)
            && match e.code {
                Some("invalid_assignment") => e.message.starts_with(&self.message),
                _ if self.message.starts_with("The integer literal") => {
                    e.message.starts_with(&self.message)
                }
                _ => true,
            }
    }
}

fn check() {
    let (program, cases) = include_str!("integer_literals.txt")
        .split_once("\n=== ")
        .unwrap();
    let program = program.split_once("\n\n").unwrap().1;
    let tmp = tempfile::tempdir().unwrap();
    let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
    let sdk_lib = SdkLayout::discover().expect("an SDK");
    let mut wrong = Vec::new();
    let mut literals = 0;
    for target in ["vm", "web"] {
        let mut files = Vec::new();
        let mut expected = Vec::new();
        for case in cases.split("\n=== ") {
            let (title, rows) = case.split_once('\n').unwrap_or((case, ""));
            let (of, same) = title.split_once(' ').unwrap();
            if of != target {
                continue;
            }
            for literal in same.split(" | ") {
                let file = dir.join(format!("{target}_{}.dart", files.len()));
                std::fs::write(&file, program.replace("LITERAL", literal)).unwrap();
                files.push(file);
                let rows = rows.lines().filter(|l| !l.is_empty());
                let rows: Vec<_> = rows
                    .map(|row| Expected::read(row, program, literal))
                    .collect();
                expected.push((literal, rows));
            }
        }
        literals += files.len();
        let mut found = errors(&files, &sdk_lib, target == "web");
        for (file, (literal, rows)) in files.iter().zip(&expected) {
            let (mut ours, others): (Vec<_>, Vec<_>) =
                (found.into_iter()).partition(|e| *e.file == *file.to_string_lossy());
            found = others;
            let text = |line: usize| program.lines().nth(line - 1).unwrap_or("").trim();
            for row in rows {
                match ours.iter().position(|e| row.is(e)) {
                    Some(i) => {
                        ours.remove(i);
                    }
                    None => wrong.push(format!(
                        "{target} {literal}: missing at {:?}: {}\n  {}",
                        row.column,
                        row.message,
                        text(row.line)
                    )),
                }
            }
            for e in ours {
                wrong.push(format!(
                    "{target} {literal}: only ours at {}: {}\n  {}",
                    e.column,
                    e.message,
                    text(e.line)
                ));
            }
        }
        assert!(found.is_empty(), "errors outside the cases: {found:#?}");
    }
    assert!(literals >= 38, "only {literals} literals");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_integer_literal_is_a_double_only_when_it_is_exact() {
    // The inference of the batch recurses more than a test thread's stack holds.
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(check)
        .unwrap()
        .join()
        .unwrap();
}
