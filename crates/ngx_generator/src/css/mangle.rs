//! The shorter forms of declarations that the minifier writes
//! (`css_decls_box.go`, `css_decls_border_radius.go`, `css_decls_box_shadow.go`,
//! `css_decls_font*.go` and `css_decls_transform.go` of esbuild).

use super::ast::*;
use super::color::{WouldClip, looks_like_color};
use super::decl_table::D;
use super::lexer::{T, is_name_continue, would_start_identifier_without_escapes};
use super::parser::{Parser, shift_dot};

/// Where a rule that the minifier took away was (`_removedRule`).
pub(crate) const REMOVED: usize = usize::MAX - 1;

pub(crate) fn removed() -> Rule {
    Rule::new(REMOVED, R::Comment(String::new()))
}

pub(crate) fn is_removed(rule: &Rule) -> bool {
    rule.loc == REMOVED
}

/// The place of a rule; 0 for one that was taken away, as in esbuild.
fn loc_of(rule: &Rule) -> usize {
    if is_removed(rule) { 0 } else { rule.loc }
}

pub(crate) fn is_zero(t: &Token) -> bool {
    t.kind == T::Number && t.text == "0"
}

pub(crate) fn is_one(t: &Token) -> bool {
    t.kind == T::Number && t.text == "1"
}

fn is_angle(t: &Token) -> bool {
    t.kind == T::Dimension
        && matches!(
            t.dimension_unit().to_lowercase().as_str(),
            "deg" | "grad" | "rad" | "turn"
        )
}

/// `0px` as `0`.
pub(crate) fn length_to_zero(t: &Token) -> Option<Token> {
    (t.kind == T::Dimension && t.dimension_value() == "0").then(|| Token {
        kind: T::Number,
        text: "0".to_string(),
        unit_offset: 0,
        ..t.clone()
    })
}

fn length_or_percentage_to_zero(t: &Token) -> Option<Token> {
    if t.kind == T::Percentage && t.percentage() == "0" {
        return Some(Token {
            kind: T::Number,
            text: "0".to_string(),
            ..t.clone()
        });
    }
    length_to_zero(t)
}

fn or_same(t: &Token, f: impl Fn(&Token) -> Option<Token>) -> Token {
    f(t).unwrap_or_else(|| t.clone())
}

/// `50%` as `.5`, when it is shorter.
fn percent_to_number_if_shorter(t: &Token) -> Token {
    if t.kind == T::Percentage
        && let Some(shifted) = shift_dot(t.percentage(), -2)
        && shifted.len() < t.text.len()
    {
        return Token {
            kind: T::Number,
            text: shifted,
            ..t.clone()
        };
    }
    t.clone()
}

fn are_comma_separated(tokens: &[Token]) -> bool {
    tokens.len() % 2 == 1 && tokens.iter().skip(1).step_by(2).all(|t| t.kind == T::Comma)
}

/// The four sides of 1 to 4 values (`expandTokenQuad`): numbers, or the word
/// `allowed`.
pub(crate) fn expand_token_quad(tokens: &[Token], allowed: &str) -> Option<[Token; 4]> {
    let is_ok = |t: &Token| {
        t.kind.is_numeric() || t.kind == T::Ident && !allowed.is_empty() && t.text == allowed
    };
    if !(1..=4).contains(&tokens.len()) || !tokens.iter().all(is_ok) {
        return None;
    }
    let r0 = tokens[0].clone();
    let r1 = tokens.get(1).cloned().unwrap_or_else(|| r0.clone());
    let r2 = tokens.get(2).cloned().unwrap_or_else(|| r0.clone());
    let r3 = tokens.get(3).cloned().unwrap_or_else(|| r1.clone());
    Some([r0, r1, r2, r3])
}

