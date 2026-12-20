//! Evaluates the constants that annotations name: strings and lists of strings
//! (Angular's partial evaluator, for what its metadata needs).

use std::sync::Arc;

use crate::program::{DeclarationKind, Library, Program};
use crate::scanner::lexer::{NO_MATCH, tokenize};
use crate::scanner::{ConstExpr, ExprKind, Variable, scan_dart_library};

/// More steps than this are a cycle, which Dart reports.
const MAX_DEPTH: usize = 20;

/// An element of a constant list.
#[derive(Clone)]
pub(crate) struct ListElement {
    /// The file that writes the element.
    pub unit: Arc<Library>,
    pub expr: ConstExpr,
    /// Where the expression of the annotation that gives the element is.
    pub at: (usize, usize),
    /// Whether the annotation itself writes the element.
    pub in_place: bool,
}

/// The string that `e`, source of `lib`, evaluates to: literals, references to
/// constants and static fields, their interpolation and concatenation.
pub(crate) fn constant_string(
    program: &Program,
    lib: &Arc<Library>,
    e: &ConstExpr,
) -> Option<String> {
    string_of(program, lib, &lib.source, e, 0)
}

/// [`constant_string`] of an expression whose offsets are in `text`, with the
/// names of `lib`.
fn string_of(
    program: &Program,
    lib: &Arc<Library>,
    text: &str,
    e: &ConstExpr,
    depth: usize,
) -> Option<String> {
    if depth > MAX_DEPTH {
        return None;
    }
    match &e.kind {
        ExprKind::Str {
            value,
            interpolated,
            parts,
        } => {
            if !interpolated {
                return Some(value.clone());
            }
            let mut out = String::new();
            for part in parts {
                if part.is_expression {
                    out.push_str(&source_string(program, lib, &part.value, depth)?);
                } else {
                    out.push_str(&part.value);
                }
            }
            Some(out)
        }
        ExprKind::Raw => source_string(program, lib, text.get(e.offset..e.end)?, depth),
        _ => match constant_reference(program, lib, e)? {
            (unit, Value::Expression(value)) => {
                string_of(program, &unit, &unit.source, &value, depth + 1)
            }
            (unit, Value::Source(start, end)) if depth < MAX_DEPTH => {
                source_string(program, &unit, unit.source.get(start..end)?, depth + 1)
            }
            _ => None,
        },
    }
}

/// [`string_of`] the source text `source`: an expression, or several joined by
/// `+`.
fn source_string(
    program: &Program,
    lib: &Arc<Library>,
    source: &str,
    depth: usize,
) -> Option<String> {
    if depth > MAX_DEPTH {
        return None;
    }
    let text = format!("const x = [{}];", crate::names::trim(source));
    let scanned = scan_dart_library(&text);
    if let Some([e]) = scanned
        .variables
        .first()
        .and_then(|v| v.initializer.as_ref()?.as_list())
        && !matches!(e.kind, ExprKind::Raw)
    {
        return string_of(program, lib, &text, e, depth + 1);
    }
    let tokens = tokenize(source);
    let mut out = String::new();
    let (mut start, mut operands, mut i) = (0, 0, 0);
    while i <= tokens.eof_index {
        let is_end = i == tokens.eof_index;
        if !is_end && tokens.kinds[i].is_open_bracket() {
            if tokens.matches[i] == NO_MATCH {
                return None;
            }
            i = tokens.matches[i] as usize + 1;
            continue;
        }
        if !is_end && tokens.lexeme(i) != "+" {
            i += 1;
            continue;
        }
        if is_end && operands == 0 {
            return None;
        }
        let end = if is_end {
            source.len()
        } else {
            tokens.starts[i] as usize
        };
        out.push_str(&source_string(
            program,
            lib,
            source.get(start..end)?,
            depth + 1,
        )?);
        operands += 1;
        if !is_end {
            start = tokens.ends[i] as usize;
        }
        i += 1;
    }
    Some(out)
}

