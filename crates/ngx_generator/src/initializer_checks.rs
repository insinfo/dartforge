//! Misuses of the functions that initialize members, such as `input()`.
//!
//! The calls are found in the tokens of the source. One is reported only when
//! nothing in the file can give the name another meaning: a local function or
//! variable called like an initializer silences the check for that name.

use crate::scanner::lexer::{NO_MATCH, Tk, TokenStream, tokenize};
use crate::scanner::{ClassInfo, Constructor};

/// Functions that can only initialize a member of a component or directive.
const INITIALIZERS: [&str; 8] = [
    "input",
    "model",
    "output",
    "outputFromStream",
    "viewChild",
    "viewChildren",
    "contentChild",
    "contentChildren",
];

/// What is wrong and where it starts.
pub struct Misuse {
    pub offset: usize,
    pub message: String,
}

fn is_initializer(name: &str) -> bool {
    INITIALIZERS.contains(&name)
}

/// How many calls of the initializers the text may have, comments included.
fn possible_calls(source: &str) -> usize {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let b = source.as_bytes();
    let is_call = |start: usize, name: &str| {
        let mut rest = &source[start + name.len()..];
        if let Some(r) = rest.strip_prefix('.') {
            let n = r.bytes().take_while(|c| word(*c)).count();
            if n > 0 {
                rest = &r[n..];
            }
        }
        rest.trim_start().starts_with(['<', '('])
    };
    INITIALIZERS
        .iter()
        .map(|name| {
            source
                .match_indices(name)
                .filter(|(i, _)| {
                    let before = i.checked_sub(1).map(|p| b[p]);
                    !before.is_some_and(|c| word(c) || matches!(c, b'.' | b'$'))
                })
                .filter(|(i, _)| is_call(*i, name))
                .count()
        })
        .sum()
}

/// The calls of the initializers that do not initialize a field of a class that
/// `is_directive` accepts. `is_api` tells whether a name is the function of the
/// framework.
pub fn misplaced_calls(
    source: &str,
    classes: &[ClassInfo],
    mut is_api: impl FnMut(&str) -> bool,
    mut is_directive: impl FnMut(&ClassInfo) -> bool,
) -> Vec<Misuse> {
    struct Field {
        start: usize,
        end: usize,
        valid: bool,
    }
    let mut fields = Vec::new();
    for c in classes {
        let mut valid = None;
        for f in &c.fields {
            let Some((callee, ..)) = f.initializer_call() else {
                continue;
            };
            if is_initializer(callee.split('.').next().unwrap_or("")) {
                fields.push(Field {
                    start: f.name_offset,
                    end: f.end,
                    valid: *valid.get_or_insert_with(|| is_directive(c)),
                });
            }
        }
    }
    let calls = possible_calls(source);
    if calls == 0 || calls == fields.len() && fields.iter().all(|f| f.valid) {
        return Vec::new();
    }
    let tokens = tokenize(source);
    let mut shadowed: Vec<&str> = Vec::new();
    let mut found: Vec<(&str, Misuse)> = Vec::new();
    for i in 0..tokens.eof_index {
        let name = tokens.lexeme(i);
        if tokens.kinds[i] != Tk::Identifier
            || !is_initializer(name)
            || i > 0 && matches!(tokens.kinds[i - 1], Tk::Dot | Tk::QuestionDot | Tk::DotDot)
        {
            continue;
        }
        let Some((callee, close)) = call_at(&tokens, i) else {
            // `input: 1` and `{input}` patterns name no function.
            if tokens.kinds[i + 1] != Tk::Colon {
                shadowed.push(name);
            }
            continue;
        };
        if is_declaration(&tokens, i, close) {
            shadowed.push(name);
            continue;
        }
        let (start, end) = (tokens.starts[i] as usize, tokens.ends[close] as usize);
        // The call is the whole initializer: `name = input(...)`.
        let field = fields
            .iter()
            .find(|f| f.start < start && end <= f.end)
            .filter(|f| {
                i > 1 && tokens.kinds[i - 1] == Tk::Eq && tokens.starts[i - 2] as usize == f.start
            });
        if field.is_some_and(|f| f.valid) {
            continue;
        }
        let place = if field.is_some() {
            "used as the initializer of a property on a @Component or @Directive class."
        } else {
            "called in the initializer of a class member."
        };
        let message =
            format!("Unsupported call to the {callee} function. This function can only be {place}");
        found.push((
            name,
            Misuse {
                offset: start,
                message,
            },
        ));
    }
    found
        .into_iter()
        .filter(|(name, _)| !shadowed.contains(name) && is_api(name))
        .map(|(_, m)| m)
        .collect()
}

