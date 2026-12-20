//! Simplifies `calc()` when minifying (`css_reduce_calc.go` of esbuild).

use super::ast::*;
use super::lexer::T;
use super::parser::Parser;

#[derive(Clone, Debug)]
struct WithOp {
    data: Term,
    op_loc: usize,
}

impl WithOp {
    fn new(data: Term) -> Self {
        WithOp { data, op_loc: 0 }
    }
}

#[derive(Clone, Debug)]
enum Term {
    Sum(Vec<WithOp>),
    Product(Vec<WithOp>),
    Negate(Box<WithOp>),
    Invert(Box<WithOp>),
    Numeric {
        unit: String,
        number: f64,
        loc: usize,
    },
    Value {
        token: Token,
        is_invalid_plus_or_minus: bool,
    },
}

fn operator(kind: T, text: &str, loc: usize, whitespace: u8) -> Token {
    Token::new(kind, text, loc).with_whitespace(whitespace)
}

const AROUND: u8 = WHITESPACE_BEFORE | WHITESPACE_AFTER;

fn paren(children: Vec<Token>, loc: usize) -> Token {
    Token::new(T::OpenParen, "(", loc).with_children(children)
}

impl Term {
    fn to_token(&self, whitespace: u8) -> Option<Token> {
        match self {
            Term::Sum(terms) => {
                let mut tokens = Vec::new();
                let first = &terms[0].data;
                let token = first.to_token(whitespace)?;
                if matches!(first, Term::Product(_)) {
                    tokens.extend(token.children.unwrap_or_default());
                } else {
                    tokens.push(token);
                }
                for term in &terms[1..] {
                    match &term.data {
                        Term::Negate(inner) => {
                            let token = inner.data.to_token(whitespace)?;
                            tokens.push(operator(T::DelimMinus, "-", term.op_loc, AROUND));
                            tokens.push(token);
                            continue;
                        }
                        Term::Numeric { unit, number, loc } if *number < 0.0 => {
                            let positive = Term::Numeric {
                                unit: unit.clone(),
                                number: -number,
                                loc: *loc,
                            };
                            let token = positive.to_token(whitespace)?;
                            tokens.push(operator(T::DelimMinus, "-", term.op_loc, AROUND));
                            tokens.push(token);
                            continue;
                        }
                        _ => {}
                    }
                    tokens.push(operator(T::DelimPlus, "+", term.op_loc, AROUND));
                    let token = term.data.to_token(whitespace)?;
                    if matches!(term.data, Term::Product(_)) {
                        tokens.extend(token.children.unwrap_or_default());
                    } else {
                        tokens.push(token);
                    }
                }
                let loc = tokens[0].loc;
                Some(paren(tokens, loc))
            }
            Term::Product(terms) => {
                let mut tokens = vec![terms[0].data.to_token(whitespace)?];
                for term in &terms[1..] {
                    if let Term::Invert(inner) = &term.data {
                        let token = inner.data.to_token(whitespace)?;
                        tokens.push(operator(T::DelimSlash, "/", term.op_loc, whitespace));
                        tokens.push(token);
                        continue;
                    }
                    let token = term.data.to_token(whitespace)?;
                    tokens.push(operator(T::DelimAsterisk, "*", term.op_loc, whitespace));
                    tokens.push(token);
                }
                let loc = tokens[0].loc;
                Some(paren(tokens, loc))
            }
            Term::Negate(inner) => {
                let token = inner.data.to_token(whitespace)?;
                let children = vec![
                    Token::new(T::Number, "-1", inner.op_loc),
                    // As in esbuild, a slash that reads `*`.
                    operator(T::DelimSlash, "*", inner.op_loc, AROUND),
                    token,
                ];
                Some(paren(children, 0))
            }
            Term::Invert(inner) => {
                let token = inner.data.to_token(whitespace)?;
                let children = vec![
                    Token::new(T::Number, "1", inner.op_loc),
                    operator(T::DelimSlash, "/", inner.op_loc, AROUND),
                    token,
                ];
                Some(paren(children, 0))
            }
            Term::Numeric { unit, number, loc } => {
                let text = float_to_string_for_calc(*number)?;
                Some(match unit.as_str() {
                    "" => Token::new(T::Number, text, *loc),
                    "%" => Token::new(T::Percentage, format!("{text}%"), *loc),
                    _ => {
                        let mut token = Token::new(T::Dimension, format!("{text}{unit}"), *loc);
                        token.unit_offset = text.len();
                        token
                    }
                })
            }
            Term::Value { token, .. } => Some(token.clone().with_whitespace(0)),
        }
    }