/// The shortest of the four sides (`compactTokenQuad`).
fn compact_token_quad(quad: [&Token; 4], minify_whitespace: bool) -> Vec<Token> {
    let [a, b, c, d] = quad;
    let n = if d.equal_ignoring_whitespace(b) {
        if c.equal_ignoring_whitespace(a) {
            if b.equal_ignoring_whitespace(a) { 1 } else { 2 }
        } else {
            3
        }
    } else {
        4
    };
    let mut tokens: Vec<Token> = [a, b, c, d][..n].iter().map(|t| (*t).clone()).collect();
    let len = tokens.len();
    for (i, t) in tokens.iter_mut().enumerate() {
        let mut whitespace = 0;
        if !minify_whitespace || i > 0 {
            whitespace |= WHITESPACE_BEFORE;
        }
        if i + 1 < len {
            whitespace |= WHITESPACE_AFTER;
        }
        t.whitespace = whitespace;
    }
    tokens
}

#[derive(Clone, Copy, PartialEq)]
enum Safety {
    Safe,
    UnsafeSingle,
    UnsafeMixed,
}

/// Whether the values have units that all browsers know
/// (`UnitSafetyTracker`): only rules with the same safety are joined.
#[derive(Clone, PartialEq)]
struct UnitSafety {
    unit: String,
    status: Safety,
}

impl UnitSafety {
    fn new() -> Self {
        UnitSafety {
            unit: String::new(),
            status: Safety::Safe,
        }
    }

    fn is_safe_with(&self, b: &UnitSafety) -> bool {
        self.status == b.status
            && self.status != Safety::UnsafeMixed
            && (self.status != Safety::UnsafeSingle || self.unit == b.unit)
    }

    fn include_unit_of(&mut self, token: &Token) {
        match token.kind {
            T::Number if token.text == "0" => return,
            T::Percentage => return,
            T::Dimension => {
                let unit = token.dimension_unit();
                if matches!(
                    unit.to_lowercase().as_str(),
                    "cm" | "em" | "in" | "mm" | "pc" | "pt" | "px"
                ) {
                    return;
                }
                if self.status == Safety::Safe {
                    self.status = Safety::UnsafeSingle;
                    self.unit = unit.to_string();
                    return;
                }
                if self.status == Safety::UnsafeSingle && self.unit == unit {
                    return;
                }
            }
            _ => {}
        }
        self.status = Safety::UnsafeMixed;
    }
}

#[derive(Clone)]
struct Side {
    token: Option<Token>,
    safety: UnitSafety,
    rule: usize,
    was_single_rule: bool,
}

impl Side {
    fn empty() -> Self {
        Side {
            token: None,
            safety: UnitSafety::new(),
            rule: 0,
            was_single_rule: false,
        }
    }
}

/// Puts the declaration back in its place after a change.
fn sync(rules: &mut [Rule], at: usize, decl: &Declaration) {
    if let Some(rule) = rules.get_mut(at)
        && matches!(rule.data, R::Declaration(_))
    {
        rule.data = R::Declaration(decl.clone());
    }
}

/// The sides of `margin`, `padding` or `inset` declarations in a rule, to join
/// them (`boxTracker`).
pub(crate) struct BoxTracker {
    key: D,
    key_text: &'static str,
    sides: [Side; 4],
    allow_auto: bool,
    important: bool,
}

impl BoxTracker {
    pub fn new(key: D, key_text: &'static str, allow_auto: bool) -> Self {
        BoxTracker {
            key,
            key_text,
            sides: std::array::from_fn(|_| Side::empty()),
            allow_auto,
            important: false,
        }
    }

    fn reset(&mut self) {
        self.sides = std::array::from_fn(|_| Side::empty());
    }

    fn update_side(&mut self, rules: &mut [Rule], side: usize, new: Side) {
        let old = &self.sides[side];
        if old.token.is_some()
            && (!new.was_single_rule || old.was_single_rule)
            && old.safety.status == Safety::Safe
            && new.safety.status == Safety::Safe
        {
            rules[old.rule] = removed();
        }
        self.sides[side] = new;
    }

