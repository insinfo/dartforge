//! The names of animations, containers and counter styles in declarations
//! (`internal/css_parser/css_decls_{animation,container,list_style}.go`). They are
//! printed as identifiers.

use super::ast::Token;
use super::lexer::T;

/// The words that cannot be a name.
const RESERVED: [&str; 6] = [
    "default",
    "inherit",
    "initial",
    "revert",
    "revert-layer",
    "unset",
];

/// The counter styles that CSS defines, sorted.
const COUNTER_STYLES: [&str; 54] = [
    "arabic-indic",
    "armenian",
    "bengali",
    "cambodian",
    "circle",
    "cjk-decimal",
    "cjk-earthly-branch",
    "cjk-heavenly-stem",
    "decimal",
    "decimal-leading-zero",
    "devanagari",
    "disc",
    "disclosure-closed",
    "disclosure-open",
    "ethiopic-numeric",
    "georgian",
    "gujarati",
    "gurmukhi",
    "hebrew",
    "hiragana",
    "hiragana-iroha",
    "japanese-formal",
    "japanese-informal",
    "kannada",
    "katakana",
    "katakana-iroha",
    "khmer",
    "korean-hangul-formal",
    "korean-hanja-formal",
    "korean-hanja-informal",
    "lao",
    "lower-alpha",
    "lower-armenian",
    "lower-greek",
    "lower-latin",
    "lower-roman",
    "malayalam",
    "mongolian",
    "myanmar",
    "oriya",
    "persian",
    "simp-chinese-formal",
    "simp-chinese-informal",
    "square",
    "tamil",
    "telugu",
    "thai",
    "tibetan",
    "trad-chinese-formal",
    "trad-chinese-informal",
    "upper-alpha",
    "upper-armenian",
    "upper-latin",
    "upper-roman",
];

fn is_reserved(text: &str) -> bool {
    text == "none" || RESERVED.contains(&text)
}

pub(crate) fn is_invalid_animation_name(text: &str) -> bool {
    is_reserved(&text.to_lowercase())
}

fn animation_name(token: &mut Token) {
    if !is_invalid_animation_name(&token.text) {
        token.kind = T::Symbol;
    }
}

pub(crate) fn animation(tokens: &mut [Token]) {
    const TIMING: [&str; 7] = [
        "linear",
        "ease",
        "ease-in",
        "ease-out",
        "ease-in-out",
        "step-start",
        "step-end",
    ];
    const DIRECTION: [&str; 4] = ["normal", "reverse", "alternate", "alternate-reverse"];
    const FILL_MODE: [&str; 4] = ["none", "forwards", "backwards", "both"];
    const PLAY_STATE: [&str; 2] = ["running", "paused"];
    /// What each animation of the list already has.
    #[derive(Default)]
    struct Seen {
        timing: bool,
        count: bool,
        direction: bool,
        fill_mode: bool,
        play_state: bool,
        name: bool,
    }
    let mut seen = Seen::default();
    for t in tokens {
        match t.kind {
            T::Comma => seen = Seen::default(),
            T::Number => seen.count = true,
            T::Ident | T::String => {
                let word = t.text.to_lowercase();
                let word = word.as_str();
                let takes = |has: &mut bool, words: &[&str]| {
                    let takes = t.kind == T::Ident && !*has && words.contains(&word);
                    *has |= takes;
                    takes
                };
                if takes(&mut seen.timing, &TIMING)
                    || takes(&mut seen.count, &["infinite"])
                    || takes(&mut seen.direction, &DIRECTION)
                    || takes(&mut seen.fill_mode, &FILL_MODE)
                    || takes(&mut seen.play_state, &PLAY_STATE)
                {
                    continue;
                }
                if !seen.name {
                    animation_name(t);
                    seen.name = true;
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn animation_names(tokens: &mut [Token]) {
    for t in tokens {
        if matches!(t.kind, T::Ident | T::String) {
            animation_name(t);
        }
    }
}

fn container_name(token: &mut Token) {
    if !is_reserved(&token.text.to_lowercase()) {
        token.kind = T::Symbol;
    }
}

pub(crate) fn container(tokens: &mut [Token]) {
    let names = tokens.iter().take_while(|t| t.kind == T::Ident).count();
    let has_type =
        matches!(&tokens[names..], [slash, t] if slash.kind == T::DelimSlash && t.kind == T::Ident);
    if names == tokens.len() || has_type {
        tokens[..names].iter_mut().for_each(container_name);
    }
}

pub(crate) fn container_names(tokens: &mut [Token]) {
    if tokens.iter().all(|t| t.kind == T::Ident) {
        tokens.iter_mut().for_each(container_name);
    }
}

fn is_custom_counter_style(word: &str) -> bool {
    !RESERVED.contains(&word) && COUNTER_STYLES.binary_search(&word).is_err()
}

pub(crate) fn list_style(tokens: &mut [Token]) {
    if tokens.is_empty() || tokens.len() > 3 {
        return;
    }
    let (mut found_image, mut found_position) = (false, false);
    let mut style = None;
    let mut nones = 0;
    for (i, t) in tokens.iter().enumerate() {
        let word = t.text.to_lowercase();
        match t.kind {
            T::Url if !found_image => found_image = true,
            T::Function
                if !found_image
                    && matches!(
                        word.as_str(),
                        "src"
                            | "linear-gradient"
                            | "repeating-linear-gradient"
                            | "radial-gradient"
                            | "radial-linear-gradient"
                    ) =>
            {
                found_image = true;
            }
            // It may be for the image or for the style.
            T::Ident if word == "none" => nones += 1,
            T::Ident if !found_position && matches!(word.as_str(), "inside" | "outside") => {
                found_position = true;
            }
            T::Ident if style.is_none() && is_custom_counter_style(&word) => style = Some(i),
            _ => return,
        }
    }
    if !found_image && nones > 0 {
        nones -= 1;
    }
    if let Some(i) = style.filter(|_| nones == 0) {
        tokens[i].kind = T::Symbol;
    }
}

pub(crate) fn list_style_type(tokens: &mut [Token]) {
    if let [t] = tokens
        && t.kind == T::Ident
    {
        let word = t.text.to_lowercase();
        if word != "none" && is_custom_counter_style(&word) {
            t.kind = T::Symbol;
        }
    }
}