    fn simplified(self) -> Term {
        match self {
            Term::Sum(terms) => {
                let mut flat = Vec::with_capacity(terms.len());
                for mut term in terms {
                    term.data = term.data.simplified();
                    match term.data {
                        Term::Sum(inner) => flat.extend(inner),
                        _ => flat.push(term),
                    }
                }
                let mut i = 0;
                while i < flat.len() {
                    if let Term::Numeric { unit, .. } = &flat[i].data {
                        let unit = unit.clone();
                        let mut kept = flat[..=i].to_vec();
                        for term in flat.drain(i + 1..) {
                            match &term.data {
                                Term::Numeric {
                                    unit: other,
                                    number,
                                    ..
                                } if equal_fold(other, &unit) => {
                                    if let Term::Numeric { number: total, .. } = &mut kept[i].data {
                                        *total += number;
                                    }
                                }
                                _ => kept.push(term),
                            }
                        }
                        flat = kept;
                    }
                    i += 1;
                }
                if flat.len() == 1 {
                    return flat.remove(0).data;
                }
                Term::Sum(flat)
            }
            Term::Product(terms) => {
                let mut flat = Vec::with_capacity(terms.len());
                for mut term in terms {
                    term.data = term.data.simplified();
                    match term.data {
                        Term::Product(inner) => flat.extend(inner),
                        _ => flat.push(term),
                    }
                }
                // The numbers without units multiply.
                if let Some(i) = flat
                    .iter()
                    .position(|t| matches!(&t.data, Term::Numeric { unit, .. } if unit.is_empty()))
                {
                    let mut kept = flat[..=i].to_vec();
                    for term in flat.drain(i + 1..) {
                        match &term.data {
                            Term::Numeric { unit, number, .. } if unit.is_empty() => {
                                if let Term::Numeric { number: total, .. } = &mut kept[i].data {
                                    *total *= number;
                                }
                            }
                            _ => kept.push(term),
                        }
                    }
                    flat = kept;
                }
                if flat.len() == 2
                    && let (
                        Term::Numeric {
                            unit: unit_a,
                            number: a,
                            ..
                        },
                        Term::Numeric {
                            unit: unit_b,
                            number: b,
                            ..
                        },
                    ) = (&flat[0].data, &flat[1].data)
                {
                    let (a, b) = (*a, *b);
                    if unit_a.is_empty() {
                        let mut second = flat.remove(1).data;
                        if let Term::Numeric { number, .. } = &mut second {
                            *number *= a;
                        }
                        return second;
                    }
                    if unit_b.is_empty() {
                        let mut first = flat.remove(0).data;
                        if let Term::Numeric { number, .. } = &mut first {
                            *number *= b;
                        }
                        return first;
                    }
                }
                // Dividing by a number may be shorter than multiplying.
                for term in flat.iter_mut().skip(1) {
                    let op_loc = term.op_loc;
                    if let Term::Numeric { number, .. } = &mut term.data {
                        let reciprocal = 1.0 / *number;
                        if let Some(multiply) = float_to_string_for_calc(*number)
                            && let Some(divide) = float_to_string_for_calc(reciprocal)
                            && divide.len() < multiply.len()
                        {
                            *number = reciprocal;
                            let numeric = std::mem::replace(&mut term.data, Term::Sum(Vec::new()));
                            term.data = Term::Invert(Box::new(WithOp {
                                data: numeric,
                                op_loc,
                            }));
                        }
                    }
                }
                if flat.len() == 1 {
                    return flat.remove(0).data;
                }
                Term::Product(flat)
            }
            Term::Negate(mut inner) => {
                inner.data = inner.data.simplified();
                match inner.data {
                    Term::Numeric { unit, number, loc } => Term::Numeric {
                        unit,
                        number: -number,
                        loc,
                    },
                    Term::Negate(inside) => inside.data,
                    data => Term::Negate(Box::new(WithOp {
                        data,
                        op_loc: inner.op_loc,
                    })),
                }
            }
            Term::Invert(mut inner) => {
                inner.data = inner.data.simplified();
                match inner.data {
                    Term::Numeric { unit, number, loc } if unit.is_empty() => Term::Numeric {
                        unit,
                        number: 1.0 / number,
                        loc,
                    },
                    Term::Invert(inside) => inside.data,
                    data => Term::Invert(Box::new(WithOp {
                        data,
                        op_loc: inner.op_loc,
                    })),
                }
            }
            term => term,
        }
    }
}

/// A number with at most 5 decimals, which must be the same number.
fn float_to_string_for_calc(a: f64) -> Option<String> {
    if a.is_nan() || a.is_infinite() {
        return None;
    }
    let mut text = format!("{a:.5}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if let Some(rest) = text.strip_prefix("0.") {
        text = format!(".{rest}");
    } else if let Some(rest) = text.strip_prefix("-0.") {
        text = format!("-.{rest}");
    }
    (parse_float(&text)? == a).then_some(text)
}