/// The value of a constant.
enum Value {
    Expression(ConstExpr),
    /// Where the source of a value is that the scanner does not evaluate.
    Source(usize, usize),
}

fn value_of(unit: Arc<Library>, v: &Variable) -> Option<(Arc<Library>, Value)> {
    let value = match &v.initializer {
        Some(e) => Value::Expression(e.clone()),
        None => {
            let (start, end) = v.initializer_range?;
            Value::Source(start, end)
        }
    };
    Some((unit, value))
}

/// The names of `a.b.c`. Empty for another expression.
fn dotted_names(e: &ConstExpr) -> Vec<&str> {
    match &e.kind {
        ExprKind::Identifier { prefix, name } => prefix
            .iter()
            .map(String::as_str)
            .chain([name.as_str()])
            .collect(),
        ExprKind::PropertyAccess { target, name } => {
            let mut names = dotted_names(target);
            if !names.is_empty() {
                names.push(name);
            }
            names
        }
        _ => Vec::new(),
    }
}

/// The value of the constant that `e` names, with the file that writes it: a
/// top-level variable (`x`, `p.x`) or a static field (`C.x`, `p.C.x`).
fn constant_reference(
    program: &Program,
    lib: &Arc<Library>,
    e: &ConstExpr,
) -> Option<(Arc<Library>, Value)> {
    let names = dotted_names(e);
    let first = *names.first()?;
    let resolve = |name: &str, prefix: Option<&str>| program.resolve(lib, name, prefix).ok()?;
    let (declaration, next) = match resolve(first, None) {
        Some(d) => (d, 1),
        None => (resolve(names.get(1)?, Some(first))?, 2),
    };
    if next == names.len() && declaration.kind == DeclarationKind::Variable {
        let library = &declaration.library;
        let units = std::iter::once(Arc::clone(library)).chain(program.parts_of(library));
        for unit in units {
            let variable = unit.info.variables.iter();
            if let Some(v) = variable
                .into_iter()
                .find(|v| v.name == declaration.name && v.is_const)
            {
                return value_of(Arc::clone(&unit), v);
            }
        }
    } else if next + 1 == names.len()
        && let Some(class) = &declaration.class
    {
        let name = names[next];
        let mut fields = class.info().fields.iter();
        return value_of(
            Arc::clone(&class.unit),
            fields.find(|f| f.name == name && f.is_const)?,
        );
    }
    None
}

/// The elements of the constant list `e`, source of `lib`: those of the literal
/// or of the constant it names, and of the lists spread in it. `None` when `e`
/// is no such list.
pub(crate) fn list_elements(
    program: &Program,
    lib: &Arc<Library>,
    e: &ConstExpr,
) -> Option<Vec<ListElement>> {
    elements_of(program, lib, e, 0)
}

fn elements_of(
    program: &Program,
    lib: &Arc<Library>,
    e: &ConstExpr,
    depth: usize,
) -> Option<Vec<ListElement>> {
    if depth > MAX_DEPTH {
        return None;
    }
    let Some(list) = e.as_list() else {
        let (unit, Value::Expression(value)) = constant_reference(program, lib, e)? else {
            return None;
        };
        let mut elements = elements_of(program, &unit, &value, depth + 1)?;
        for el in &mut elements {
            el.at = (e.offset, e.end);
            el.in_place = false;
        }
        return Some(elements);
    };
    let mut out = Vec::new();
    for el in list {
        let spread = match &el.kind {
            ExprKind::Spread(x) => elements_of(program, lib, x, depth + 1),
            _ => None,
        };
        match spread {
            None => out.push(ListElement {
                unit: Arc::clone(lib),
                expr: el.clone(),
                at: (el.offset, el.end),
                in_place: true,
            }),
            Some(elements) => out.extend(elements.into_iter().map(|x| {
                if Arc::ptr_eq(&x.unit, lib) {
                    return x;
                }
                ListElement {
                    at: (el.offset, el.end),
                    in_place: false,
                    ..x
                }
            })),
        }
    }
    Some(out)
}
