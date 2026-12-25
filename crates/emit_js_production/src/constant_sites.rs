//! Constant tear-offs and instantiations that a single place of the program
//! creates.
//!
//! `t$constTearOff` and `t$constInstance` (`dartforge_emit_js::module`) find
//! the one object of a constant in a table of the whole program, because the
//! same constant may be written in two libraries, or read through a constant
//! variable. Most programs have no such pair: `list.reduce(max)` and
//! `names.map(label)` make each constant in one place, whose slot
//! (`(K1$… ??= …)`, `dartforge_emit_js`'s `const_slots`) already keeps the
//! object. There the table does nothing, and this pass writes the constant
//! alone; when no use of a table is left, its function goes too.
//!
//! What it needs is on the text of the modules, all of them together:
//!
//! - the place is a slot, so it creates the object once however many times it
//!   is evaluated and however many sites share the slot;
//! - a tear-off has no other place with its key, which names the constructor
//!   and the class or alias;
//! - an instantiation differs from every other one of the program by its type
//!   arguments or by the function, as far as the text proves it. A function
//!   read from a variable may be any function, and a recipe with a type that
//!   the universe normalizes (`FutureOr`, `T?`, `Never`) may be equal to
//!   another; then the table stays.
//!
//! A program with deferred parts keeps the tables: a slot belongs to one part.
//! The arguments of a site contain unescaped `"`, so no text of a string
//! literal of the program looks like a site.

use dartforge_emit_js::module::{INSTANTIATION_NAME, TEAR_OFF_NAME};
use std::collections::HashMap;

/// A use of one of the two functions: `text[start..end]` is the whole call.
struct Site {
    body: usize,
    start: usize,
    end: usize,
    /// The slot that holds the value, or the instantiation inside it.
    slot: Option<String>,
}

/// `t$constTearOff("key", () => closure)`.
struct TearOff {
    site: Site,
    key: String,
    /// Where the closure starts (it ends one byte before the call does).
    closure: usize,
}

/// `t$constInstance(dart.gbind(function, type, …))`, each type a closed recipe
/// after [`crate::own_sdk::RTI_PREFIX`].
struct Instance {
    site: Site,
    /// The function, when the text identifies it.
    function: Option<String>,
    recipes: Vec<String>,
}

/// Writes in place the constants that only one slot creates.
pub(crate) fn write_single_constants(bodies: &mut [&mut String]) {
    let used = |bodies: &[&mut String], name: &str| bodies.iter().any(|b| b.contains(name));
    // The tear-offs last: one may be the function of an instantiation, and the
    // positions of a list are those of the text before any change.
    if used(bodies, INSTANTIATION_NAME)
        && let Some(all) = instances(bodies)
    {
        let single: Vec<bool> = all
            .iter()
            .map(|a| {
                a.site.slot.is_some()
                    && all
                        .iter()
                        .all(|b| same_place(&a.site, &b.site) || differ(a, b))
            })
            .collect();
        let cuts = all.iter().zip(single).filter(|(_, s)| *s).map(|(a, _)| {
            let open = a.site.start + INSTANTIATION_NAME.len() + 1;
            (a.site.body, a.site.start, open, a.site.end - 1, a.site.end)
        });
        unwrap_calls(bodies, cuts.collect());
        drop_unused_definition(bodies, INSTANTIATION_NAME);
    }
    if used(bodies, TEAR_OFF_NAME)
        && let Some(all) = tear_offs(bodies)
    {
        let mut by_key: HashMap<&str, Vec<&Site>> = HashMap::new();
        for a in &all {
            by_key.entry(&a.key).or_default().push(&a.site);
        }
        let cuts = all.iter().filter(|a| {
            by_key[a.key.as_str()]
                .iter()
                .all(|b| a.site.slot.is_some() && same_place(&a.site, b))
        });
        let cuts = cuts.map(|a| {
            let s = &a.site;
            (s.body, s.start, a.closure, s.end - 1, s.end)
        });
        unwrap_calls(bodies, cuts.collect());
        drop_unused_definition(bodies, TEAR_OFF_NAME);
    }
}