fn parse_term(tokens: &[Token]) -> Option<Term> {
    let mut terms: Vec<WithOp> = Vec::with_capacity(tokens.len());
    for (i, token) in tokens.iter().enumerate() {
        let numeric = |unit: &str, value: &str| match parse_float(value) {
            Some(number) => Term::Numeric {
                unit: unit.to_string(),
                number,
                loc: token.loc,
            },
            None => Term::Value {
                token: token.clone(),
                is_invalid_plus_or_minus: false,
            },
        };
        let term = match token.kind {
            T::Function if equal_fold(&token.text, "var") => return None,
            T::OpenParen => parse_term(token.children.as_deref().unwrap_or_default())?,
            T::Function if equal_fold(&token.text, "calc") => {
                parse_term(token.children.as_deref().unwrap_or_default())?
            }
            T::Number => numeric("", &token.text),
            T::Percentage => numeric("%", token.percentage()),
            T::Dimension => numeric(token.dimension_unit(), token.dimension_value()),
            T::Ident if equal_fold(&token.text, "Infinity") => Term::Numeric {
                unit: String::new(),
                number: f64::INFINITY,
                loc: token.loc,
            },
            T::Ident if equal_fold(&token.text, "-Infinity") => Term::Numeric {
                unit: String::new(),
                number: f64::NEG_INFINITY,
                loc: token.loc,
            },
            T::Ident if equal_fold(&token.text, "NaN") => Term::Numeric {
                unit: String::new(),
                number: f64::NAN,
                loc: token.loc,
            },
            _ => {
                let is_sign = matches!(token.kind, T::DelimPlus | T::DelimMinus);
                let invalid = i > 0
                    && i + 1 < tokens.len()
                    && is_sign
                    && (token.whitespace & WHITESPACE_BEFORE == 0
                        && tokens[i - 1].whitespace & WHITESPACE_AFTER == 0
                        || token.whitespace & WHITESPACE_AFTER == 0
                            && tokens[i + 1].whitespace & WHITESPACE_BEFORE == 0);
                Term::Value {
                    token: token.clone(),
                    is_invalid_plus_or_minus: invalid,
                }
            }
        };
        terms.push(WithOp::new(term));
    }
    let is_op = |term: &WithOp, kinds: [T; 2], check_valid: bool| match &term.data {
        Term::Value {
            token,
            is_invalid_plus_or_minus,
        } => kinds.contains(&token.kind) && !(check_valid && *is_invalid_plus_or_minus),
        _ => false,
    };
    // Products, then sums.
    for (kinds, check_valid) in [
        ([T::DelimAsterisk, T::DelimSlash], false),
        ([T::DelimPlus, T::DelimMinus], true),
    ] {
        let mut first = 1;
        while first + 1 < terms.len() {
            if !is_op(&terms[first], kinds, check_valid) {
                first += 1;
                continue;
            }
            let mut last = first;
            while last + 3 < terms.len() && is_op(&terms[last + 2], kinds, check_valid) {
                last += 2;
            }
            let count = (last - first) / 2 + 2;
            let mut list = Vec::with_capacity(count);
            for i in 0..count {
                let mut term = terms[first + i * 2 - 1].clone();
                if i > 0 {
                    let Term::Value { token: op, .. } = &terms[first + i * 2 - 2].data else {
                        continue;
                    };
                    term.op_loc = op.loc;
                    let wraps = op.kind == kinds[1];
                    if wraps {
                        let inner = Box::new(term.clone());
                        term.data = if kinds[1] == T::DelimSlash {
                            Term::Invert(inner)
                        } else {
                            Term::Negate(inner)
                        };
                    }
                }
                list.push(term);
            }
            terms[first - 1].data = if kinds[1] == T::DelimSlash {
                Term::Product(list)
            } else {
                Term::Sum(list)
            };
            terms.drain(first..last + 2);
        }
    }
    if terms.len() == 1 {
        return Some(terms.remove(0).data);
    }
    None
}

impl Parser<'_> {
    /// `calc()` written in a shorter way, when it can be.
    pub fn try_to_reduce_calc(&self, token: Token) -> Token {
        let Some(term) = parse_term(token.children.as_deref().unwrap_or_default()) else {
            return token;
        };
        let whitespace = if self.minify_whitespace { 0 } else { AROUND };
        let Some(mut result) = term.simplified().to_token(whitespace) else {
            return token;
        };
        if result.kind == T::OpenParen {
            result.kind = T::Function;
            result.text = "calc".to_string();
        }
        result.loc = token.loc;
        result.whitespace = AROUND;
        result
    }
}