    pub fn mangle_sides(
        &mut self,
        rules: &mut [Rule],
        decl: &Declaration,
        minify_whitespace: bool,
    ) {
        if self.important != decl.important {
            self.reset();
            self.important = decl.important;
        }
        let allowed = if self.allow_auto { "auto" } else { "" };
        let Some(quad) = expand_token_quad(&decl.value, allowed) else {
            return self.reset();
        };
        let mut safety = UnitSafety::new();
        for t in &quad {
            if !self.allow_auto || t.kind.is_numeric() {
                safety.include_unit_of(t);
            }
        }
        for (side, t) in quad.iter().enumerate() {
            let mut t = t.clone();
            if safety.status == Safety::Safe {
                t = or_same(&t, length_to_zero);
            }
            let new = Side {
                token: Some(t),
                safety: safety.clone(),
                rule: rules.len() - 1,
                was_single_rule: false,
            };
            self.update_side(rules, side, new);
        }
        self.compact(rules, minify_whitespace);
    }

    pub fn mangle_side(
        &mut self,
        rules: &mut [Rule],
        decl: &mut Declaration,
        at: usize,
        minify_whitespace: bool,
        side: usize,
    ) {
        if self.important != decl.important {
            self.reset();
            self.important = decl.important;
        }
        if let [t] = decl.value.as_slice() {
            let is_auto = t.kind == T::Ident && self.allow_auto && equal_fold(&t.text, "auto");
            if t.kind.is_numeric() || is_auto {
                let mut t = t.clone();
                let mut safety = UnitSafety::new();
                if !self.allow_auto || t.kind.is_numeric() {
                    safety.include_unit_of(&t);
                }
                if safety.status == Safety::Safe
                    && let Some(zero) = length_to_zero(&t)
                {
                    t = zero;
                    decl.value[0] = t.clone();
                    sync(rules, at, decl);
                }
                let new = Side {
                    token: Some(t),
                    safety,
                    rule: rules.len() - 1,
                    was_single_rule: true,
                };
                self.update_side(rules, side, new);
                self.compact(rules, minify_whitespace);
                return;
            }
        }
        self.reset();
    }

    fn compact(&mut self, rules: &mut [Rule], minify_whitespace: bool) {
        // Without the shorthand.
        if self.key.is_empty() {
            return;
        }
        let tokens: Option<Vec<&Token>> = self.sides.iter().map(|s| s.token.as_ref()).collect();
        let Some(tokens) = tokens else {
            return;
        };
        if !self.sides[1..]
            .iter()
            .all(|s| s.safety.is_safe_with(&self.sides[0].safety))
        {
            return;
        }
        let value = compact_token_quad(
            [tokens[0], tokens[1], tokens[2], tokens[3]],
            minify_whitespace,
        );
        let mut min_loc = 0;
        for (i, side) in self.sides.iter().enumerate() {
            let loc = loc_of(&rules[side.rule]);
            if i == 0 || loc < min_loc {
                min_loc = loc;
            }
            rules[side.rule] = removed();
        }
        let decl = Declaration {
            key: self.key,
            key_text: self.key_text.to_string(),
            value,
            important: self.important,
        };
        rules[self.sides[3].rule] = Rule::new(min_loc, R::Declaration(decl));
    }
}

#[derive(Clone)]
struct Corner {
    first: Option<Token>,
    second: Option<Token>,
    safety: UnitSafety,
    rule: usize,
    was_single_rule: bool,
}

impl Corner {
    fn empty() -> Self {
        Corner {
            first: None,
            second: None,
            safety: UnitSafety::new(),
            rule: 0,
            was_single_rule: false,
        }
    }
}

/// The corners of `border-radius` declarations in a rule
/// (`borderRadiusTracker`).
pub(crate) struct BorderRadiusTracker {
    corners: [Corner; 4],
    important: bool,
}

impl BorderRadiusTracker {
    pub fn new() -> Self {
        BorderRadiusTracker {
            corners: std::array::from_fn(|_| Corner::empty()),
            important: false,
        }
    }

