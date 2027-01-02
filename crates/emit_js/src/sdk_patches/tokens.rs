//! Where a text of Dart code is in a source that has it with other line breaks:
//! `dart format` writes the SDK 3.14 with one argument per line and a comma after
//! the last one, and the 3.6.2 without them.

use dartforge_frontend::token::{Keyword, Kind, Op, Token};
use std::ops::Range;

/// A place of a text.
#[derive(Debug)]
pub(super) struct Place {
    pub(super) range: Range<usize>,
    /// It may be the one statement after `if (…)`, `else` or a loop, which has no
    /// room for two: what declares a variable there hides it from the next line.
    pub(super) is_body: bool,
}

/// The places of `old` in the code of `text`, compared token by token: the white
/// space and the comments between tokens do not count, nor does the comma that
/// changes nothing before a closing bracket. The inside of a string is not code:
/// it is part of one token. `None` when they cannot be looked for: `old` has no
/// tokens, cuts a string or a list with a last comma, or begins or ends with a
/// comment, which says which place it is; or `text` is not whole.
pub(super) fn places(text: &str, old: &str) -> Option<Vec<Place>> {
    let (source, wanted) = (tokens(text)?, tokens(old)?);
    let ends = (wanted.first().zip(wanted.last())).map(|(a, b)| &old[a.span.start..b.span.end]);
    if ends != Some(old.trim()) {
        return None;
    }
    let same = |a: &Token, b: &Token| {
        a.kind == b.kind && {
            let (a, b) = (
                &text[a.span.start..a.span.end],
                &old[b.span.start..b.span.end],
            );
            a == b || a.contains("\r\n") && a.replace("\r\n", "\n") == b
        }
    };
    let is_body = |i: usize| {
        i > 0
            && match source[i - 1].kind {
                Kind::Keyword(Keyword::Else | Keyword::Do) => true,
                Kind::Op(Op::RParen) => wanted[0].kind != Kind::Op(Op::LBrace),
                _ => false,
            }
    };
    let places = (source.windows(wanted.len()).enumerate())
        .filter(|(_, w)| w.iter().zip(&wanted).all(|(a, b)| same(a, b)))
        .map(|(i, w)| Place {
            range: w[0].span.start..w[w.len() - 1].span.end,
            is_body: is_body(i),
        });
    Some(places.collect())
}

/// Whether the byte `at` of `text` is inside a string, and not in its quotes.
#[cfg(test)]
pub(super) fn is_in_string(text: &str, at: usize) -> bool {
    dartforge_frontend::lexer::lex(text).is_ok_and(|all| {
        all.iter().any(|t| {
            let string = matches!(
                t.kind,
                Kind::Str(_) | Kind::StrBegin(..) | Kind::StrMid(..) | Kind::StrEnd(_)
            );
            string && t.span.start < at && at < t.span.end
        })
    })
}

/// Whether a token may start at the byte `at` of `text`: it is not inside a string
/// nor a comment.
#[cfg(test)]
pub(super) fn is_in_code(text: &str, at: usize) -> bool {
    let start = format!("{} x", &text[..at]);
    let all = dartforge_frontend::lexer::lex(&start).unwrap();
    (all.iter()).any(|t| t.kind == Kind::Ident && t.span.end == start.len())
}

