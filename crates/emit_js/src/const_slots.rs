//! Per-site caches of constant expressions in the production profile.
//!
//! The DDC contract evaluates a constant where it is written:
//! `dart.const(new C.new(…))`, `dart.constList(rti, […])`, `dart.constMap`,
//! `dart.constSet` build the object and canonicalize it through the
//! runtime's tables (the own property names of the object, then one `Map`
//! per property) **on every evaluation**. A `const` in a loop, or behind a
//! getter of the SDK (`utf8.encode` reads `const Utf8Encoder()`, `jsonEncode`
//! `const JsonEncoder()`), paid that each time; `dart2js` emits each constant
//! once.
//!
//! In production a constant whose text is closed (every free name is a
//! library, a prelude alias of this module or another slot: no local, no
//! `this`, no type parameter) becomes `(K ??= <constant>)`, with `K` a
//! variable of the module's prelude. The first evaluation is the one the
//! contract made, so it returns the same canonical object; the next ones
//! return it again. A constant is never `null`, and its evaluation has no
//! effect besides creating the object, so skipping it changes nothing a
//! program observes. The name of `K` comes from the module and the text
//! alone, so the fragments of a library can be emitted in any order (and
//! cached) and still agree; two sites with the same text share it, which is
//! the canonical object anyway. A constant inside another cached one loses
//! its own slot (it is evaluated once, with the outer one); the prelude
//! declares only the slots still used. `DARTFORGE_JSPROD_CONST_SLOTS=0`
//! turns it off.
//!
//! Under `--legacy-browsers` the form is `(K || (K = <constant>))`. A falsy
//! constant (`static const int zero = …` read through its getter) is then
//! evaluated at every read, which returns the same value.

use crate::ctx::Ctx;
use crate::module::ModState;

/// Whether the per-site caches are on (production only).
pub(crate) fn enabled(ctx: &Ctx) -> bool {
    ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_CONST_SLOTS").is_none_or(|v| v != "0")
}

/// `code` (a constant expression) wrapped in its module slot, or unchanged
/// when the caches are off or the text is not closed.
pub(crate) fn wrap(ctx: &Ctx, m: &ModState, code: String) -> String {
    if !enabled(ctx) || !closed(&code, &|name| known_name(ctx, m, name)) {
        return code;
    }
    wrap_closed(ctx, m, code)
}

/// [`wrap`] of a text that its writer knows to be closed: a closure whose
/// parameters [`closed`] would take for free names.
pub(crate) fn wrap_closed(ctx: &Ctx, m: &ModState, code: String) -> String {
    if !enabled(ctx) {
        return code;
    }
    // The constants inside this one are evaluated once, with it: their own
    // slots would only cost text (the locale tables of `intl` and the nested
    // maps of the ngdart views have thousands of them).
    let mut inner = Vec::new();
    let code = strip_slots(&code, &mut inner);
    for s in &inner {
        m.drop_const_slot(s);
    }
    let slot = slot_name(m.lib.0, &code);
    m.note_const_slot(&slot);
    if ctx.legacy_browsers() {
        format!("({slot} || ({slot} = {code}))")
    } else {
        format!("({slot} ??= {code})")
    }
}

/// Whether `code`, a constant expression, means the same wherever the module has
/// it, so that its text is the key of its value: every free name is one of the
/// module, and [`crate::js::ident`] gives no local such a name. The tear-off of a
/// constructor is, although [`closed`] takes the parameters of its closure for
/// free names.
pub(crate) fn is_closed(ctx: &Ctx, m: &ModState, code: &str) -> bool {
    let tear_off = code
        .strip_prefix(crate::module::TEAR_OFF_NAME)
        .filter(|rest| rest.starts_with('('))
        .is_some_and(|rest| matching_paren(rest.as_bytes(), 0) == Some(rest.len() - 1));
    tear_off || closed(code, &|name| known_name(ctx, m, name))
}