    fn reset(&mut self) {
        self.corners = std::array::from_fn(|_| Corner::empty());
    }

    fn update_corner(&mut self, rules: &mut [Rule], corner: usize, new: Corner) {
        let old = &self.corners[corner];
        if old.first.is_some()
            && (!new.was_single_rule || old.was_single_rule)
            && old.safety.status == Safety::Safe
            && new.safety.status == Safety::Safe
        {
            rules[old.rule] = removed();
        }
        self.corners[corner] = new;
    }

    pub fn mangle_corners(
        &mut self,
        rules: &mut [Rule],
        decl: &Declaration,
        minify_whitespace: bool,
    ) {
        if self.important != decl.important {
            self.reset();
            self.important = decl.important;
        }
        let tokens = &decl.value;
        let (mut before_split, mut after_split) = (tokens.len(), tokens.len());
        for (i, t) in tokens.iter().enumerate() {
            if t.kind == T::DelimSlash {
                if before_split == tokens.len() {
                    before_split = i;
                    after_split = i + 1;
                } else {
                    return self.reset();
                }
            }
        }
        let mut safety = UnitSafety::new();
        for t in tokens[..before_split].iter().chain(&tokens[after_split..]) {
            safety.include_unit_of(t);
        }
        let first = expand_token_quad(&tokens[..before_split], "");
        let last = expand_token_quad(&tokens[after_split..], "");
        let Some(first) = first else {
            return self.reset();
        };
        if before_split < after_split && last.is_none() {
            return self.reset();
        }
        for (corner, t) in first.iter().enumerate() {
            let mut t = t.clone();
            if safety.status == Safety::Safe {
                t = or_same(&t, length_to_zero);
            }
            let new = Corner {
                first: Some(t.clone()),
                second: Some(t),
                safety: safety.clone(),
                rule: rules.len() - 1,
                was_single_rule: false,
            };
            self.update_corner(rules, corner, new);
        }
        if let Some(last) = last {
            for (corner, t) in last.iter().enumerate() {
                let mut t = t.clone();
                if safety.status == Safety::Safe {
                    t = or_same(&t, length_to_zero);
                }
                self.corners[corner].second = Some(t);
            }
        }
        self.compact(rules, minify_whitespace);
    }

    pub fn mangle_corner(
        &mut self,
        rules: &mut [Rule],
        decl: &mut Declaration,
        at: usize,
        minify_whitespace: bool,
        corner: usize,
    ) {
        if self.important != decl.important {
            self.reset();
            self.important = decl.important;
        }
        let n = decl.value.len();
        let numeric = decl.value.iter().all(|t| t.kind.is_numeric());
        if !(n == 1 || n == 2) || !numeric {
            return self.reset();
        }
        let mut first = decl.value[0].clone();
        let mut second = if n == 2 {
            decl.value[1].clone()
        } else {
            first.clone()
        };
        let mut safety = UnitSafety::new();
        safety.include_unit_of(&first);
        safety.include_unit_of(&second);
        if safety.status == Safety::Safe
            && let Some(zero) = length_to_zero(&first)
        {
            first = zero;
            decl.value[0] = first.clone();
        }
        if n == 2 {
            if safety.status == Safety::Safe
                && let Some(zero) = length_to_zero(&second)
            {
                second = zero;
                decl.value[1] = second.clone();
            }
            if first.equal_ignoring_whitespace(&second) {
                decl.value[0].whitespace &= !WHITESPACE_AFTER;
                decl.value.truncate(1);
            }
        }
        sync(rules, at, decl);
        let new = Corner {
            first: Some(first),
            second: Some(second),
            safety,
            rule: rules.len() - 1,
            was_single_rule: true,
        };
        self.update_corner(rules, corner, new);
        self.compact(rules, minify_whitespace);
    }