/// The tokens of `text` without the commas that change nothing, or `None` when a
/// string does not end or a comma is before a bracket that `text` does not open,
/// which does not say whether it changes something.
fn tokens(text: &str) -> Option<Vec<Token>> {
    let mut out: Vec<Token> = Vec::new();
    // For each open bracket, whether its last comma changes nothing.
    let mut open: Vec<bool> = Vec::new();
    let mut strings = 0;
    for token in dartforge_frontend::lexer::lex(text).ok()? {
        match token.kind {
            Kind::Eof => break,
            Kind::Str(f) | Kind::StrBegin(f, _) | Kind::StrMid(f, _) | Kind::StrEnd(f)
                if f.unterminated =>
            {
                return None;
            }
            Kind::StrBegin(..) => strings += 1,
            Kind::StrEnd(_) => strings -= 1,
            Kind::Op(Op::LParen) => open.push(is_called(&out, text)),
            Kind::Op(Op::LBracket | Op::LBrace) => open.push(true),
            Kind::Op(Op::RParen | Op::RBracket | Op::RBrace) => {
                let opened = open.pop();
                if (out.last()).is_some_and(|t| t.kind == Kind::Op(Op::Comma)) && opened? {
                    out.pop();
                }
            }
            _ => {}
        }
        out.push(token);
    }
    (strings == 0).then_some(out)
}

/// Whether the parenthesis after `before` surely has arguments or parameters.
/// Any other may be of a record, where `(x,)` is not `(x)`.
fn is_called(before: &[Token], text: &str) -> bool {
    const NOT_CALLED: &[&str] = &[
        "abstract",
        "as",
        "async",
        "augment",
        "await",
        "covariant",
        "external",
        "factory",
        "get",
        "is",
        "late",
        "on",
        "operator",
        "required",
        "set",
        "static",
        "sync",
        "typedef",
        "when",
        "yield",
    ];
    before.last().is_some_and(|t| match t.kind {
        Kind::Ident => !NOT_CALLED.contains(&&text[t.span.start..t.span.end]),
        Kind::Op(Op::Gt) => ends_type_arguments(before),
        _ => false,
    })
}