/// Counts the slots of `code`, a text that goes once more into the module.
pub(crate) fn note_copy(m: &ModState, code: &str) {
    let mut slots = Vec::new();
    strip_slots(code, &mut slots);
    for s in &slots {
        m.note_const_slot(s);
    }
}

/// `code` without the slot wrappers `(K…$… ??= X)` and
/// `(K…$… || (K…$… = X))` it contains (each becomes `X`); the names of the removed slots go to `removed`.
fn strip_slots(code: &str, removed: &mut Vec<String>) -> String {
    let b = code.as_bytes();
    let mut out = String::with_capacity(code.len());
    // Positions of the closing parentheses to drop.
    let mut drop_close: Vec<usize> = Vec::new();
    let (mut i, mut start) = (0, 0);
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => {
                i = skip_string(b, i);
                continue;
            }
            b'(' => {
                if let Some((name, len)) = slot_prefix(&code[i..])
                    && let Some(close) = matching_paren(b, i)
                {
                    removed.push(name.to_string());
                    drop_close.push(close);
                    // The parenthesis of the assignment closes right before.
                    if b[i + 1 + name.len()..i + len].contains(&b'(') {
                        drop_close.push(close - 1);
                    }
                    out.push_str(&code[start..i]);
                    i += len;
                    start = i;
                    continue;
                }
            }
            b')' if drop_close.contains(&i) => {
                out.push_str(&code[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push_str(&code[start..]);
    out
}

/// The slot and the length of `(K<module>$<12 hex digits> ??= `, or of
/// `(K… || (K… = `, at the start of `s`.
fn slot_prefix(s: &str) -> Option<(&str, usize)> {
    let rest = s.strip_prefix("(K")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let rest = rest[digits..].strip_prefix('$')?;
    let hex = rest.bytes().take_while(u8::is_ascii_hexdigit).count();
    if digits == 0 || hex != 12 {
        return None;
    }
    let name = &s[1..2 + digits + 1 + hex];
    let after = &rest[hex..];
    if after.starts_with(" ??= ") {
        return Some((name, 1 + name.len() + " ??= ".len()));
    }
    after
        .strip_prefix(" || (")?
        .strip_prefix(name)?
        .starts_with(" = ")
        .then_some((name, 1 + 2 * name.len() + " || ( = ".len()))
}

/// The index after the string literal that starts at `i`.
fn skip_string(b: &[u8], mut i: usize) -> usize {
    let q = b[i];
    i += 1;
    while i < b.len() && b[i] != q {
        if b[i] == b'\\' {
            i += 1;
        }
        i += 1;
    }
    i + 1
}

/// The `)` that closes the `(` at `open`, skipping string literals.
pub(crate) fn matching_paren(b: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => {
                i = skip_string(b, i);
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The slot of `code` in module `module`: `K<module>$<hash of the text>`.
fn slot_name(module: u32, code: &str) -> String {
    format!("K{module}${:012x}", hash(code) >> 16)
}

/// FNV-1a, 64 bits: deterministic across runs and platforms.
pub(crate) fn hash(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// A free name the module scope gives the same meaning everywhere: a
/// library namespace, the runtime, `t$R`, the canonicalization of constant
/// records, tear-offs and instantiations
/// ([`crate::module::RECORD_CONSTANT_NAME`]), a prelude alias
/// (`dartx` member or private name) or another slot of this module.
fn known_name(ctx: &Ctx, m: &ModState, name: &str) -> bool {
    matches!(name, "dart" | "dartx" | "t$R")
        || name == crate::module::RECORD_CONSTANT_NAME
        || name == crate::module::TEAR_OFF_NAME
        || name == crate::module::INSTANTIATION_NAME
        || m.dartx_used.borrow().contains_key(name)
        || m.private_syms.borrow().contains_key(name)
        || m.const_slots.borrow().contains_key(name)
        || ctx.libs.iter().any(|l| l.js_var == name)
}

/// Whether every free identifier of the JavaScript expression `code` is a
/// keyword literal or satisfies `known`. Property names (after `.`) and the
/// keys of object literals (`{a: …}`, `, b: …`) are not free names; string
/// literals are skipped; a template literal with a substitution, or any
/// unexpected character, makes the text not closed.
fn closed(code: &str, known: &dyn Fn(&str) -> bool) -> bool {
    let b = code.as_bytes();
    let mut i = 0;
    // The last significant character before the current token.
    let mut prev: u8 = b'(';
    while i < b.len() {
        let c = b[i];
        match c {
            b' ' | b'\t' | b'\n' | b'\r' => {
                i += 1;
                continue;
            }
            b'"' | b'\'' | b'`' => {
                i += 1;
                while i < b.len() && b[i] != c {
                    if b[i] == b'\\' {
                        i += 1;
                    } else if c == b'`' && b[i] == b'$' && b.get(i + 1) == Some(&b'{') {
                        return false;
                    }
                    i += 1;
                }
                if i >= b.len() {
                    return false;
                }
                i += 1;
                prev = b'"';
                continue;
            }
            b'0'..=b'9' => {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_')
                {
                    i += 1;
                }
                prev = b'0';
                continue;
            }
            c if c.is_ascii_alphabetic() || c == b'_' || c == b'$' => {
                let start = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$')
                {
                    i += 1;
                }
                let word = &code[start..i];
                let mut j = i;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                let key = matches!(prev, b'{' | b',') && b.get(j) == Some(&b':');
                let free = prev != b'.' && !key;
                if free
                    && !matches!(word, "new" | "void" | "true" | "false" | "null")
                    && !known(word)
                {
                    return false;
                }
                prev = b'a';
                continue;
            }
            // A slot was only given to a closed text.
            b'(' if slot_prefix(&code[i..]).is_some() => {
                let Some(close) = matching_paren(b, i) else {
                    return false;
                };
                i = close + 1;
                prev = b')';
            }
            b'.' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b',' | b':' | b'?' | b'-' | b'+'
            | b'!' | b'=' | b'>' | b'<' | b'&' | b'|' | b'*' | b'/' | b'%' | b'^' | b'~' => {
                // `?.` reads a property too.
                prev = if c == b'?' && b.get(i + 1) == Some(&b'.') {
                    i += 1;
                    b'.'
                } else {
                    c
                };
                i += 1;
            }
            _ => return false,
        }
    }
    true
}

/// Removes from `text` the declarations whose name nothing after them mentions:
/// each one is its range and its name, in the order of the text. A word inside a
/// string or the name of a property counts as a mention, which only keeps the
/// declaration. One pass over the text serves them all.
pub(crate) fn drop_unread(text: &mut String, declarations: &[(std::ops::Range<usize>, String)]) {
    let Some((first, _)) = declarations.first() else {
        return;
    };
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80;
    let mut read = vec![false; declarations.len()];
    let (bytes, mut at) = (text.as_bytes(), first.end);
    while at < bytes.len() {
        let start = at;
        while at < bytes.len() && is_word(bytes[at]) {
            at += 1;
        }
        if at > start {
            for ((range, name), read) in declarations.iter().zip(&mut read) {
                *read |= range.end <= start && name.as_bytes() == &bytes[start..at];
            }
        } else {
            at += 1;
        }
    }
    for ((range, _), _) in (declarations.iter().zip(&read).rev()).filter(|(_, read)| !**read) {
        text.replace_range(range.clone(), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lib(n: &str) -> bool {
        matches!(n, "dart" | "core" | "L$main" | "t$R" | "$length" | "K0$abc")
    }

    /// What is left of `let c = 1;`, `let d = 2;` and `after`.
    fn left(after: &str) -> String {
        let mut text = format!("before(c); let c = 1; let d = 2; {after}");
        let declarations = [(11..22, "c".to_string()), (22..33, "d".to_string())];
        drop_unread(&mut text, &declarations);
        text
    }

    #[test]
    fn a_declaration_goes_when_nothing_after_it_has_its_name() {
        assert_eq!(left("f(c$1, $c, cc, é);"), "before(c); f(c$1, $c, cc, é);");
        for read in [
            "c",
            "f(c)",
            "() => c",
            "gbind(c, T)",
            "[...c]",
            "`x${c}`",
            "éc;c",
        ] {
            let kept = format!("before(c); let c = 1; {read}");
            assert_eq!(left(read), kept, "{read}");
        }
        assert_eq!(left("f(d)"), "before(c); let d = 2; f(d)");
        assert_eq!(left("f(d, c)"), "before(c); let c = 1; let d = 2; f(d, c)");
    }

    #[test]
    fn closed_constants() {
        assert!(closed("dart.const(new L$main.P.new(1, 2))", &lib));
        assert!(closed(
            "dart.constList(t$R(\"|p\"), [1, -2.5e3, true, null])",
            &lib
        ));
        assert!(closed(
            "dart.const(new core.X.new({$y: true, name: \"a\\\"b\"}))",
            &lib
        ));
        assert!(closed(
            "dart.constMap(t$R(\"|q\"), t$R(\"|p\"), [\"a\", (K0$abc ??= x0)])",
            &|n| { lib(n) || n == "x0" }
        ));
        assert!(closed(
            "dart.const(new L$main.P.new(void 0, `plain`))",
            &lib
        ));
    }

    #[test]
    fn open_constants() {
        // A local constant, a temporary, `this`, a type parameter.
        assert!(!closed("dart.constList(t$R(\"|p\"), [k, 2])", &lib));
        assert!(!closed("dart.constList(t$R(\"|p\"), [t$0])", &lib));
        assert!(!closed("dart.const(new L$main.P.new(this.x))", &lib));
        assert!(!closed("dart.constList(T, [])", &lib));
        // A ternary branch is not an object key.
        assert!(!closed("dart.constList(t$R(\"|p\"), [true ? k : 1])", &lib));
        assert!(!closed("dart.constList(t$R(\"|p\"), [`${k}`])", &lib));
        assert!(!closed("dart.constList(t$R(\"|p\"), [\"open", &lib));
    }

    #[test]
    fn inner_slots_are_stripped() {
        let a = slot_name(1, "a");
        let b = slot_name(1, "b");
        let code = format!(
            "dart.constMap(R, S, [\"(K1$\", ({a} ??= dart.constList(T, [1])), \"b\", ({b} ??= dart.const(new L$m.P.new(\")(\"))), 'x)'])"
        );
        let mut removed = Vec::new();
        assert_eq!(
            strip_slots(&code, &mut removed),
            "dart.constMap(R, S, [\"(K1$\", dart.constList(T, [1]), \"b\", dart.const(new L$m.P.new(\")(\")), 'x)'])"
        );
        assert_eq!(removed, vec![a.clone(), b.clone()]);
        // The same constants in the form of `--legacy-browsers`.
        let legacy = format!(
            "dart.constMap(R, S, [\"(K1$\", ({a} || ({a} = dart.constList(T, [1]))), \"b\", ({b} || ({b} = dart.const(new L$m.P.new(\")(\")))), 'x)'])"
        );
        let mut removed = Vec::new();
        assert_eq!(
            strip_slots(&legacy, &mut removed),
            strip_slots(&code, &mut Vec::new())
        );
        assert_eq!(removed, vec![a, b]);
        // Not a slot (the name is not 12 hex digits): left alone.
        let mut none = Vec::new();
        assert_eq!(
            strip_slots("f((K1$abc ??= x))", &mut none),
            "f((K1$abc ??= x))"
        );
        assert!(none.is_empty());
    }

    #[test]
    fn slot_names_depend_on_module_and_text() {
        let a = slot_name(3, "dart.const(new L$main.P.new(1, 2))");
        assert_eq!(a, slot_name(3, "dart.const(new L$main.P.new(1, 2))"));
        assert_ne!(a, slot_name(4, "dart.const(new L$main.P.new(1, 2))"));
        assert_ne!(a, slot_name(3, "dart.const(new L$main.P.new(1, 3))"));
        assert!(a.starts_with("K3$") && a.len() == 3 + 12);
    }
}