    fn compact(&mut self, rules: &mut [Rule], minify_whitespace: bool) {
        let firsts: Option<Vec<&Token>> = self.corners.iter().map(|c| c.first.as_ref()).collect();
        let seconds: Option<Vec<&Token>> = self.corners.iter().map(|c| c.second.as_ref()).collect();
        let (Some(firsts), Some(seconds)) = (firsts, seconds) else {
            return;
        };
        if !self.corners[1..]
            .iter()
            .all(|c| c.safety.is_safe_with(&self.corners[0].safety))
        {
            return;
        }
        let mut tokens = compact_token_quad(
            [firsts[0], firsts[1], firsts[2], firsts[3]],
            minify_whitespace,
        );
        let second = compact_token_quad(
            [seconds[0], seconds[1], seconds[2], seconds[3]],
            minify_whitespace,
        );
        if !tokens_equal_ignoring_whitespace(&tokens, &second) {
            let loc = tokens.last().map_or(0, |t| t.loc);
            let whitespace = if minify_whitespace {
                0
            } else {
                WHITESPACE_BEFORE | WHITESPACE_AFTER
            };
            tokens.push(Token::new(T::DelimSlash, "/", loc).with_whitespace(whitespace));
            tokens.extend(second);
        }
        let mut min_loc = 0;
        for (i, corner) in self.corners.iter().enumerate() {
            let loc = loc_of(&rules[corner.rule]);
            if i == 0 || loc < min_loc {
                min_loc = loc;
            }
            rules[corner.rule] = removed();
        }
        let decl = Declaration {
            key: "border-radius",
            key_text: "border-radius".to_string(),
            value: tokens,
            important: self.important,
        };
        rules[self.corners[3].rule] = Rule::new(min_loc, R::Declaration(decl));
    }
}

const GENERIC_FAMILIES: [&str; 13] = [
    "serif",
    "sans-serif",
    "cursive",
    "fantasy",
    "monospace",
    "system-ui",
    "emoji",
    "math",
    "fangsong",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
];

fn is_valid_custom_ident(text: &str, keywords: &[&str]) -> bool {
    let lower = text.to_lowercase();
    !keywords.contains(&lower.as_str())
        && !matches!(
            lower.as_str(),
            "initial" | "inherit" | "unset" | "default" | "revert" | "revert-layer" | ""
        )
        && would_start_identifier_without_escapes(text)
        && text.chars().all(|c| is_name_continue(c as i32))
}

fn is_font_size(t: &Token) -> bool {
    match t.kind {
        T::Dimension | T::Percentage => true,
        T::Ident => matches!(
            t.text.to_lowercase().as_str(),
            "xx-small"
                | "x-small"
                | "small"
                | "medium"
                | "large"
                | "x-large"
                | "xx-large"
                | "xxx-large"
                | "larger"
                | "smaller"
        ),
        _ => false,
    }
}

pub(crate) fn mangle_font_weight(token: Token) -> Token {
    if token.kind != T::Ident {
        return token;
    }
    let text = match token.text.to_lowercase().as_str() {
        "normal" => "400",
        "bold" => "700",
        _ => return token,
    };
    Token {
        kind: T::Number,
        text: text.to_string(),
        ..token
    }
}

