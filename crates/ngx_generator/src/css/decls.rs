//! What changes in the declarations of a rule (`internal/css_parser/css_decls.go`).

use super::ast::*;
use super::color::{WouldClip, looks_like_color};
use super::compat::{feature, prefix};
use super::decl_table::{D, known};
use super::lexer::T;
use super::names;
use super::parser::Parser;

/// The sides of a box: top, right, bottom and left.
fn sides(tokens: &[Token]) -> Option<[&Token; 4]> {
    if tokens.iter().any(|t| !t.kind.is_numeric()) {
        return None;
    }
    match tokens {
        [a] => Some([a, a, a, a]),
        [a, b] => Some([a, b, a, b]),
        [a, b, c] => Some([a, b, c, b]),
        [a, b, c, d] => Some([a, b, c, d]),
        _ => None,
    }
}

const PREFIXES: [(u32, &str); 5] = [
    (prefix::WEBKIT, "-webkit-"),
    (prefix::KHTML, "-khtml-"),
    (prefix::MOZ, "-moz-"),
    (prefix::MS, "-ms-"),
    (prefix::O, "-o-"),
];

fn declaration(rule: &Rule) -> Option<&Declaration> {
    match &rule.data {
        R::Declaration(d) => Some(d),
        _ => None,
    }
}

impl Parser<'_> {
    pub fn process_declarations(&self, mut rules: Vec<Rule>) -> Vec<Rule> {
        let lowers_inset = self.lowers(feature::INSET_PROPERTY);
        let mut out: Vec<Rule> = Vec::with_capacity(rules.len());
        let mut keys: Option<Vec<String>> = None;
        // Whether the rule is being read again, to add the nearest colors of sRGB
        // before the ones that some browsers do not have.
        let mut clips = false;
        let mut i = 0;
        while i < rules.len() {
            let loc = rules[i].loc;
            let Some(mut decl) = declaration(&rules[i]).cloned() else {
                out.push(rules[i].clone());
                i += 1;
                continue;
            };
            let mut would_clip = false;
            self.process_value(&mut decl, if clips { None } else { Some(&mut would_clip) });
            let rule = |decl: Declaration| Rule::new(loc, R::Declaration(decl));
            if clips {
                let unclipped = out.len() - 1;
                out.insert(unclipped, rule(decl.clone()));
            } else {
                rules[i] = rule(decl.clone());
                let lowered = (lowers_inset && decl.key == "inset")
                    .then(|| sides(&decl.value))
                    .flatten();
                match lowered {
                    Some(sides) => {
                        for (name, side) in ["top", "right", "bottom", "left"].iter().zip(sides) {
                            let mut side = side.clone();
                            side.whitespace &= !WHITESPACE_AFTER;
                            out.push(rule(Declaration {
                                key: known(name),
                                key_text: (*name).to_string(),
                                value: vec![side],
                                important: decl.important,
                            }));
                        }
                    }
                    None => out.push(rule(decl.clone())),
                }
            }
            let prefixes = self.targets.map_or(0, |t| t.prefixes(decl.key));
            if prefixes != 0 {
                let keys = keys.get_or_insert_with(|| {
                    let declarations = rules.iter().filter_map(declaration);
                    declarations.map(|d| d.key_text.clone()).collect()
                });
                for (bit, text) in PREFIXES {
                    if prefixes & bit != 0 {
                        insert_prefixed(&mut out, text, loc, &decl, keys);
                    }
                }
            }
            clips = false;
            if would_clip && self.lowers(feature::COLOR_FUNCTIONS) {
                // A value before this one is already for those browsers.
                let before = &out[..out.len() - 1];
                let mut before = before.iter().filter_map(declaration);
                clips = !before.any(|d| d.key == decl.key);
            }
            if !clips {
                i += 1;
            }
        }
        out
    }

    fn process_value(&self, decl: &mut Declaration, mut clip: WouldClip) {
        let is_single = decl.value.len() == 1;
        let mut each = |f: &dyn Fn(Token, WouldClip) -> Token| {
            for t in &mut decl.value {
                let token = std::mem::replace(t, Token::new(T::Ident, "", 0));
                *t = f(token, clip.as_deref_mut());
            }
        };
        match decl.key {
            "background" => each(&|t, mut clip| {
                let t = self.lower_color(t, clip.as_deref_mut());
                self.lower_gradient(t, clip)
            }),
            "background-image" | "border-image" | "mask-image" => {
                each(&|t, clip| self.lower_gradient(t, clip));
            }
            "background-color"
            | "border-block-end-color"
            | "border-block-start-color"
            | "border-bottom-color"
            | "border-color"
            | "border-inline-end-color"
            | "border-inline-start-color"
            | "border-left-color"
            | "border-right-color"
            | "border-top-color"
            | "caret-color"
            | "color"
            | "column-rule-color"
            | "fill"
            | "flood-color"
            | "lighting-color"
            | "outline-color"
            | "stop-color"
            | "stroke"
            | "text-decoration-color"
            | "text-emphasis-color"
                if is_single =>
            {
                each(&|t, clip| self.lower_color(t, clip));
            }
            "box-shadow" => {
                let value = std::mem::take(&mut decl.value);
                decl.value = self.box_shadows(value, clip);
            }
            "container" => names::container(&mut decl.value),
            "container-name" => names::container_names(&mut decl.value),
            "animation" => names::animation(&mut decl.value),
            "animation-name" => names::animation_names(&mut decl.value),
            "list-style" => names::list_style(&mut decl.value),
            "list-style-type" => names::list_style_type(&mut decl.value),
            _ => {}
        }
    }

    fn box_shadows(&self, tokens: Vec<Token>, mut clip: WouldClip) -> Vec<Token> {
        let kinds: Vec<T> = tokens.iter().map(|t| t.kind).collect();
        let is_comma = |i: usize| kinds.get(i) == Some(&T::Comma);
        let shadow = |(i, mut t): (usize, Token)| {
            if is_comma(i) {
                return t;
            }
            if !matches!(t.kind, T::Number | T::Dimension) && looks_like_color(&t) {
                t = self.lower_color(t, clip.as_deref_mut());
            }
            let is_last = i + 1 == kinds.len() || is_comma(i + 1);
            t.with_whitespace(WHITESPACE_BEFORE | if is_last { 0 } else { WHITESPACE_AFTER })
        };
        tokens.into_iter().enumerate().map(shadow).collect()
    }
}

