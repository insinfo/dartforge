//! What changes in the declarations of a rule (`internal/css_parser/css_decls.go`).

use super::ast::*;
use super::color::WouldClip;
use super::compat::{feature, prefix};
use super::decl_table::{D, known};
use super::lexer::T;
use super::mangle::{
    BorderRadiusTracker, BoxTracker, expand_token_quad, is_removed, mangle_font_weight,
};
use super::names;
use super::parser::Parser;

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
        let minify = self.minify_syntax;
        let ws = self.minify_whitespace;
        let mut margin = BoxTracker::new("margin", "margin", true);
        let mut padding = BoxTracker::new("padding", "padding", false);
        // No `inset` for the browsers that do not have it.
        let lowers_inset = self.lowers(feature::INSET_PROPERTY);
        let (inset_key, inset_text) = if lowers_inset {
            ("", "")
        } else {
            ("inset", "inset")
        };
        let mut inset = BoxTracker::new(inset_key, inset_text, true);
        let mut radius = BorderRadiusTracker::new();
        let mut out: Vec<Rule> = Vec::with_capacity(rules.len());
        let mut keys: Option<Vec<String>> = None;
        // Set when a color would have to be clipped: the declaration is read again
        // to write a clipped copy before it.
        let mut clip_flag = false;
        let mut i = 0;
        while i < rules.len() {
            let rule = rules[i].clone();
            let loc = rule.loc;
            out.push(rule);
            let Some(mut decl) = declaration(&out[out.len() - 1]).cloned() else {
                i += 1;
                continue;
            };
            let mut at = out.len() - 1;
            let is_copy = clip_flag;
            if clip_flag {
                clip_flag = false;
                let n = out.len() - 2;
                let unclipped = out[n].clone();
                out.truncate(n);
                out.push(Rule::new(loc, R::Declaration(decl.clone())));
                out.push(unclipped);
                at = n;
            }
            let mut would_clip = false;
            let clip = if is_copy { None } else { Some(&mut would_clip) };
            self.process_value(&mut decl, clip);
            // The declaration is the same object in both lists.
            let sync = |out: &mut Vec<Rule>, rules: &mut Vec<Rule>, decl: &Declaration| {
                if let Some(rule) = out.get_mut(at)
                    && matches!(rule.data, R::Declaration(_))
                {
                    rule.data = R::Declaration(decl.clone());
                }
                if !is_copy {
                    rules[i] = Rule::new(loc, R::Declaration(decl.clone()));
                }
            };
            sync(&mut out, &mut rules, &decl);
            if minify || decl.key == "inset" {
                const SIDES: [(&str, usize); 4] =
                    [("top", 0), ("right", 1), ("bottom", 2), ("left", 3)];
                let side = |name: &str| SIDES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s);
                match decl.key {
                    "margin" => margin.mangle_sides(&mut out, &decl, ws),
                    "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => {
                        let side = side(&decl.key["margin-".len()..]).unwrap_or(0);
                        margin.mangle_side(&mut out, &mut decl, at, ws, side);
                    }
                    "padding" => padding.mangle_sides(&mut out, &decl, ws),
                    "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => {
                        let side = side(&decl.key["padding-".len()..]).unwrap_or(0);
                        padding.mangle_side(&mut out, &mut decl, at, ws, side);
                    }
                    "inset" => {
                        let lowered = if lowers_inset {
                            self.lower_inset(&decl)
                        } else {
                            None
                        };
                        match lowered {
                            Some(sides) => {
                                out.pop();
                                for (side, mut side_decl) in sides.into_iter().enumerate() {
                                    out.push(Rule::new(loc, R::Declaration(side_decl.clone())));
                                    if minify {
                                        let last = out.len() - 1;
                                        inset.mangle_side(&mut out, &mut side_decl, last, ws, side);
                                    }
                                }
                            }
                            None if minify => inset.mangle_sides(&mut out, &decl, ws),
                            None => {}
                        }
                    }
                    "top" | "right" | "bottom" | "left" => {
                        let side = side(decl.key).unwrap_or(0);
                        inset.mangle_side(&mut out, &mut decl, at, ws, side);
                    }
                    "border-radius" => radius.mangle_corners(&mut out, &decl, ws),
                    "border-top-left-radius" => {
                        radius.mangle_corner(&mut out, &mut decl, at, ws, 0)
                    }
                    "border-top-right-radius" => {
                        radius.mangle_corner(&mut out, &mut decl, at, ws, 1)
                    }
                    "border-bottom-right-radius" => {
                        radius.mangle_corner(&mut out, &mut decl, at, ws, 2);
                    }
                    "border-bottom-left-radius" => {
                        radius.mangle_corner(&mut out, &mut decl, at, ws, 3);
                    }
                    _ => {}
                }
                if !is_copy {
                    rules[i] = Rule::new(loc, R::Declaration(decl.clone()));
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
            if would_clip && self.lowers(feature::COLOR_FUNCTIONS) {
                // A value before this one is already for those browsers.
                let before = &out[..out.len().saturating_sub(1)];
                let has_fallback = before
                    .iter()
                    .filter_map(declaration)
                    .any(|d| d.key == decl.key);
                if !has_fallback {
                    clip_flag = true;
                    continue;
                }
            }
            i += 1;
        }
        if minify {
            out.retain(|rule| !is_removed(rule));
        }
        out
    }

    /// The `top`, `right`, `bottom` and `left` declarations of an `inset` one.
    fn lower_inset(&self, decl: &Declaration) -> Option<[Declaration; 4]> {
        let sides = expand_token_quad(&decl.value, "")?;
        let names = ["top", "right", "bottom", "left"];
        Some(std::array::from_fn(|i| {
            let mut side = sides[i].clone();
            if self.minify_whitespace {
                side.whitespace = 0;
            } else {
                side.whitespace &= !WHITESPACE_AFTER;
            }
            Declaration {
                key: known(names[i]),
                key_text: names[i].to_string(),
                value: vec![side],
                important: decl.important,
            }
        }))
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
            "transform" if self.minify_syntax => {
                let value = std::mem::take(&mut decl.value);
                decl.value = self.mangle_transforms(value);
            }
            "box-shadow" => {
                let value = std::mem::take(&mut decl.value);
                decl.value = self.box_shadows(value, clip);
            }
            "container" => self.names(&mut decl.value, names::container),
            "container-name" => self.names(&mut decl.value, names::container_names),
            "animation" => self.names(&mut decl.value, names::animation),
            "animation-name" => self.names(&mut decl.value, names::animation_names),
            "list-style" => self.names(&mut decl.value, names::list_style),
            "list-style-type" => self.names(&mut decl.value, names::list_style_type),
            "font" if self.minify_syntax => {
                let value = std::mem::take(&mut decl.value);
                decl.value = self.mangle_font(value);
            }
            "font-family" if self.minify_syntax => {
                if let Some(value) = self.mangle_font_family(&decl.value) {
                    decl.value = value;
                }
            }
            "font-weight" if is_single && self.minify_syntax => {
                let token = std::mem::replace(&mut decl.value[0], Token::new(T::Ident, "", 0));
                decl.value[0] = mangle_font_weight(token);
            }
            _ => {}
        }
    }

    /// Runs `f`, which makes symbols of names, and notes where the names are.
    fn names(&self, tokens: &mut [Token], f: fn(&mut [Token])) {
        let before: Vec<bool> = tokens.iter().map(|t| t.kind == T::Symbol).collect();
        f(tokens);
        for (t, was) in tokens.iter().zip(before) {
            if t.kind == T::Symbol && !was {
                self.symbol(t.loc, &t.text);
            }
        }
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