impl Parser<'_> {
    pub fn mangle_font_family(&self, tokens: &[Token]) -> Option<Vec<Token>> {
        let mut result = Vec::new();
        let mut rest = self.family_name(&mut result, tokens, 0)?;
        while rest < tokens.len() && tokens[rest].kind == T::Comma {
            result.push(tokens[rest].clone());
            rest = self.family_name(&mut result, tokens, rest + 1)?;
        }
        (rest >= tokens.len()).then_some(result)
    }

    fn family_name(
        &self,
        result: &mut Vec<Token>,
        tokens: &[Token],
        start: usize,
    ) -> Option<usize> {
        let t = tokens.get(start)?;
        if t.kind == T::Ident && GENERIC_FAMILIES.contains(&t.text.as_str()) {
            result.push(t.clone());
            return Some(start + 1);
        }
        if t.kind == T::String {
            let names: Vec<&str> = t.text.split(' ').collect();
            if !names
                .iter()
                .all(|name| is_valid_custom_ident(name, &GENERIC_FAMILIES))
            {
                result.push(t.clone());
                return Some(start + 1);
            }
            for (i, name) in names.iter().enumerate() {
                let whitespace = if i != 0 || !self.minify_whitespace {
                    WHITESPACE_BEFORE
                } else {
                    0
                };
                result.push(Token::new(T::Ident, *name, t.loc).with_whitespace(whitespace));
            }
            return Some(start + 1);
        }
        if t.kind == T::Ident {
            let mut i = start;
            loop {
                let t = &tokens[i];
                if !is_valid_custom_ident(&t.text, &GENERIC_FAMILIES) {
                    return None;
                }
                result.push(t.clone());
                i += 1;
                if i == tokens.len() || tokens[i].kind != T::Ident {
                    return Some(i);
                }
            }
        }
        None
    }

    pub fn mangle_font(&self, tokens: Vec<Token>) -> Vec<Token> {
        let mut result = Vec::new();
        let mut pos = 0;
        while pos < tokens.len() {
            let token = &tokens[pos];
            if is_font_size(token) {
                break;
            }
            match token.kind {
                T::Ident => match token.text.to_lowercase().as_str() {
                    "normal" => {
                        pos += 1;
                        continue;
                    }
                    "oblique" if tokens.get(pos + 1).is_some_and(is_angle) => {
                        result.push(token.clone());
                        result.push(tokens[pos + 1].clone());
                        pos += 2;
                        continue;
                    }
                    "bold" | "bolder" | "lighter" => {
                        result.push(mangle_font_weight(token.clone()));
                        pos += 1;
                        continue;
                    }
                    "italic" | "oblique" | "small-caps" | "ultra-condensed" | "extra-condensed"
                    | "condensed" | "semi-condensed" | "semi-expanded" | "expanded"
                    | "extra-expanded" | "ultra-expanded" => result.push(token.clone()),
                    _ => return tokens,
                },
                T::Number => {
                    let value = parse_float(&token.text);
                    if !value.is_some_and(|v| (1.0..=1000.0).contains(&v)) {
                        return tokens;
                    }
                    result.push(token.clone());
                }
                _ => return tokens,
            }
            pos += 1;
        }
        if pos == tokens.len() {
            return tokens;
        }
        result.push(tokens[pos].clone());
        pos += 1;
        if pos < tokens.len() && tokens[pos].kind == T::DelimSlash {
            if pos + 1 == tokens.len() {
                return tokens;
            }
            result.push(tokens[pos].clone());
            result.push(tokens[pos + 1].clone());
            pos += 2;
            if self.minify_whitespace {
                let n = result.len();
                result[n - 3].whitespace &= !WHITESPACE_AFTER;
                result[n - 2].whitespace = 0;
                result[n - 1].whitespace &= !WHITESPACE_BEFORE;
            }
        }
        match self.mangle_font_family(&tokens[pos..]) {
            Some(mut family) => {
                if !result.is_empty()
                    && let Some(first) = family.first_mut()
                    && first.kind != T::String
                {
                    first.whitespace |= WHITESPACE_BEFORE;
                }
                result.extend(family);
                result
            }
            None => tokens,
        }
    }

    pub fn mangle_transforms(&self, mut tokens: Vec<Token>) -> Vec<Token> {
        for token in &mut tokens {
            if token.kind != T::Function {
                continue;
            }
            let Some(original) = &token.children else {
                continue;
            };
            let mut args = original.clone();
            if !are_comma_separated(&args) {
                continue;
            }
            let n = args.len();
            let mut text = token.text.clone();
            // `None` while the children are the arguments.
            let mut children: Option<Vec<Token>> = None;
            let zero = |t: &Token| or_same(t, length_or_percentage_to_zero);
            let length = |t: &Token| or_same(t, length_to_zero);
            match token.text.to_lowercase().as_str() {
                "matrix" if n == 11 => {
                    let (a, b, c, d, e, f) =
                        (&args[0], &args[2], &args[4], &args[6], &args[8], &args[10]);
                    if is_zero(b) && is_zero(c) && is_zero(e) && is_zero(f) {
                        if a.equal_ignoring_whitespace(d) {
                            text = "scale".into();
                            children = Some(args[..1].to_vec());
                        } else if is_one(d) {
                            text = "scaleX".into();
                            children = Some(args[..1].to_vec());
                        } else if is_one(a) {
                            text = "scaleY".into();
                            children = Some(args[6..7].to_vec());
                        } else {
                            text = "scale".into();
                            children = Some(vec![args[0].clone(), args[1].clone(), d.clone()]);
                        }
                    }
                }
                "translate" if n == 1 => args[0] = zero(&args[0]),
                "translate" if n == 3 => {
                    args[0] = zero(&args[0]);
                    args[2] = zero(&args[2]);
                    if is_zero(&args[2]) {
                        children = Some(args[..1].to_vec());
                    } else if is_zero(&args[0]) {
                        text = "translateY".into();
                        children = Some(args[2..].to_vec());
                    }
                }
                "translatex" if n == 1 => {
                    text = "translate".into();
                    args[0] = zero(&args[0]);
                }
                "translatey" if n == 1 => args[0] = zero(&args[0]),
                "scale" if n == 1 => args[0] = percent_to_number_if_shorter(&args[0]),
                "scale" if n == 3 => {
                    args[0] = percent_to_number_if_shorter(&args[0]);
                    args[2] = percent_to_number_if_shorter(&args[2]);
                    let (sx, sy) = (&args[0], &args[2]);
                    if sx.equal_ignoring_whitespace(sy) {
                        children = Some(args[..1].to_vec());
                    } else if is_one(sy) {
                        text = "scaleX".into();
                        children = Some(args[..1].to_vec());
                    } else if is_one(sx) {
                        text = "scaleY".into();
                        children = Some(args[2..].to_vec());
                    }
                }
                "scalex" | "scaley" | "scalez" if n == 1 => {
                    args[0] = percent_to_number_if_shorter(&args[0]);
                }
                "rotate" | "skewy" | "translatez" | "rotatex" | "rotatey" | "perspective"
                    if n == 1 =>
                {
                    args[0] = length(&args[0]);
                }
                "rotatez" if n == 1 => {
                    text = "rotate".into();
                    args[0] = length(&args[0]);
                }
                "skew" if n == 1 => args[0] = length(&args[0]),
                "skew" if n == 3 => {
                    args[0] = length(&args[0]);
                    args[2] = length(&args[2]);
                    if is_zero(&args[2]) {
                        children = Some(args[..1].to_vec());
                    }
                }
                "skewx" if n == 1 => {
                    text = "skew".into();
                    args[0] = length(&args[0]);
                }
                "matrix3d" if n == 31 => {
                    let mut mask: u64 = 0;
                    for j in 0..16 {
                        let arg = &args[j * 2];
                        if is_zero(arg) {
                            mask |= 1 << j;
                        } else if is_one(arg) {
                            mask |= (1 << 16) << j;
                        }
                    }
                    const ONLY_SCALE: u64 = 0x8000_7BDE;
                    if mask & ONLY_SCALE == ONLY_SCALE {
                        if is_one(&args[0]) && is_one(&args[10]) {
                            text = "scaleZ".into();
                            children = Some(args[20..21].to_vec());
                        } else {
                            text = "scale3d".into();
                            let mut list = args[0..2].to_vec();
                            list.extend_from_slice(&args[10..12]);
                            list.push(args[20].clone());
                            children = Some(list);
                        }
                    }
                }
                "translate3d" if n == 5 => {
                    args[0] = zero(&args[0]);
                    args[2] = zero(&args[2]);
                    args[4] = length(&args[4]);
                    if is_zero(&args[0]) && is_zero(&args[2]) {
                        text = "translateZ".into();
                        children = Some(args[4..].to_vec());
                    }
                }
                "scale3d" if n == 5 => {
                    for i in [0, 2, 4] {
                        args[i] = percent_to_number_if_shorter(&args[i]);
                    }
                    if is_one(&args[0]) && is_one(&args[2]) {
                        text = "scaleZ".into();
                        children = Some(args[4..].to_vec());
                    }
                }
                "rotate3d" if n == 7 => {
                    args[6] = length(&args[6]);
                    let (x, y, z) = (&args[0], &args[2], &args[4]);
                    if is_one(x) && is_zero(y) && is_zero(z) {
                        text = "rotateX".into();
                        children = Some(args[6..].to_vec());
                    } else if is_zero(x) && is_one(y) && is_zero(z) {
                        text = "rotateY".into();
                        children = Some(args[6..].to_vec());
                    }
                }
                _ => {}
            }
            let mut children = children.unwrap_or(args);
            if let Some(first) = children.first_mut() {
                first.whitespace &= !WHITESPACE_BEFORE;
            }
            if let Some(last) = children.last_mut() {
                last.whitespace &= !WHITESPACE_AFTER;
            }
            token.text = text;
            token.children = Some(children);
        }
        tokens
    }

    /// One shadow of `box-shadow`, with the colors that some browsers do not
    /// have written as others, and minified.
    fn box_shadow(&self, mut tokens: Vec<Token>, mut clip: WouldClip) -> Vec<Token> {
        let (mut insets, mut colors) = (0, 0);
        let (mut numbers_begin, mut numbers) = (0, 0);
        let (mut numbers_done, mut unexpected) = (false, false);
        for (i, t) in tokens.iter_mut().enumerate() {
            if matches!(t.kind, T::Number | T::Dimension) {
                if numbers_done {
                    unexpected = true;
                }
                if self.minify_syntax
                    && let Some(zero) = length_to_zero(t)
                {
                    *t = zero;
                }
                if numbers == 0 {
                    numbers_begin = i;
                }
                numbers += 1;
            } else {
                if numbers != 0 {
                    numbers_done = true;
                }
                if looks_like_color(t) {
                    colors += 1;
                    let color = std::mem::replace(t, Token::new(T::Ident, "", 0));
                    *t = self.lower_color(color, clip.as_deref_mut());
                } else if t.kind == T::Ident && equal_fold(&t.text, "inset") {
                    insets += 1;
                } else {
                    unexpected = true;
                }
            }
        }
        if self.minify_syntax
            && insets <= 1
            && colors <= 1
            && numbers > 2
            && numbers <= 4
            && !unexpected
        {
            let end = numbers_begin + numbers;
            while numbers > 2 && is_zero(&tokens[numbers_begin + numbers - 1]) {
                numbers -= 1;
            }
            tokens.drain(numbers_begin + numbers..end);
        }
        let len = tokens.len();
        for (i, t) in tokens.iter_mut().enumerate() {
            let mut whitespace = 0;
            if i > 0 || !self.minify_whitespace {
                whitespace |= WHITESPACE_BEFORE;
            }
            if i + 1 < len {
                whitespace |= WHITESPACE_AFTER;
            }
            t.whitespace = whitespace;
        }
        tokens
    }

    pub fn box_shadows(&self, tokens: Vec<Token>, mut clip: WouldClip) -> Vec<Token> {
        let mut result = Vec::with_capacity(tokens.len());
        let mut shadow = Vec::new();
        for t in tokens {
            if t.kind == T::Comma {
                result.extend(self.box_shadow(std::mem::take(&mut shadow), clip.as_deref_mut()));
                result.push(t);
            } else {
                shadow.push(t);
            }
        }
        if !shadow.is_empty() {
            result.extend(self.box_shadow(shadow, clip));
        }
        result
    }
}