/// Adds `decl` with a vendor prefix before it.
fn insert_prefixed(
    rules: &mut Vec<Rule>,
    prefix: &str,
    loc: usize,
    decl: &Declaration,
    keys: &[String],
) {
    let mut key_text = format!("{prefix}{}", decl.key_text);
    // The author already did.
    if keys.contains(&key_text) {
        return;
    }
    let mut value = decl.value.clone();
    let is_word = |word: &str| matches!(decl.value.as_slice(), [t] if t.kind == T::Ident && equal_fold(&t.text, word));
    match decl.key {
        "background-clip" if !is_word("text") => return,
        // The prefix is the one of the value.
        "position" => {
            if !is_word("sticky") {
                return;
            }
            key_text.clone_from(&decl.key_text);
            value[0].text = "-webkit-sticky".to_string();
        }
        "width" | "min-width" | "max-width" | "height" | "min-height" | "max-height" => {
            if !is_word("stretch") {
                return;
            }
            key_text.clone_from(&decl.key_text);
            match prefix {
                "-webkit-" => value[0].text = "-webkit-fill-available".to_string(),
                "-moz-" => value[0].text = "-moz-available".to_string(),
                _ => {}
            }
        }
        "user-select" if prefix == "-moz-" && is_word("none") => {
            value[0].text = "-moz-none".to_string();
        }
        "mask-composite" if prefix == "-webkit-" => {
            for t in value.iter_mut().filter(|t| t.kind == T::Ident) {
                let text = match t.text.as_str() {
                    "add" => "source-over",
                    "subtract" => "source-out",
                    "intersect" => "source-in",
                    "exclude" => "xor",
                    _ => continue,
                };
                t.text = text.to_string();
            }
        }
        _ => {}
    }
    if key_text == decl.key_text {
        let is_same = |d: &Declaration| d.key_text == key_text && tokens_equal(&d.value, &value);
        if rules.iter().filter_map(declaration).any(is_same) {
            return;
        }
    }
    let unknown: D = "";
    let prefixed = Declaration {
        key: unknown,
        key_text,
        value,
        important: decl.important,
    };
    rules.pop();
    rules.push(Rule::new(loc, R::Declaration(prefixed)));
    rules.push(Rule::new(loc, R::Declaration(decl.clone())));
}