/// The same slot of the same module; two sites of one slot have one text.
fn same_place(a: &Site, b: &Site) -> bool {
    a.body == b.body && a.slot.is_some() && a.slot == b.slot
}

/// Whether the two instantiations are surely two constants.
fn differ(a: &Instance, b: &Instance) -> bool {
    let functions = match (&a.function, &b.function) {
        (Some(x), Some(y)) => x != y,
        _ => false,
    };
    functions
        || a.recipes.len() != b.recipes.len()
        || a.recipes
            .iter()
            .zip(&b.recipes)
            .any(|(x, y)| x != y && plain(x) && plain(y))
}

/// A recipe of interface types alone, none nullable: the universe normalizes
/// nothing in it, so another text is another type.
fn plain(recipe: &str) -> bool {
    !recipe.is_empty()
        && recipe
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_$|<>,.:".contains(&b))
}

/// The occurrences of `name(` that are not its definition.
fn uses<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.match_indices(name)
        .map(|(i, _)| i)
        .filter(move |&i| !text[..i].ends_with("var ") || !text[i + name.len()..].starts_with(" ="))
}

/// The slot `K…` of `(K… ??= ` right before `at`.
fn slot_before(text: &str, at: usize) -> Option<String> {
    let before = text[..at].strip_suffix(" ??= ")?;
    let open = before.rfind('(')?;
    let slot = &before[open + 1..];
    let (module, hash) = slot.strip_prefix('K')?.split_once('$')?;
    (!module.is_empty()
        && module.bytes().all(|b| b.is_ascii_digit())
        && hash.len() == 12
        && hash.bytes().all(|b| b.is_ascii_hexdigit()))
    .then(|| slot.to_string())
}