/// Whether the `>` at the end of `before` closes type arguments, as in `f<int>(`,
/// and is not the operator, as in `a > (1,)`: between it and the `<` after a name
/// there are only names, each `?` ends an argument, and no argument is missing.
fn ends_type_arguments(before: &[Token]) -> bool {
    let mut open = 0;
    let mut next = None;
    for (i, token) in before.iter().enumerate().rev() {
        match token.kind {
            Kind::Op(Op::Gt) => open += 1,
            Kind::Op(Op::Lt) => {
                open -= 1;
                if i == 0 || before[i - 1].kind != Kind::Ident {
                    return false;
                }
                if open == 0 {
                    return true;
                }
            }
            Kind::Op(Op::Comma) if next != Some(Kind::Op(Op::Gt)) => {}
            Kind::Op(Op::Question) if matches!(next, Some(Kind::Op(Op::Comma | Op::Gt))) => {}
            Kind::Ident | Kind::Op(Op::Dot) => {}
            _ => return false,
        }
        next = Some(token.kind);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::places;

    #[track_caller]
    fn found(text: &str, old: &str, expected: &[&str]) {
        let places = places(text, old).unwrap_or_default();
        let places: Vec<&str> = places.into_iter().map(|p| &text[p.range]).collect();
        assert_eq!(places, expected, "{old} in {text}");
    }

    #[test]
    fn line_breaks_comments_and_final_commas_do_not_count() {
        found(
            "  f(\n    a,\n    [b, c,],\n  );\n  g();",
            "f(a, [b, c]);\n",
            &["f(\n    a,\n    [b, c,],\n  );"],
        );
        found("f(a);", "f(\n  a,\n);", &["f(a);"]);
        found("f(a)\r\n  ;", "f(a);", &["f(a)\r\n  ;"]);
        found(
            "if (/* now */ !f()) {} // g();",
            "if (!f()) {\n}",
            &["if (/* now */ !f()) {}"],
        );
        found("// f(a);\ng();", "f(a);", &[]);
    }

    #[test]
    fn what_changes_the_meaning_counts() {
        found("f(a b);", "f(a, b);", &[]);
        found("x = a-- - b;", "a - --b;", &[]);
        found("x = a - -b;", "a--b;", &[]);
        found("x = (a,); y = [(a,)];", "(a)", &[]);
        found("return (a,);", "return (a);", &[]);
        found("x = ([1,],);", "x = ([1]);", &[]);
        found("x = (Map<int, int>(),);", "x = (Map<int, int>());", &[]);
        found("static (int,) f() {}", "static (int) f() {}", &[]);
        found(
            "f([1],); g<int>(1,);",
            "f([1]); g<int>(1);",
            &["f([1],); g<int>(1,);"],
        );
        found("x = a > (1,);", "a > (1)", &[]);
        found("x = a >(1,);", "a >(1)", &[]);
        found("x = b < 1 && a > (1,);", "a > (1)", &[]);
        found("x = i < n ? a > (1,) : b;", "a > (1)", &[]);
        found("if (p case (< n, > (1,))) {}", "(< n, > (1))", &[]);
        found("if (p case [< n, > (1,)]) {}", "> (1)", &[]);
        found(
            "x = g<p.M<int, a?>>(1,);",
            "g<p.M<int, a?>>(1)",
            &["g<p.M<int, a?>>(1,)"],
        );
    }

    #[test]
    fn words_and_strings_are_whole() {
        found("xf(a); f(ab);", "f(a);", &[]);
        found("f('a  b');", "f('a b');", &[]);
        found("g('f(a);'); // f(a);", "f(a);", &[]);
        found("f(r'\\'); g('${h('}' /* ' */)}'); i();", "i();", &["i();"]);
        found("/* /* f(); */ f(); */ f();", "f();", &["f();"]);
        found("f('''a\r\nb''');", "f('''a\nb''');", &["f('''a\r\nb''');"]);
    }

    #[test]
    fn a_text_of_half_a_token_has_no_place() {
        assert!(places("f();", "f('a").is_none());
        assert!(places("f();", "g();").is_some_and(|p| p.is_empty()));
        assert!(places("f(a, b,);", "b,);").is_none());
        found("f(a, b,);", "b);", &["b,);"]);
        found("f('a b');", "b');", &[]);
        found("f('a b');", "'a", &[]);
        found("f('${a}');", "f('${", &[]);
        found("f();", "// f();", &[]);
        found("f();", "// the first\nf();", &[]);
        found("f();", "f(); // the last\n", &[]);
        found("f(a);", "f(/* one */ a);", &["f(a);"]);
        found("f(); 'a", "f();", &[]);
    }

    #[test]
    fn strings_and_comments_are_not_code() {
        use super::{is_in_code, is_in_string};
        let text = "f('a'); /* g */ // h\n/// i\nj('${k}l');";
        let at = |c: &str| text.find(c).unwrap();
        for (c, string, code) in [
            ("f", false, true),
            ("'a", false, true),
            ("a", true, false),
            ("/* g", false, true),
            ("g", false, false),
            ("// h", false, true),
            ("h", false, false),
            ("/// i", false, true),
            ("j", false, true),
            ("k", false, true),
            ("l'", true, false),
        ] {
            assert_eq!(
                (is_in_string(text, at(c)), is_in_code(text, at(c))),
                (string, code),
                "{c}"
            );
        }
    }

    #[test]
    fn the_one_statement_of_an_if_is_told() {
        for (text, is_body) in [
            ("if (a) f(b,);", true),
            ("if (a) {} else f(b,);", true),
            ("do f(b,); while (a);", true),
            ("if (a) { f(b,); }", false),
            ("g(); f(b,);", false),
            ("f(b,);", false),
        ] {
            let places = places(text, "f(b);").unwrap();
            assert_eq!(
                places.iter().map(|p| p.is_body).collect::<Vec<_>>(),
                [is_body],
                "{text}"
            );
        }
        assert!(!places("f(a) { g(b,); }", "{ g(b); }").unwrap()[0].is_body);
    }

    #[test]
    fn every_place_is_given() {
        found("f(a); f(a,);", "f(a);", &["f(a);", "f(a,);"]);
    }
}