/// The reads of the required inputs, models and queries of a class in its
/// constructors, which run before the values are set.
pub fn early_reads(
    source: &str,
    c: &ClassInfo,
    mut is_api: impl FnMut(&str) -> bool,
) -> Vec<Misuse> {
    let mut required: Vec<(&str, String)> = Vec::new();
    for f in c.fields.iter().filter(|f| !f.is_static) {
        let Some((callee, ..)) = f.initializer_call() else {
            continue;
        };
        let parts: Vec<&str> = callee.split('.').collect();
        if let [function, kind] = parts[..]
            && kind.starts_with("required")
            && is_initializer(function)
        {
            required.push((&f.name, function.to_string()));
        }
    }
    let mut out = Vec::new();
    if required.is_empty() {
        return out;
    }
    let creates = |k: &&Constructor| !k.is_factory && !k.is_external && !k.redirects;
    for k in c.constructors.iter().filter(creates) {
        let text = &source[k.offset..k.end];
        if !text.ends_with('}') {
            continue;
        }
        let tokens = tokenize(text);
        let Some(close) = tokens
            .eof_index
            .checked_sub(1)
            .filter(|c| tokens.kinds[*c] == Tk::CloseBrace && tokens.matches[*c] != NO_MATCH)
        else {
            continue;
        };
        let body = tokens.matches[close] as usize;
        let parameters = k.parameters.iter().map(|p| p.name.as_str()).collect();
        for (name, offset) in reads(&tokens, body + 1, close, &required, parameters) {
            let Some((_, function)) = required.iter().rfind(|(n, _)| *n == name) else {
                continue;
            };
            if is_api(function) {
                out.push(Misuse {
                    offset: k.offset + offset,
                    message: format!(
                        "`{name}` is a required `{function}` and does not have a value in this context."
                    ),
                });
            }
        }
    }
    out
}

/// The calls `name()` and `this.name()` of the `required` members in the tokens
/// `from..to`, outside function expressions.
fn reads<'a>(
    tokens: &TokenStream<'a>,
    from: usize,
    to: usize,
    required: &[(&str, String)],
    mut shadowed: Vec<&'a str>,
) -> Vec<(&'a str, usize)> {
    let mut found: Vec<(&str, bool, usize)> = Vec::new();
    let mut i = from;
    while i < to {
        let kind = tokens.kinds[i];
        if kind == Tk::OpenParen
            && let Some(end) = closure_end(tokens, i, to)
        {
            i = end;
            continue;
        }
        let name = tokens.lexeme(i);
        if kind == Tk::Identifier && required.iter().any(|(n, _)| *n == name) {
            let previous = tokens.kinds[i - 1];
            let via_this = previous == Tk::Dot && tokens.is_word(i - 2, "this");
            let called =
                tokens.kinds[i + 1] == Tk::OpenParen && tokens.matches[i + 1] as usize == i + 2;
            if via_this || !matches!(previous, Tk::Dot | Tk::DotDot | Tk::QuestionDot) {
                if called {
                    let start = tokens.starts[if via_this { i - 2 } else { i }];
                    found.push((name, via_this, start as usize));
                } else if !via_this
                    && matches!(previous, Tk::Identifier | Tk::Gt)
                    && !is_keyword(tokens, i - 1)
                {
                    // `final a = ...`, `int a`: a local variable.
                    shadowed.push(name);
                }
            }
        }
        i += 1;
    }
    found
        .into_iter()
        .filter(|(name, via_this, _)| *via_this || !shadowed.contains(name))
        .map(|(name, _, start)| (name, start))
        .collect()
}