/// The arguments of the call whose `(` is at `open`, and the byte after its
/// `)`. `None` where the text is not made only of double-quoted strings and
/// balanced brackets.
fn arguments(text: &str, open: usize) -> Option<(Vec<(usize, usize)>, usize)> {
    let b = text.as_bytes();
    let (mut depth, mut i, mut start) = (0usize, open, open + 1);
    let mut found = Vec::new();
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while *b.get(i)? != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'\'' | b'`' => return None,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    found.push((start, i));
                    return Some((found, i + 1));
                }
            }
            b',' if depth == 1 => {
                found.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Every instantiation, or `None` if some use is not one of its form.
fn instances(bodies: &[&mut String]) -> Option<Vec<Instance>> {
    let mut all = Vec::new();
    for (body, text) in bodies.iter().enumerate() {
        for start in uses(text, INSTANTIATION_NAME) {
            let bind = start + INSTANTIATION_NAME.len();
            let call = text[bind..].strip_prefix("(dart.gbind(")?;
            let open = text.len() - call.len() - 1;
            let (found, end) = arguments(text, open)?;
            text[end..].starts_with(')').then_some(())?;
            let mut found = found.into_iter().map(|(s, e)| text[s..e].trim());
            let function = found.next()?;
            let recipes: Option<Vec<String>> = found
                .map(|a| {
                    let recipe = a.strip_prefix(crate::own_sdk::RTI_PREFIX)?;
                    let recipe = recipe.strip_prefix('"')?.strip_suffix("\", true)")?;
                    (!recipe.contains(['"', '\\'])).then(|| recipe.to_string())
                })
                .collect();
            all.push(Instance {
                site: Site {
                    body,
                    start,
                    end: end + 1,
                    slot: slot_before(text, start),
                },
                function: known_function(function),
                recipes: recipes.filter(|r| !r.is_empty())?,
            });
        }
    }
    Some(all)
}

/// What identifies the function of an instantiation in every module: the
/// property of a static or top-level function, or the key of a constructor
/// tear-off. A variable identifies nothing.
fn known_function(code: &str) -> Option<String> {
    if let Some(rest) = code.strip_prefix("dart.gFn(") {
        let name = rest.split(',').next()?;
        return name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_$.".contains(&b))
            .then(|| name.to_string());
    }
    let rest = code.strip_prefix(TEAR_OFF_NAME)?.strip_prefix("(\"")?;
    Some(rest.split_once('"')?.0.to_string())
}

/// Every constructor tear-off, or `None` if some use is not one of its form.
fn tear_offs(bodies: &[&mut String]) -> Option<Vec<TearOff>> {
    const BIND: &str = "dart.gbind(";
    let mut all = Vec::new();
    for (body, text) in bodies.iter().enumerate() {
        for start in uses(text, TEAR_OFF_NAME) {
            let open = start + TEAR_OFF_NAME.len();
            let key = text[open..].strip_prefix("(\"")?;
            let (key, _) = key.split_once('"')?;
            (key.len() == 16 && key.bytes().all(|b| b.is_ascii_hexdigit())).then_some(())?;
            let closure = open + "(\"".len() + key.len() + "\", () => ".len();
            text[..closure].ends_with("\", () => ").then_some(())?;
            // The closure may have commas of its own.
            let (_, end) = arguments(text, open)?;
            // Alone in the slot, or the function of the instantiation there.
            let outer = text[..start].strip_suffix(BIND).map(str::len);
            let outer = outer.map(|at| {
                let wrapped = text[..at].strip_suffix(&format!("{INSTANTIATION_NAME}("));
                wrapped.map_or(at, str::len)
            });
            all.push(TearOff {
                site: Site {
                    body,
                    start,
                    end,
                    slot: slot_before(text, outer.unwrap_or(start)),
                },
                key: key.to_string(),
                closure,
            });
        }
    }
    Some(all)
}

/// Leaves, of each call `text[start..end]`, only `text[from..to]`. A call
/// inside another that changes stays as it is.
fn unwrap_calls(bodies: &mut [&mut String], mut cuts: Vec<(usize, usize, usize, usize, usize)>) {
    cuts.sort_unstable();
    for (index, body) in bodies.iter_mut().enumerate() {
        let mut out = String::with_capacity(body.len());
        let mut done = 0;
        for &(_, start, from, to, end) in cuts.iter().filter(|c| c.0 == index) {
            if start < done {
                continue;
            }
            out.push_str(&body[done..start]);
            out.push_str(&body[from..to]);
            done = end;
        }
        if done > 0 {
            out.push_str(&body[done..]);
            **body = out;
        }
    }
}

/// Removes `var <name> = …;` from the modules that no longer use it.
fn drop_unused_definition(bodies: &mut [&mut String], name: &str) {
    let definition = format!("var {name} = ");
    for body in bodies.iter_mut() {
        if uses(body, name).next().is_some() {
            continue;
        }
        while let Some(at) = body.find(&definition) {
            let Some(line) = body[at..].find('\n') else {
                break;
            };
            body.replace_range(at..=at + line, "");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTANCE: &str = "var t$constInstance = function(r) { return r; };\n";
    const TEAR_OFF: &str = "var t$constTearOff = function(k, f) { return f(); };\n";
    const KEY: &str = "0123456789abcdef";

    fn run(texts: &[&str]) -> Vec<String> {
        let mut texts: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
        write_single_constants(&mut texts.iter_mut().collect::<Vec<_>>());
        texts
    }

    fn bind(function: &str, recipe: &str) -> String {
        let eval = crate::own_sdk::RTI_PREFIX;
        format!("dart.gbind({function}, {eval}\"{recipe}\", true))")
    }

    fn instance(slot: &str, function: &str, recipe: &str) -> String {
        let bind = bind(function, recipe);
        format!("(K{slot} ??= t$constInstance({bind}));\n")
    }

    fn plain_bind(slot: &str, function: &str, recipe: &str) -> String {
        format!("(K{slot} ??= {});\n", bind(function, recipe))
    }

    const TOP: &str =
        "dart.gFn(L$a.top, t$R(\"0^(0^)\"), dart.constList(t$R(\"@\"), [t$R(\"@\")]))";
    const ONE: &str = "1$000000000001";
    const TWO: &str = "1$000000000002";

    #[test]
    fn one_slot_needs_no_table() {
        let text = [
            instance(ONE, TOP, "|a"),
            instance(ONE, TOP, "|a"),
            instance(TWO, TOP, "|b"),
        ]
        .concat();
        assert_eq!(
            run(&[&format!("{INSTANCE}{text}")]),
            [[
                plain_bind(ONE, TOP, "|a"),
                plain_bind(ONE, TOP, "|a"),
                plain_bind(TWO, TOP, "|b"),
            ]
            .concat()]
        );
    }

    #[test]
    fn constants_that_may_be_equal_keep_the_table() {
        let pairs = [
            // The function comes from a constant variable.
            (instance(ONE, TOP, "|a"), instance(TWO, "L$a.copy", "|a")),
            // Types that may normalize to one.
            (instance(ONE, TOP, "|a?"), instance(TWO, TOP, "|a/")),
            // No slot: it may be created twice.
            (
                instance(ONE, TOP, "|a"),
                format!("f(t$constInstance({}));\n", bind(TOP, "|a")),
            ),
            // A use of another form says nothing.
            (
                instance(ONE, TOP, "|a"),
                "x.t$constInstance(1);\n".to_string(),
            ),
        ];
        for (a, b) in pairs {
            let text = format!("{INSTANCE}{a}{b}");
            assert_eq!(run(&[&text]), [text]);
            // Nor in two modules.
            let (a, b) = (format!("{INSTANCE}{a}"), format!("{INSTANCE}{b}"));
            assert_eq!(run(&[&a, &b]), [a, b]);
        }
    }

    #[test]
    fn a_module_without_uses_loses_the_function() {
        let (a, b) = (
            instance(ONE, "L$a.copy", "|a"),
            instance(TWO, "L$a.other", "|b"),
        );
        let again = instance("2$000000000001", "L$a.copy", "|a");
        let found = run(&[&format!("{INSTANCE}{a}{b}"), &format!("{INSTANCE}{again}")]);
        assert_eq!(
            found,
            [
                format!("{INSTANCE}{a}{}", plain_bind(TWO, "L$a.other", "|b")),
                format!("{INSTANCE}{again}"),
            ]
        );
    }

    #[test]
    fn tear_offs_by_key() {
        let closure = "dart.gFn((T, a) => new L$a.P.new(T, \")(\"), t$R(\"|p\"))";
        let call = format!("t$constTearOff(\"{KEY}\", () => {closure})");
        let alone = format!("{TEAR_OFF}(K{ONE} ??= {call});\n");
        assert_eq!(run(&[&alone]), [format!("(K{ONE} ??= {closure});\n")]);
        // As the function of the only instantiation.
        let bound = format!("{INSTANCE}{TEAR_OFF}{}", instance(ONE, &call, "|a"));
        assert_eq!(run(&[&bound]), [plain_bind(ONE, closure, "|a")]);
        // Two instantiations of it are equal only over one function.
        let two = [instance(ONE, &call, "|a"), instance(TWO, &call, "|b")].concat();
        let kept = [plain_bind(ONE, &call, "|a"), plain_bind(TWO, &call, "|b")].concat();
        assert_eq!(
            run(&[&format!("{INSTANCE}{TEAR_OFF}{two}")]),
            [format!("{TEAR_OFF}{kept}")]
        );
        // Outside a slot, or twice in one, it may be created twice.
        for text in [
            format!("{TEAR_OFF}return {call};\n"),
            format!("{TEAR_OFF}(K{ONE} ??= dart.constList(t$R(\"|l\"), [{call}, {call}]));\n"),
        ] {
            assert_eq!(run(&[&text]), [text]);
        }
    }
}