fn is_keyword(tokens: &TokenStream<'_>, i: usize) -> bool {
    matches!(
        tokens.lexeme(i),
        "return"
            | "await"
            | "throw"
            | "in"
            | "case"
            | "is"
            | "as"
            | "else"
            | "do"
            | "yield"
            | "when"
    )
}

fn is_close(k: Tk) -> bool {
    matches!(k, Tk::CloseParen | Tk::CloseBracket | Tk::CloseBrace)
}

/// The index after the function expression whose parameters start at `open`.
/// `None` when the parentheses are not its parameters.
fn closure_end(tokens: &TokenStream<'_>, open: usize, to: usize) -> Option<usize> {
    let close = tokens.matches[open];
    if close == NO_MATCH {
        return None;
    }
    if open > 0
        && tokens.kinds[open - 1] == Tk::Identifier
        && matches!(
            tokens.lexeme(open - 1),
            "if" | "for" | "while" | "switch" | "catch"
        )
    {
        return None;
    }
    let mut i = close as usize + 1;
    if i < to && (tokens.is_word(i, "async") || tokens.is_word(i, "sync")) {
        i += 1;
        if tokens.kinds[i] == Tk::Star {
            i += 1;
        }
    }
    if i >= to {
        return None;
    }
    if tokens.kinds[i] == Tk::OpenBrace {
        let end = tokens.matches[i];
        return (end != NO_MATCH).then_some(end as usize + 1);
    }
    if tokens.kinds[i] != Tk::Arrow {
        return None;
    }
    i += 1;
    while i < to {
        let kind = tokens.kinds[i];
        if matches!(kind, Tk::Comma | Tk::Semicolon) || is_close(kind) {
            return Some(i);
        }
        if kind.is_open_bracket() {
            if tokens.matches[i] == NO_MATCH {
                return Some(to);
            }
            i = tokens.matches[i] as usize;
        }
        i += 1;
    }
    Some(to)
}

/// The call of the function at `i`: its callee, such as `input.required`, and
/// the index of its closing parenthesis.
fn call_at(tokens: &TokenStream<'_>, i: usize) -> Option<(String, usize)> {
    let mut callee = tokens.lexeme(i).to_string();
    let mut j = i + 1;
    if tokens.kinds[j] == Tk::Dot && tokens.kinds[j + 1] == Tk::Identifier {
        callee = format!("{callee}.{}", tokens.lexeme(j + 1));
        j += 2;
    }
    if tokens.kinds[j] == Tk::Lt {
        let mut depth = 0;
        while j < tokens.eof_index {
            let kind = tokens.kinds[j];
            if kind == Tk::Lt {
                depth += 1;
            } else if kind.gt_count() > 0 {
                depth -= kind.gt_count();
                if depth <= 0 {
                    break;
                }
            } else if kind.is_open_bracket() {
                if tokens.matches[j] == NO_MATCH {
                    return None;
                }
                j = tokens.matches[j] as usize;
            } else if kind == Tk::Semicolon || is_close(kind) {
                return None;
            }
            j += 1;
        }
        j += 1;
    }
    if j >= tokens.eof_index || tokens.kinds[j] != Tk::OpenParen || tokens.matches[j] == NO_MATCH {
        return None;
    }
    Some((callee, tokens.matches[j] as usize))
}

/// Whether the name at `i`, followed by parentheses closed at `close`, declares
/// a function: `void input() {`, `input(x) =>`, `get input`.
fn is_declaration(tokens: &TokenStream<'_>, i: usize, close: usize) -> bool {
    if i > 0 {
        let previous = tokens.kinds[i - 1];
        if previous == Tk::Identifier && !is_keyword(tokens, i - 1)
            || previous == Tk::Question
            || previous.gt_count() > 0 && previous != Tk::GtEq
        {
            return true;
        }
    }
    matches!(tokens.kinds[close + 1], Tk::OpenBrace | Tk::Arrow)
        || tokens.is_word(close + 1, "async")
        || tokens.is_word(close + 1, "sync")
}
