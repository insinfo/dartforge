//! Production profile with the SDK compiled through our own pipeline
//! (`docs/JS-PRODUCAO-SDK-PROPRIO.md`).
//!
//! The final file is the *bootstrap* (`dart`, namespaces, `dartx`), the SDK
//! module emitted by the SDK mode of `crates/emit_js` and the program's
//! modules, as in the old path — but without a single byte of `dart_sdk.js`.
//!
//! There is a single closed world, with the SDK inside it (§4 of the
//! specification): what the emitter writes without it being in the AST
//! (`dart.fn`, `JSArray.of`, `dart.str`…) is found by the text verifier and
//! comes back as a root, until the fixed point.

use crate::{Options, Production, WorldReport, bundle, filter, minify, verify};
use dartforge_elements::model::{ClassId, Element, FunctionElementId, LibraryId, VariableId};
use dartforge_emit_js::EmittedWithSdk;
use dartforge_world::World;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::time::{Duration, Instant};

/// `registerExtension` tags that are **JavaScript built-in** types: the value
/// (`"olá"`, `42`, `[]`, a function) becomes a Dart instance through the tag,
/// without any name in the program. They are roots, like the impacts of
/// `js_backend/backend_impact.dart` in dart2js.
const BUILTIN_TAGS: &[&str] = &[
    "Object",
    "String",
    "Number",
    "Boolean",
    "Array",
    "Function",
    "Symbol",
    "BigInt",
    "Error",
    "TypeError",
    "RangeError",
];

/// Initial roots: `main`, `core.Object` and the classes of the built-in tags.
/// The rest comes from the fixed point with the text.
fn roots(
    a: &dartforge_emit_js::Analysis<'_>,
    e: &dartforge_world::WorldInput<'_>,
) -> dartforge_world::Roots {
    let mut r = dartforge_world::Roots::default();
    if let (Some(lib), Some(sym)) = (a.program.entry, a.interner.lookup("main"))
        && let Some(Element::Function(f)) = a
            .program
            .library(lib)
            .exported
            .get(&sym)
            .and_then(|b| b.getter)
    {
        r.functions.push(f);
    }
    // With the `Object` members as selectors (`dartforge_world`'s
    // `object_selectors`), `core.Object` is instantiated by `Object()` or by
    // the foreign gate, not as a root.
    let object_root = std::env::var("DARTFORGE_JSPROD_OBJECT_SELECTORS").is_ok_and(|v| v == "0");
    if object_root
        && let (Some(core), Some(sym)) = (a.program.core, a.interner.lookup("Object"))
        && let Some(Element::Class(c)) = a
            .program
            .library(core)
            .declared
            .get(&sym)
            .and_then(|b| b.getter)
    {
        r.instantiated_classes.push(c);
    }
    // The interceptors of JavaScript's errors wait until an exception can
    // reach Dart code (`dartforge_world::Roots::js_error_classes`).
    let errors_gate = std::env::var("DARTFORGE_JSPROD_JS_ERRORS_GATE").map_or(true, |v| v != "0");
    for (c, tags) in dartforge_world::native_tags(e) {
        if tags.iter().any(|t| BUILTIN_TAGS.contains(&t.as_str())) {
            if errors_gate && tags.iter().all(|t| JS_ERROR_TAGS.contains(&t.as_str())) {
                r.js_error_classes.push(c);
            } else {
                r.instantiated_classes.push(c);
            }
        }
    }
    r
}

/// The [`BUILTIN_TAGS`] of JavaScript's errors.
const JS_ERROR_TAGS: &[&str] = &["Error", "TypeError", "RangeError"];

/// JS namespace → library, for the verifier: the program's (`L$…`) and the
/// SDK's (`core`, `dart`, `dart_rti`…).
fn libraries(
    a: &dartforge_emit_js::Analysis<'_>,
    modules: &[(String, String)],
) -> HashMap<String, LibraryId> {
    let mut libs = verify::libraries_from_text(modules, a.program);
    for (i, l) in a.program.libraries.iter().enumerate() {
        let Some(n) = l.uri.strip_prefix("dart:") else {
            continue;
        };
        let var = match n {
            "_runtime" => "dart",
            "_rti" => "dart_rti",
            x => x,
        };
        libs.insert(var.to_string(), LibraryId(i as u32));
    }
    libs
}

/// What the production profile removes from the program's text before
/// checking and assembling (`docs/JS-PRODUCAO-SDK-PROPRIO.md` §6):
/// `dart.trackLibraries(…)` (registration for the debugger) and
/// `dart._checkModuleNullSafetyMode(…)` (a check between separately compiled
/// modules) — in a single file, neither has a consumer. Removed before
/// verification, the runtime functions they call leave the world too.
fn strip_unused(e: &mut EmittedWithSdk) {
    for (_, t) in e.emitted.modules.iter_mut() {
        let mut out = String::with_capacity(t.len());
        let mut skip = false;
        for line in t.split_inclusive('\n') {
            if skip {
                if line.starts_with('}') && line.trim_end().ends_with(");") {
                    skip = false;
                }
                continue;
            }
            if line.starts_with("dart._checkModuleNullSafetyMode(") {
                continue;
            }
            if line.starts_with("dart.trackLibraries(") {
                skip = !line.trim_end().ends_with(");");
                continue;
            }
            out.push_str(line);
        }
        *t = out;
    }
}

/// Without `dart:html` and its family, the world holds the runtime's DOM
/// `polyfill` (`dartforge_world::DOM_LIBRARIES`): its call in the
/// initializer of `dart.global` leaves the text too, so the verifier does
/// not bring it back.
fn strip_polyfill(
    a: &dartforge_emit_js::Analysis<'_>,
    world: &dartforge_world::World,
    e: &mut EmittedWithSdk,
) {
    let input = dartforge_world::WorldInput {
        program: a.program,
        interner: a.interner,
        table: a.table,
        outline: a.outline,
        bodies: a.bodies,
    };
    let dead = (0..a.program.functions.len())
        .map(|i| dartforge_elements::model::FunctionElementId(i as u32))
        .any(|f| dartforge_world::is_dom_polyfill(input, f) && !world.is_live_function(f));
    if !dead {
        return;
    }
    for t in [&mut e.sdk, &mut e.bootstrap] {
        if let Some(k) = t.find("dart.polyfill(globalState);") {
            t.replace_range(k..k + "dart.polyfill(globalState);".len(), "");
        }
    }
}

/// The world holds the functions for the texts of objects that the program
/// cannot have (`dartforge_world::held_text`): each use, `dart.isForeignObject(x)
/// ? dart.foreign…(…) : …` or `_native_typed_data.isNativeData(x) || …`, leaves
/// the text too. A use of another form stays and the verifier brings its
/// functions back.
fn strip_held_texts(
    a: &dartforge_emit_js::Analysis<'_>,
    world: &dartforge_world::World,
    e: &mut EmittedWithSdk,
) {
    use dartforge_world::HeldText;
    let input = dartforge_world::WorldInput {
        program: a.program,
        interner: a.interner,
        table: a.table,
        outline: a.outline,
        bodies: a.bodies,
    };
    let held: Vec<HeldText> = (0..a.program.functions.len())
        .map(|i| dartforge_elements::model::FunctionElementId(i as u32))
        .filter(|f| !world.is_live_function(*f))
        .filter_map(|f| dartforge_world::held_text(input, f))
        .collect();
    for (kind, test, value) in [
        (HeldText::ForeignObject, FOREIGN_TEST, "dart.foreign"),
        (
            HeldText::ForeignObject,
            "dart.isObjectOfPrimitive(",
            "dart.foreign",
        ),
        (
            HeldText::ReadOnlyView,
            "_native_typed_data.isReadOnlyView(",
            "_native_typed_data.readOnlyView",
        ),
        (HeldText::NativeData, "_native_typed_data.isNativeData(", ""),
    ] {
        if held.contains(&kind) {
            for t in [&mut e.sdk, &mut e.bootstrap] {
                *t = without_held_text(t, test, value);
            }
        }
    }
}

const FOREIGN_TEST: &str = "dart.isForeignObject(";

/// `text` without each `<test>x) ? <value>…(…) : `, and without the parentheses
/// of the whole when only a name remains in them; without each `<test>x) || ` if
/// `value` is empty.
fn without_held_text(text: &str, test: &str, value: &str) -> String {
    let name = |s: &str| {
        s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_$".contains(c))
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(test) {
        let (before, from) = rest.split_at(i);
        out.push_str(before);
        if value.is_empty()
            && let Some((argument, after)) = from[test.len()..].split_once(") || ")
            && name(argument)
        {
            rest = after;
            continue;
        }
        let end = (from[test.len()..].split_once(") ? "))
            .filter(|_| !value.is_empty())
            .filter(|(argument, _)| name(argument))
            .and_then(|(_, call)| call.strip_prefix(value)?.split_once('('))
            .filter(|(function, _)| name(function))
            .and_then(|(_, call)| call.split_once(") : "))
            .filter(|(argument, _)| name(argument));
        if let Some((_, after)) = end {
            rest = after;
            if out.ends_with(" (")
                && let Some((alone, after)) = after.split_once(')')
                && name(alone)
            {
                out.pop();
                out.push_str(alone);
                rest = after;
            }
        } else {
            out.push_str(test);
            rest = &from[test.len()..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod held_text_tests {
    #[test]
    fn only_the_form_of_the_patches_leaves_the_text() {
        let strip = |t| super::without_held_text(t, super::FOREIGN_TEST, "dart.foreign");
        assert_eq!(
            strip("return dart.isForeignObject(o) ? dart.foreignSafeText(o) : x(o);"),
            "return x(o);"
        );
        assert_eq!(
            strip("a = dart.isForeignObject(this) ? dart.foreignRuntimeType() : b;"),
            "a = b;"
        );
        assert_eq!(
            super::without_held_text(
                "a = dart.isObjectOfPrimitive(this) ? dart.foreignObjectType() : b;",
                "dart.isObjectOfPrimitive(",
                "dart.foreign",
            ),
            "a = b;"
        );
        assert_eq!(
            strip("a + (dart.isForeignObject(o) ? dart.foreignTypeName(o) : b) + c"),
            "a + b + c"
        );
        assert_eq!(
            super::without_held_text("if (d.is(o) || h.T.is(o)) {}", "d.is(", ""),
            "if (h.T.is(o)) {}"
        );
        for kept in [
            "if (dart.isForeignObject(o)) f();",
            "dart.isForeignObject(f(o)) ? dart.foreignSafeText(o) : b",
            "dart.isForeignObject = function isForeignObject(obj) {",
        ] {
            assert_eq!(strip(kept), kept);
        }
    }
}

/// The names whose signature entries the runtime may read.
#[derive(Default)]
struct SignatureNames {
    /// Passed to dynamic dispatch or to a *tear-off*.
    names: HashSet<String>,
    /// Torn off through the `dartx` symbol (`dart.bind(o, $name)`): also in
    /// `names`.
    symbols: HashSet<String>,
}

/// The code of one module with its chunks (`//@dartforge:` markers, at the
/// start of a line) in the order of their units, the initial one first, and
/// the units after it that have code; `None` when it has no marker.
fn regroup(text: &str, units: &dartforge_world::Units) -> Option<(String, Vec<u32>)> {
    const MARKER: &str = "//@dartforge:";
    if !text.contains(MARKER) {
        return None;
    }
    let mut chunks: std::collections::BTreeMap<u32, String> = Default::default();
    let unit_of = |node: &str| {
        let id = node
            .get(1..)
            .and_then(|s| s.parse().ok())
            .unwrap_or(u32::MAX);
        match node.as_bytes().first() {
            Some(b'c') => units.class(ClassId(id)),
            Some(b'f') => units.function(FunctionElementId(id)),
            Some(b'v') => units.variable(VariableId(id)),
            _ => 0,
        }
    };
    let add = |chunks: &mut std::collections::BTreeMap<u32, String>, u: u32, code: &str| {
        push_with_classes(chunks.entry(u).or_default(), code, |c| {
            units.finds(u, units.class(c))
        });
    };
    let mut current = vec![0u32];
    let mut from = 0;
    let mut search = 0;
    while let Some(i) = text[search..].find(MARKER).map(|i| search + i) {
        let line_end = text[i..].find('\n').map_or(text.len(), |n| i + n + 1);
        search = line_end;
        if i > 0 && text.as_bytes()[i - 1] != b'\n' {
            continue;
        }
        if from < i {
            for &u in &current {
                add(&mut chunks, u, &text[from..i]);
            }
        }
        from = line_end;
        let marker = text[i + MARKER.len()..line_end].trim_end();
        // `o`, one half of a getter and setter pair, and `b`, both
        // (`push_accessor_pair`, `emit_js/src/module.rs`).
        let pair = marker
            .get(1..)
            .and_then(|s| s.split_once(','))
            .map(|(a, b)| (unit_of(a), unit_of(b)));
        current = match (marker.as_bytes().first(), pair) {
            (Some(b'o'), Some((a, b))) if a == 0 && b != 0 => vec![0],
            (Some(b'o'), Some(_)) => Vec::new(),
            (Some(b'b'), Some((a, b))) if a == b => vec![a],
            (Some(b'b'), Some((a, b))) => [a, b].into_iter().filter(|&u| u != 0).collect(),
            _ => vec![unit_of(marker)],
        };
    }
    if from < text.len() {
        for &u in &current {
            add(&mut chunks, u, &text[from..]);
        }
    }
    let mut out = chunks.remove(&0).unwrap_or_default();
    let mut used = Vec::new();
    for (u, chunk) in chunks {
        if chunk.trim().is_empty() {
            continue;
        }
        used.push(u);
        out.push_str(&format!("//@dartforge:unit {u}\n"));
        out.push_str(&chunk);
    }
    Some((out, used))
}

/// `code` after `out`, without the marks of its classes
/// (`dartforge_emit_js::module::CLASS_MARK`). A class whose unit may not be
/// loaded there (`found` is false) has no object until it is, so its test is
/// false: `o instanceof C` becomes `o instanceof (C || $__dfp)`. That function of
/// the loader ([`crate::parts::REGISTER`]) is never called with `new`, so no
/// object passes. `dart2js` writes the same test without the class
/// (`hasOnlyNonDeferredImportPathsToClass`, `js_backend/specialized_checks.dart`).
fn push_with_classes(out: &mut String, code: &str, found: impl Fn(ClassId) -> bool) {
    use dartforge_emit_js::module::{CLASS_MARK, CLASS_MARK_END};
    let (start, end) = CLASS_MARK;
    let mut rest = code;
    while let Some((before, marked)) = rest.split_once(start) {
        let Some((id, marked)) = marked.split_once(end) else {
            break;
        };
        let Some((class, after)) = marked.split_once(CLASS_MARK_END) else {
            break;
        };
        out.push_str(before);
        if id.parse().is_ok_and(|id| found(ClassId(id))) {
            out.push_str(class);
        } else {
            out.push_str(&format!("({class} || {})", crate::parts::REGISTER));
        }
        rest = after;
    }
    out.push_str(rest);
}

/// Groups the statements of each module by unit of the file in parts, from the
/// emitter's markers ([`dartforge_emit_js::filter::Liveness::unit_markers`]): first
/// what the initial file has, in its order, then each part after a
/// `//@dartforge:unit N` line, in the same scope (the module's constants and
/// aliases are shared). The element markers go away.
///
/// With parts (`parts.rs`), each `dart.loadLibrary(library, prefix, "")` then
/// receives, in its third argument, the parts of its import that have code:
/// a part runs after the parts with more imports, which are the ones its code
/// may cite (what a unit's code reaches, every import that reaches the unit
/// also reaches).
fn group_by_unit(modules: &mut [(String, String)], units: &dartforge_world::Units) {
    // Each module apart, on the threads of the emission.
    let jobs = dartforge_elements::parallel::jobs();
    let grouped =
        dartforge_elements::parallel::map(jobs, modules, |(_, text)| regroup(text, units));
    let mut with_code: HashSet<u32> = HashSet::default();
    for ((_, text), grouped) in modules.iter_mut().zip(grouped) {
        if let Some((out, used)) = grouped {
            *text = out;
            with_code.extend(used);
        }
    }
    if with_code.is_empty() || !crate::parts::enabled() {
        return;
    }
    let mut calls: Vec<(String, String)> = Vec::new();
    for (k, key) in units.imports.iter().enumerate() {
        let Some((library, prefix)) = key.rsplit_once("::") else {
            continue;
        };
        let mut list: Vec<u32> = (1..=units.sets.len() as u32)
            .filter(|u| with_code.contains(u) && units.sets[*u as usize - 1].contains(&(k as u32)))
            .collect();
        if list.is_empty() {
            continue;
        }
        list.sort_by_key(|u| (std::cmp::Reverse(units.sets[*u as usize - 1].len()), *u));
        let lit = dartforge_emit_js::js::string_literal;
        let call = format!("dart.loadLibrary({}, {}, ", lit(library), lit(prefix));
        let parts = list
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        calls.push((format!("{call}\"\")"), format!("{call}{})", lit(&parts))));
    }
    for (_, text) in modules.iter_mut() {
        if !text.contains("dart.loadLibrary(") {
            continue;
        }
        for (from, to) in &calls {
            if text.contains(from.as_str()) {
                *text = text.replace(from.as_str(), to);
            }
        }
    }
}

/// Writes, for each element live in `world`, the unit the file in parts would
/// give it: `main` when the world of the initial file reaches it (the deferred
/// accesses not traversed, `Computation::split_deferred`), otherwise the
/// deferred imports (`library::prefix`) whose entries reach it. One line per
/// element: kind, library, class, name, unit.
fn write_units(
    a: &dartforge_emit_js::Analysis<'_>,
    input: dartforge_world::WorldInput<'_>,
    opm: dartforge_world::Options,
    roots: &dartforge_world::Roots,
    world: &World,
    computation: &dartforge_world::Computation<'_>,
    file: &str,
) -> Result<(), String> {
    let p = a.program;
    let mut initial = dartforge_world::Computation::with_basis(input, computation.basis(), opm);
    initial.split_deferred();
    initial.seed(roots);
    let initial = initial.world();
    let t = Instant::now();
    let units = computation.units(&initial);
    crate::timing::add("units of the parts", t.elapsed());
    let label = |u: u32| -> String {
        if u == 0 {
            return "main".into();
        }
        (units.sets[u as usize - 1].iter())
            .map(|&k| units.imports[k as usize].as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let unit = |u: u32| label(u);
    let name = |s| a.interner.resolve(s);
    let mut out = String::new();
    for (i, f) in p.functions.iter().enumerate() {
        let id = FunctionElementId(i as u32);
        if world.is_live_function(id) {
            let class = f.class.map_or("", |c| name(p.class(c).name));
            let u = unit(units.function(id));
            out.push_str(&format!(
                "function\t{}\t{class}\t{}\t{u}\n",
                p.library(f.library).uri,
                name(f.name)
            ));
        }
    }
    for (i, v) in p.variables.iter().enumerate() {
        let id = VariableId(i as u32);
        if world.is_live_variable(id) {
            let class = v.class.map_or("", |c| name(p.class(c).name));
            let u = unit(units.variable(id));
            out.push_str(&format!(
                "variable\t{}\t{class}\t{}\t{u}\n",
                p.library(v.library).uri,
                name(v.name)
            ));
        }
    }
    for (i, c) in p.classes.iter().enumerate() {
        let id = ClassId(i as u32);
        if world.class_level(id) != dartforge_world::ClassLevel::Dead {
            let u = unit(units.class(id));
            out.push_str(&format!(
                "class\t{}\t\t{}\t{u}\n",
                p.library(c.library).uri,
                name(c.name)
            ));
        }
    }
    std::fs::write(file, out).map_err(|e| format!("{file}: {e}"))
}

/// The [`dynamic_names`] of an emission.
fn names_of(e: &EmittedWithSdk, jobs: usize) -> SignatureNames {
    let texts: Vec<&str> = (e.emitted.modules.iter().map(|(_, t)| t.as_str()))
        .chain([e.sdk.as_str()])
        .collect();
    let mut out = dynamic_names([]);
    for names in dartforge_elements::parallel::map(jobs, &texts, |t| dynamic_names([*t])) {
        out.extend(names);
    }
    out
}

/// Which signature entries a [`fixed_point`] emits.
enum Signatures<'s> {
    /// Every one.
    All,
    /// Those of the given names.
    Of(&'s SignatureNames),
    /// Those of the names the emitted text itself passes, found with the
    /// roots: the least set that covers them.
    Found,
}

impl SignatureNames {
    fn is_subset(&self, other: &SignatureNames) -> bool {
        self.names.is_subset(&other.names) && self.symbols.is_subset(&other.symbols)
    }
    fn extend(&mut self, other: SignatureNames) {
        self.names.extend(other.names);
        self.symbols.extend(other.symbols);
    }
}

/// Member names that the text passes to dynamic dispatch or to a *tearoff*
/// (`dsend`/`dgsend`/`dload`/`dput`/`bind` and the `Repl` variants): the
/// literal strings, the private symbols (`var x = dart.privateName(L,
/// "_n")` used as an argument) and, for `bind`, the extension symbols
/// (`var $n = dartx.n` or `dartx.n` itself), which also go into
/// [`SignatureNames::symbols`].
fn dynamic_names<'t>(texts: impl IntoIterator<Item = &'t str>) -> SignatureNames {
    // The runtime may invoke an object's `call` after loading a getter or
    // field. User text only names that getter, so its selectors cannot prove
    // the call signature dead. The world already retains callable bodies.
    let mut out = HashSet::from_iter(["call".to_string()]);
    let mut symbols: HashSet<String> = HashSet::default();
    for t in texts {
        let (r, w) = crate::sdk::signature_selectors_by_kind(t);
        out.extend(r);
        out.extend(w);
        let mut privates: HashMap<&str, &str> = HashMap::default();
        let mut extension: HashMap<&str, &str> = HashMap::default();
        for line in t.lines() {
            let Some(r) = line.strip_prefix("var ") else {
                continue;
            };
            if let Some((var, rest)) = r.split_once(" = dartx.")
                && let Some(name) = rest.strip_suffix(';')
            {
                extension.insert(var, name);
                continue;
            }
            let Some((var, rest)) = r.split_once(" = dart.privateName(") else {
                continue;
            };
            let Some(q) = rest.find('"') else { continue };
            let rest = &rest[q + 1..];
            let Some(end) = rest.find('"') else { continue };
            privates.insert(var, &rest[..end]);
        }
        let b = t.as_bytes();
        for (p, _) in t.match_indices('(') {
            let mut i = p;
            while i > 0
                && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'$')
            {
                i -= 1;
            }
            let position = match &t[i..p] {
                "dsend" | "dload" | "dput" | "bind" | "dsendRepl" | "dloadRepl" | "dputRepl" => 1,
                "dgsend" | "dgsendRepl" => 2,
                _ => continue,
            };
            // The argument at the requested position, up to the comma at
            // depth zero.
            let mut j = p + 1;
            let mut arg = 0;
            let mut depth = 0i32;
            let mut start = j;
            while j < b.len() {
                match b[j] {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' if depth == 0 => break,
                    b')' | b']' | b'}' => depth -= 1,
                    b',' if depth == 0 => {
                        if arg == position {
                            break;
                        }
                        arg += 1;
                        start = j + 1;
                    }
                    _ => {}
                }
                j += 1;
            }
            if arg == position {
                let a = t[start..j].trim();
                let symbol = extension
                    .get(a)
                    .copied()
                    .or_else(|| a.strip_prefix("dartx."));
                if let Some(n) = symbol.filter(|_| &t[i..p] == "bind") {
                    out.insert(n.to_string());
                    symbols.insert(n.to_string());
                } else if let Some(n) = privates.get(a) {
                    out.insert(n.to_string());
                } else if a.len() >= 2
                    && (a.starts_with('"') && a.ends_with('"')
                        || a.starts_with('\'') && a.ends_with('\''))
                {
                    // Operators (`dsend(a, "+", [b])`), which extraction by
                    // identifier does not accept, and the program's private
                    // names (`"_n$1c"` → `_n`).
                    let s = &a[1..a.len() - 1];
                    out.insert(
                        dartforge_emit_js::dart_name_of_private(s)
                            .unwrap_or(s)
                            .to_string(),
                    );
                }
            }
        }
    }
    SignatureNames {
        names: out,
        symbols,
    }
}

/// `DARTFORGE_JSPROD_WHY=name`: each function (of the program or of the SDK)
/// with that name, whether it is live, its owner class and that class's
/// level, and whether the selector is live for it.
fn diagnose(a: &dartforge_emit_js::Analysis<'_>, world: &dartforge_world::World, target: &str) {
    let p = a.program;
    for (i, f) in p.functions.iter().enumerate() {
        if a.interner.resolve(f.name) != target {
            continue;
        }
        let fid = dartforge_elements::model::FunctionElementId(i as u32);
        let owner = f
            .class
            .map(|c| {
                format!(
                    "{} [{:?}] selector={}",
                    a.interner.resolve(p.class(c).name),
                    world.class_level(c),
                    world.selector_live_for(p, target, c)
                )
            })
            .unwrap_or_default();
        eprintln!(
            "[jsprod] {}::{target} live={} {owner} cause={:?}",
            p.library(f.library).uri,
            world.is_live_function(fid),
            world.function_cause(fid)
        );
        eprintln!(
            "[jsprod]   chain: {}",
            cause_chain(a, world, world.function_cause(fid))
        );
    }
    for (i, c) in p.classes.iter().enumerate() {
        if a.interner.resolve(c.name) == target {
            let cid = dartforge_elements::model::ClassId(i as u32);
            eprintln!(
                "[jsprod] class {}::{target} [{:?}] chain: {}",
                p.library(c.library).uri,
                world.class_level(cid),
                cause_chain(a, world, world.class_cause(cid))
            );
        }
    }
}

/// The chain of liveness causes, from an element up to a root (diagnostics).
fn cause_chain(
    a: &dartforge_emit_js::Analysis<'_>,
    world: &dartforge_world::World,
    mut cause: Option<dartforge_world::Cause>,
) -> String {
    use dartforge_world::Cause;
    let p = a.program;
    let mut out = Vec::new();
    let mut seen = HashSet::default();
    while let Some(c) = cause {
        if !seen.insert(format!("{c:?}")) || out.len() > 40 {
            out.push("…".to_string());
            break;
        }
        let (label, next) = match c {
            Cause::Root => ("root".to_string(), None),
            Cause::Function(f) => {
                let e = p.function(f);
                let owner = e
                    .class
                    .map(|c| format!("{}.", a.interner.resolve(p.class(c).name)))
                    .unwrap_or_default();
                (
                    format!("{owner}{}", a.interner.resolve(e.name)),
                    world.function_cause(f),
                )
            }
            Cause::Variable(v) => (
                format!("var {}", a.interner.resolve(p.variable(v).name)),
                world.variable_cause(v),
            ),
            Cause::Class(k) => (
                format!("class {}", a.interner.resolve(p.class(k).name)),
                world.class_cause(k),
            ),
        };
        out.push(label);
        cause = next;
    }
    out.join(" <- ")
}

/// A converged phase: the emission and the recipe ids it used.
type Converged = (
    EmittedWithSdk,
    std::sync::Arc<filter::RecipeIds>,
    Option<crate::Precomputed>,
);

/// What the world says about the elements of each library: a module whose
/// libraries kept theirs cites what it cited. A name that only became live
/// as a selector, a short id that changed or a constant another library
/// folds are not in it, which is why a phase only ends in a whole emission.
fn liveness_by_library(a: &dartforge_emit_js::Analysis<'_>, world: &World) -> Vec<u64> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let p = a.program;
    let mut out: Vec<DefaultHasher> = p.libraries.iter().map(|_| DefaultHasher::new()).collect();
    // The closures of every library check their parameters or not.
    for h in &mut out {
        world.has_javascript_callers().hash(h);
    }
    for (i, f) in p.functions.iter().enumerate() {
        let id = FunctionElementId(i as u32);
        (
            world.is_live_function(id),
            world.ctor_tearoff(id),
            world.javascript_calls(id),
        )
            .hash(&mut out[f.library.0 as usize]);
    }
    for (i, v) in p.variables.iter().enumerate() {
        world
            .is_live_variable(VariableId(i as u32))
            .hash(&mut out[v.library.0 as usize]);
    }
    for (i, c) in p.classes.iter().enumerate() {
        let id = ClassId(i as u32);
        (
            world.class_level(id) as u8,
            world.in_instance_prototype_chain(id),
        )
            .hash(&mut out[c.library.0 as usize]);
    }
    out.iter().map(Hasher::finish).collect()
}

/// Libraries whose modules stand for the program while a phase finds what
/// almost every module shows (the assumptions that do not hold, the runtime
/// helpers the world did not see): the entry's and some at even distances, so
/// that the choice depends only on the program. `None` when the program is too
/// small for a sample to save anything.
/// `DARTFORGE_JSPROD_SAMPLE=0` does without.
fn sample(program: &dartforge_elements::model::Program) -> Option<HashSet<u32>> {
    const LIBRARIES: usize = 24;
    if std::env::var("DARTFORGE_JSPROD_SAMPLE").is_ok_and(|v| v == "0") {
        return None;
    }
    let user: Vec<u32> = (program.libraries.iter().enumerate())
        .filter(|(_, l)| !l.is_sdk && !l.units.is_empty())
        .map(|(i, _)| i as u32)
        .collect();
    (user.len() >= 4 * LIBRARIES).then(|| {
        (user.iter().step_by(user.len() / LIBRARIES).copied())
            .chain(program.entry.map(|l| l.0))
            .collect()
    })
}

/// The program modules as a phase last emitted them.
#[derive(Default)]
struct Modules {
    /// What each module cites, by path.
    scans: std::collections::BTreeMap<String, verify::Scan>,
    /// [`liveness_by_library`] at the time.
    liveness: Vec<u64>,
    libraries: HashMap<String, LibraryId>,
    late_fields: bool,
}

/// One phase of the fixed point: world → filtered emission → text
/// verification. Returns the final emission, or `None` if it did not
/// converge.
///
/// A round that adds roots mostly revives the SDK, so the next ones emit only
/// the SDK and the modules whose liveness changed, and take what the others
/// cite from their last emission. When nothing is missing, a whole round
/// checks every text: the phase only ends there. The first rounds emit only the
/// SDK and a [`sample`] of the program, until the sample has nothing left to
/// tell: what it shows, the whole program shows too.
fn fixed_point(
    a: &dartforge_emit_js::Analysis<'_>,
    input: dartforge_world::WorldInput<'_>,
    op: Options,
    signatures: Signatures<'_>,
    report: &mut WorldReport,
) -> Result<Option<Converged>, String> {
    let mut roots = roots(a, &input);
    // No records at run time until the world or the text shows one
    // (`DARTFORGE_JSPROD_RECORDS_GATE=0` assumes they may exist).
    let mut opm = dartforge_world::Options {
        include_sdk: true,
        preserve_constant_conditions: false,
        without_asserts: !op.asserts,
        without_records: std::env::var("DARTFORGE_JSPROD_RECORDS_GATE").map_or(true, |v| v != "0"),
        // With the DOM alone, no value that the scripts of the page choose until
        // the world shows a member that gives one
        // (`DARTFORGE_JSPROD_HOST_VALUES_GATE=0` assumes there may be).
        without_host_values: !dartforge_emit_js::sdk_patches::host_objects()
            || a.program.has_web_library()
                && !a.program.has_interop()
                && std::env::var("DARTFORGE_JSPROD_HOST_VALUES_GATE").map_or(true, |v| v != "0"),
        // `DARTFORGE_JSPROD_LEGACY_GATE=0` assumes legacy types may exist.
        without_legacy: std::env::var("DARTFORGE_JSPROD_LEGACY_GATE").map_or(true, |v| v != "0"),
        // No function type until the text shows one
        // (`DARTFORGE_JSPROD_FUNCTIONS_GATE=0` assumes they may exist).
        without_functions: std::env::var("DARTFORGE_JSPROD_FUNCTIONS_GATE")
            .map_or(true, |v| v != "0"),
        // No function type as a subtype-test target until the text shows
        // one (`DARTFORGE_JSPROD_FUNCTION_TARGETS_GATE=0` assumes there may
        // be).
        without_function_targets: std::env::var("DARTFORGE_JSPROD_FUNCTION_TARGETS_GATE")
            .map_or(true, |v| v != "0"),
        // No generic function type until the text shows one
        // (`DARTFORGE_JSPROD_GENERIC_FUNCTIONS_GATE=0` assumes there may be).
        without_generic_functions: std::env::var("DARTFORGE_JSPROD_GENERIC_FUNCTIONS_GATE")
            .map_or(true, |v| v != "0"),
        // No dynamic call with named arguments until the text shows one
        // (`DARTFORGE_JSPROD_DYNAMIC_NAMED_GATE=0` assumes they may exist).
        without_dynamic_named: std::env::var("DARTFORGE_JSPROD_DYNAMIC_NAMED_GATE")
            .map_or(true, |v| v != "0"),
    };
    let constants = dartforge_world::Constants::new(input, !op.asserts);
    constants.set_omit_implicit_checks(op.omit_implicit_checks);
    constants.set_without_records(opm.without_records);
    constants.set_without_host_values(opm.without_host_values);
    constants.set_without_legacy(opm.without_legacy);
    constants.set_without_dynamic_named(opm.without_dynamic_named);
    constants.set_without_functions(opm.without_functions);
    constants.set_without_function_targets(opm.without_function_targets);
    constants.set_without_generic_functions(opm.without_generic_functions);
    let runtime_equals = a
        .program
        .libraries
        .iter()
        .position(|l| l.uri == "dart:_runtime")
        .and_then(|l| {
            match a
                .program
                .library(LibraryId(l as u32))
                .declared
                .get(&a.interner.lookup("equals")?)?
                .getter?
            {
                Element::Function(f) => Some(f),
                _ => None,
            }
        });
    let identity_hash = a.program.core.and_then(|core| {
        match a
            .program
            .library(core)
            .declared
            .get(&a.interner.lookup("identityHashCode")?)?
            .getter?
        {
            Element::Function(f) => Some(f),
            _ => None,
        }
    });
    // The shortened named keys the text's function types cite: the
    // printer translates them (`JS_GET_FLAG('NAMED_SOURCE_NAMES')`).
    let mut named_source_keys: Option<std::collections::BTreeSet<String>> = None;
    let max_rounds: usize = std::env::var("DARTFORGE_JSPROD_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40)
        .max(1);
    let trace = std::env::var("DARTFORGE_JSPROD_TRACE").is_ok();
    // The engine stays alive between rounds: each one only adds roots.
    let mut computation = dartforge_world::Computation::new(input, opm);
    // The graph of uses the units of the file in parts come from
    // (`docs/JS-PRODUCAO-TAMANHO.md` §24), only when there is a deferred import.
    let record_edges = defers(a);
    if record_edges {
        computation.record_edges();
    }
    // `DARTFORGE_JSPROD_PARTIAL_ROUNDS=0` emits every module in every round.
    let partial = std::env::var("DARTFORGE_JSPROD_PARTIAL_ROUNDS").map_or(true, |v| v != "0");
    let mut kept: Option<Modules> = None;
    let mut sampled = sample(a.program);
    let mut emissions = dartforge_emit_js::Emissions::default();
    let jobs = dartforge_elements::parallel::jobs();
    let mut found = match signatures {
        Signatures::Found => Some(dynamic_names([])),
        _ => None,
    };
    let slots = dartforge_emit_js::static_slots::StaticSlots::new(a.program, a.interner);
    // `DARTFORGE_JSPROD_ENTRY_CHECKS=all` checks the parameters of every function of
    // the program, to prove that no right call throws; `0` checks none.
    let entry_checks = match dartforge_elements::env_switch!("DARTFORGE_JSPROD_ENTRY_CHECKS") {
        Some("0") => filter::EntryChecks::None,
        Some("all") => filter::EntryChecks::Every,
        _ => filter::EntryChecks::Exposed,
    };
    for round in 1..=max_rounds {
        let t = Instant::now();
        computation.seed(&roots);
        let mut world = computation.world();
        let records = opm.without_records && world.records_seen();
        let host_values = opm.without_host_values
            && dartforge_emit_js::sdk_patches::host_objects()
            && world.host_values_seen();
        if records || host_values {
            // The assumption failed: the branches the world skipped are needed,
            // so it starts over with them. A text kept from a round before this
            // one may have the other branch, and its library the same names.
            kept = None;
            opm.without_records &= !records;
            constants.set_without_records(opm.without_records);
            opm.without_host_values &= !host_values;
            constants.set_without_host_values(opm.without_host_values);
            computation.restart(opm);
            computation.seed(&roots);
            world = computation.world();
        }
        let time = t.elapsed();
        report.world_time += time;
        crate::timing::add("fixed point: world", time);
        // The emitter folds the same `p == null` the world folded.
        constants.set_null_params(world.null_params());
        if trace {
            let names: Vec<&str> = world
                .null_params()
                .iter()
                .map(|k| a.interner.resolve(k.name))
                .collect();
            eprintln!(
                "[jsprod] round {round}: {} parameter(s) always null: {}",
                names.len(),
                names.join(", ")
            );
        }
        // `DARTFORGE_JSPROD_NAMED=0` keeps the source names.
        let named_args = if std::env::var("DARTFORGE_JSPROD_NAMED").map_or(true, |v| v != "0") {
            crate::named_args::compute(a, &world, &mut emissions)
        } else {
            None
        };
        let ids = std::sync::Arc::new(filter::RecipeIds::ranked(&world, a.program, a.interner));
        let signatures = match signatures {
            Signatures::All => None,
            Signatures::Of(names) => Some(names),
            Signatures::Found => found.as_ref(),
        };
        let shared = filter::Round {
            world: &world,
            program: a.program,
            interner: a.interner,
            stub: op.stub,
            recipe_ids: &ids,
            signatures: signatures.map(|s| &s.names),
            symbol_signatures: signatures.map(|s| &s.symbols),
            named_args: named_args.as_ref(),
            omit_implicit_checks: op.omit_implicit_checks,
            host_values: !opm.without_host_values,
            trust_primitives: op.trust_primitives,
            omit_late_names: op.omit_late_names,
            legacy_browsers: op.legacy_browsers,
            identity_hash,
            runtime_equals,
            named_source_keys: named_source_keys.as_ref(),
            rti_live: filter::rti_live(&world, a.program, a.interner),
            unit_markers: record_edges,
            entry_checks,
        };
        let ad = filter::Adapter {
            round: &shared,
            constants: Some(&constants),
        };
        // The same answers for the threads of the emission, each with memos of
        // its own.
        let settings = constants.settings();
        let with_filter = |run: &mut dyn FnMut(&dyn dartforge_emit_js::filter::Liveness)| {
            let constants = dartforge_world::Constants::with_settings(input, &settings);
            run(&filter::Adapter {
                round: &shared,
                constants: Some(&constants),
            });
        };
        let t = Instant::now();
        let liveness = liveness_by_library(a, &world);
        let last = kept.take();
        let part = match (&last, &sampled) {
            (Some(k), _) => Some(dartforge_emit_js::Part {
                libraries: (0..liveness.len())
                    .filter(|&i| liveness[i] != k.liveness[i])
                    .map(|i| i as u32)
                    .collect(),
                late_fields: k.late_fields,
            }),
            (None, Some(libraries)) => Some(dartforge_emit_js::Part {
                libraries: libraries.clone(),
                late_fields: false,
            }),
            (None, None) => None,
        };
        let mut e = a.emit_part_with_sdk(
            Some(&ad),
            part.as_ref(),
            &mut emissions,
            Some(dartforge_emit_js::Threads {
                jobs,
                filter: &with_filter,
            }),
        )?;
        // The namespace → library map comes from `trackLibraries`, which
        // `strip_unused` removes: read before.
        let mut libs = libraries(a, &e.emitted.modules);
        if let Some(k) = &last {
            libs.extend(k.libraries.iter().map(|(v, l)| (v.clone(), *l)));
        }
        strip_unused(&mut e);
        strip_polyfill(a, &world, &mut e);
        strip_held_texts(a, &world, &mut e);
        let time = t.elapsed();
        report.emit_time += time;
        crate::timing::add("fixed point: emission", time);
        let t = Instant::now();
        let sdk = format!("{}{}", e.bootstrap, e.sdk);
        // The texts of the round: the modules, the entry when it passes arguments to
        // `main` (they create a `List<String>`), and the SDK.
        let entry = Some(bundle::entry_arguments(&e.emitted.entry)).filter(|t| !t.is_empty());
        let texts: Vec<&str> = (e.emitted.modules.iter().map(|(_, t)| t.as_str()))
            .chain(entry)
            .chain([sdk.as_str()])
            .collect();
        let reader = verify::Reader::new(&libs, a.program, a.interner, &ids);
        let mut scans = reader.scan(&texts, jobs);
        let sdk_scan = scans.pop().expect("the SDK text");
        let entry_scan = entry.map(|_| scans.pop().expect("the text of the entry"));
        let mut modules = last.unwrap_or_default();
        modules
            .scans
            .extend((e.emitted.modules.iter().map(|(p, _)| p.clone())).zip(scans));
        let all: Vec<&verify::Scan> = (modules.scans.values())
            .chain(&entry_scan)
            .chain([&sdk_scan])
            .collect();
        let missing = verify::missing(&all, &libs, a.program, a.interner, &slots, &world);
        let time = t.elapsed();
        report.verify_time += time;
        crate::timing::add("fixed point: verifier", time);
        report.rounds += 1;
        report.whole_rounds += usize::from(part.is_none());
        // What the round assumed the program does not have and its text shows
        // (a signature, a rule the world did not see). The assumptions only
        // ever fall, so all those that fail fall at once and the world starts
        // over a single time.
        let shows = |test: fn(&str) -> bool| {
            dartforge_elements::parallel::map(jobs, &texts, |t| test(t))
                .into_iter()
                .any(|shown| shown)
        };
        let mut restart = false;
        if opm.without_records && shows(cites_record_recipe) {
            opm.without_records = false;
            constants.set_without_records(false);
            restart = true;
        }
        if opm.without_functions && shows(cites_function_type) {
            opm.without_functions = false;
            constants.set_without_functions(false);
            restart = true;
        }
        if opm.without_generic_functions && shows(cites_generic_function_type) {
            opm.without_generic_functions = false;
            constants.set_without_generic_functions(false);
            restart = true;
        }
        if opm.without_function_targets && shows(targets_function_type) {
            opm.without_function_targets = false;
            constants.set_without_function_targets(false);
            restart = true;
        }
        if opm.without_dynamic_named && shows(passes_dynamic_named) {
            opm.without_dynamic_named = false;
            constants.set_without_dynamic_named(false);
            restart = true;
        }
        if opm.without_legacy && shows(cites_legacy_recipe) {
            opm.without_legacy = false;
            constants.set_without_legacy(false);
            restart = true;
        }
        // A function type cites a shortened named key: the printer needs the
        // table (and its helpers, which the world folded away without it).
        let mut again = false;
        if let Some(n) = named_args.as_ref().filter(|n| !n.map.is_empty()) {
            let shortened: HashSet<&str> = n.map.values().map(String::as_str).collect();
            let mut cited = std::collections::BTreeSet::new();
            for keys in dartforge_elements::parallel::map(jobs, &texts, |t| {
                let mut keys = std::collections::BTreeSet::new();
                named_keys_in_recipes(t, &shortened, &mut keys);
                keys
            }) {
                cited.extend(keys);
            }
            if !cited.is_empty()
                && named_source_keys
                    .as_ref()
                    .is_none_or(|k| !cited.is_subset(k))
            {
                if named_source_keys.is_none() {
                    constants.set_named_source_names(true);
                    restart = true;
                }
                named_source_keys
                    .get_or_insert_with(Default::default)
                    .extend(cited);
                again = true;
            }
        }
        if restart {
            computation.restart(opm);
        }
        if restart || again {
            if trace {
                eprintln!("[jsprod] round {round}: assumptions failed, whole emission again");
            }
            continue;
        }
        report.no_element = missing.no_element.clone();
        // `DARTFORGE_JSPROD_DUMP=file`: the round's text (diagnostics).
        if let Ok(p) = std::env::var("DARTFORGE_JSPROD_DUMP") {
            let _ = std::fs::write(p, texts.join("\n"));
        }
        if trace {
            eprintln!(
                "[jsprod] round {round}: {} module(s) emitted, {} missing",
                e.emitted.modules.len(),
                missing.description.len()
            );
            for d in missing.description.iter().take(40) {
                eprintln!("[jsprod]   {d}");
            }
        }
        // The names this emission had no signature entries for.
        let grown = found.as_mut().is_some_and(|names| {
            let new = names_of(&e, jobs);
            let grown = !new.is_subset(names);
            names.extend(new);
            grown
        });
        if missing.is_empty() && (grown || part.is_some()) {
            // `kept` stays empty: the next round emits everything, or the
            // sample again with the signatures it lacked.
            if !grown {
                sampled = None;
            }
            continue;
        }
        if missing.is_empty() {
            report.stats = world.stats.clone();
            report.js_names = world.js_names.clone();
            report.named_args = named_args.clone();
            if let Ok(target) = std::env::var("DARTFORGE_JSPROD_WHY") {
                diagnose(a, &world, &target);
            }
            // `DARTFORGE_JSPROD_UNITS=file`: the unit of every live element, as
            // the file in parts would have it (`docs/JS-PRODUCAO-TAMANHO.md`
            // §24); the output does not change.
            if let Ok(file) = std::env::var("DARTFORGE_JSPROD_UNITS") {
                write_units(a, input, opm, &roots, &world, &computation, &file)?;
            }
            let mut precomputed = None;
            if record_edges {
                let t = Instant::now();
                // What the rounds kept goes before the world of the initial
                // file grows beside the names.
                drop(all);
                drop(reader);
                drop(texts);
                drop(sdk_scan);
                drop(modules);
                drop(sdk);
                drop(libs);
                drop(liveness);
                drop(missing);
                drop(std::mem::take(&mut emissions));
                drop(constants);
                // Of the engine, only the graph stays; of the final world, the
                // names already in the report.
                let basis = computation.basis();
                let graph = computation.into_graph();
                drop(world);
                // The world of the initial file (the deferred accesses
                // recorded, not traversed), while another thread computes the
                // names the minifier keeps, which only need the final world.
                // The world on this thread: it reuses the memory the rounds
                // gave back.
                let recipe_ids: &filter::RecipeIds = &ids;
                let report = &*report;
                let (names, initial) = dartforge_elements::parallel::join(
                    jobs,
                    move || {
                        let t = Instant::now();
                        let names = crate::properties::compute(
                            a,
                            &report.js_names,
                            report.named_args.as_ref().map(|n| &n.map),
                        );
                        let rti = recipe_names(a, Some(recipe_ids));
                        crate::Precomputed {
                            names,
                            rti,
                            time: t.elapsed(),
                        }
                    },
                    || {
                        let mut initial =
                            dartforge_world::Computation::with_basis(input, basis, opm);
                        initial.split_deferred();
                        initial.seed(&roots);
                        initial.world()
                    },
                );
                if let Some(graph) = graph {
                    group_by_unit(&mut e.emitted.modules, &graph.units(&initial));
                }
                drop(initial);
                crate::timing::add("units of the parts", t.elapsed().saturating_sub(names.time));
                crate::timing::add("property and recipe names", names.time);
                precomputed = Some(names);
            }
            return Ok(Some((e, ids, precomputed)));
        }
        if partial && sampled.is_none() {
            modules.liveness = liveness;
            modules.libraries = libs;
            modules.late_fields = e.late_fields;
            kept = Some(modules);
        }
        report.fixes.extend(missing.description.iter().cloned());
        roots.functions.extend(missing.functions);
        roots.variables.extend(missing.variables);
        roots.type_classes.extend(missing.classes);
        roots
            .instantiated_classes
            .extend(missing.instantiated_classes);
        roots.tearoffs.extend(missing.tearoffs);
        // The verifier gives each fix its kind (a read, or `name_=` for a
        // write): a read does not revive a setter.
        // `DARTFORGE_JSPROD_EXACT_FIXES=0` records both kinds.
        if std::env::var("DARTFORGE_JSPROD_EXACT_FIXES").map_or(true, |v| v != "0") {
            roots.exact_selectors.extend(missing.selectors);
        } else {
            roots.selectors.extend(missing.selectors);
        }
    }
    Ok(None)
}

/// Whether some library of the program has a deferred import (the file then
/// goes in parts, `parts.rs`).
pub fn defers(a: &dartforge_emit_js::Analysis<'_>) -> bool {
    (a.program.libraries.iter()).any(|l| !l.is_sdk && l.imports.iter().any(|i| i.deferred))
}

/// Whether `text` may create a function type at run time: a closure or a
/// tear-off (`dart.fn`, `dart.bind`, `dart.tbind`, `dart.gbind`, the
/// `fnType` helpers) or a string literal that looks like an rti recipe with
/// a parenthesis (`"~()"`, `"|p(|o)"`, a record's `"+(…)"` too). A false
/// positive only keeps the function branches.
fn cites_function_type(text: &str) -> bool {
    const CREATORS: &[&str] = &[
        "dart.fn(",
        "dart.bind(",
        "dart.tbind(",
        "dart.gbind(",
        "dart.fnType(",
        "dart.gFnType(",
        "dart.bindCall(",
    ];
    if CREATORS.iter().any(|c| text.contains(c)) {
        return true;
    }
    // The rules' JSON sits in a string literal (`JSON.parse("{\"|a\":
    // [\"|o()\"]}")`): every piece between its escaped quotes is checked.
    for (p, _) in text.match_indices("JSON.parse(\"") {
        let start = p + "JSON.parse(\"".len();
        let Some(len) = text[start..].find("\")") else {
            continue;
        };
        if text[start..start + len]
            .split("\\\"")
            .any(|piece| function_recipe(piece.as_bytes()))
        {
            return true;
        }
    }
    function_recipe_literal(text)
}

/// Adds to `out` the keys of `shortened` that a function-type recipe in a
/// string literal of `text` (or in the rules' JSON) names in its named group
/// (`{$a:…}`, `$b!…`).
fn named_keys_in_recipes(
    text: &str,
    shortened: &HashSet<&str>,
    out: &mut std::collections::BTreeSet<String>,
) {
    use oxc_ast_visit::Visit;
    fn scan(lit: &str, shortened: &HashSet<&str>, out: &mut std::collections::BTreeSet<String>) {
        let b = lit.as_bytes();
        if !function_recipe(b) || !b.contains(&b'{') {
            return;
        }
        let id = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
        let mut i = 0;
        while i < b.len() {
            if (b[i] == b'{' || b[i] == b',') && b.get(i + 1) == Some(&b'$') {
                let start = i + 1;
                let mut end = start + 1;
                while end < b.len() && id(b[end]) {
                    end += 1;
                }
                if matches!(b.get(end), Some(b':' | b'!')) && shortened.contains(&lit[start..end]) {
                    out.insert(lit[start..end].to_string());
                }
                i = end;
            } else {
                i += 1;
            }
        }
    }
    struct V<'s, 'o> {
        shortened: &'s HashSet<&'s str>,
        out: &'o mut std::collections::BTreeSet<String>,
    }
    impl<'a> Visit<'a> for V<'_, '_> {
        fn visit_string_literal(&mut self, it: &oxc_ast::ast::StringLiteral<'a>) {
            let Some(v) = it.value.as_str() else { return };
            scan(v, self.shortened, self.out);
            if v.contains('"') {
                for piece in v.split('"') {
                    scan(piece, self.shortened, self.out);
                }
            }
        }
        fn visit_template_literal(&mut self, it: &oxc_ast::ast::TemplateLiteral<'a>) {
            for q in &it.quasis {
                scan(q.value.raw.as_str(), self.shortened, self.out);
            }
            oxc_ast_visit::walk::walk_template_literal(self, it);
        }
    }
    if !text.contains("{$") && !text.contains(",$") {
        return;
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, text, oxc_span::SourceType::mjs()).parse();
    let mut v = V { shortened, out };
    v.visit_program(&parsed.program);
}

/// Whether `text` may create a generic function type at run time: a
/// generic instantiation or generic function type helper (`dart.gbind`,
/// `dart.gFnType`) or a recipe literal with a function type that has type
/// parameters (`0^`) or bounds (`)<`), also inside the rules' JSON. A false
/// positive only keeps the generic-function paths of `dart:_rti`.
fn cites_generic_function_type(text: &str) -> bool {
    if ["dart.gbind(", "dart.gFnType(", "gbind("]
        .iter()
        .any(|c| text.contains(c))
    {
        return true;
    }
    use oxc_ast_visit::Visit;
    fn generic(lit: &[u8]) -> bool {
        function_recipe(lit) && (lit.contains(&b'^') || lit.windows(2).any(|w| w == b")<"))
    }
    /// A literal, or one of its pieces between quotes (the rules' JSON).
    fn cites(v: &str) -> bool {
        generic(v.as_bytes()) || v.split('"').any(|p| generic(p.as_bytes()))
    }
    struct V(bool);
    impl<'a> Visit<'a> for V {
        fn visit_string_literal(&mut self, it: &oxc_ast::ast::StringLiteral<'a>) {
            self.0 |= it.value.as_str().is_some_and(cites);
        }
        fn visit_template_literal(&mut self, it: &oxc_ast::ast::TemplateLiteral<'a>) {
            for q in &it.quasis {
                self.0 |= cites(q.value.raw.as_str());
            }
            oxc_ast_visit::walk::walk_template_literal(self, it);
        }
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, text, oxc_span::SourceType::mjs()).parse();
    if !parsed.diagnostics.is_empty() {
        return true;
    }
    let mut v = V(false);
    v.visit_program(&parsed.program);
    v.0
}

/// Whether a function type in `text` may be the target of a subtype test
/// (`_isSubtype`'s `t`): every recipe literal with a function type that is
/// not a closure's own signature. A signature is the recipe of the second
/// argument of `dart.fn(f, R)` or a method's entry in
/// `dart.setMethodSignature`, written `dart_rti._Universe.eval(…, "R",
/// true)` or `env[_eval]("R")`, with no function type nested inside (a
/// nested one is a parameter type that a dynamic call checks, a bound that
/// an instantiation checks). A closure's type is only ever the `s` side:
/// tested against interface types, printed, compared. Anything else (a type
/// argument, an `is`/`as` target, a field or setter signature, which a
/// dynamic write checks, the rules' JSON) counts as a target. A text that
/// does not parse counts too; a false positive only keeps
/// `_isFunctionSubtype`.
fn targets_function_type(text: &str) -> bool {
    use oxc_ast::ast::{Argument, CallExpression, Expression};
    use oxc_ast_visit::Visit;
    struct V<'t> {
        signatures: rustc_hash::FxHashSet<u32>,
        target: bool,
        text: &'t str,
    }
    /// The recipe literal of a signature argument, when it has that shape.
    fn signature_literal<'b>(e: &'b Expression<'_>) -> Option<&'b oxc_ast::ast::StringLiteral<'b>> {
        let Expression::CallExpression(c) = e else {
            return None;
        };
        let literal = match (&c.callee, &c.arguments[..]) {
            (
                Expression::StaticMemberExpression(m),
                [_, Argument::StringLiteral(l), Argument::BooleanLiteral(_)],
            ) if m.property.name == "eval"
                && matches!(&m.object, Expression::StaticMemberExpression(u)
                    if u.property.name == "_Universe") =>
            {
                l
            }
            (Expression::ComputedMemberExpression(m), [Argument::StringLiteral(l)]) if matches!(&m.expression, Expression::Identifier(i) if i.name == "_eval") => {
                l
            }
            _ => return None,
        };
        Some(literal)
    }
    /// The object of `dart.setMethodSignature(C, () => ({…}))` (or
    /// `setStaticMethodSignature`).
    fn method_signatures<'b>(
        c: &'b CallExpression<'_>,
    ) -> Option<&'b oxc_ast::ast::ObjectExpression<'b>> {
        let Expression::StaticMemberExpression(m) = &c.callee else {
            return None;
        };
        if !matches!(&m.object, Expression::Identifier(o) if o.name == "dart")
            || !matches!(
                m.property.name.as_str(),
                "setMethodSignature" | "setStaticMethodSignature"
            )
        {
            return None;
        }
        let [_, Argument::ArrowFunctionExpression(a)] = &c.arguments[..] else {
            return None;
        };
        let mut e = a.get_expression()?;
        while let Expression::ParenthesizedExpression(p) = e {
            e = &p.expression;
        }
        match e {
            Expression::ObjectExpression(o) => Some(o),
            _ => None,
        }
    }
    fn is_dart_fn(c: &CallExpression<'_>) -> bool {
        matches!(&c.callee, Expression::StaticMemberExpression(m)
            if m.property.name == "fn"
                && matches!(&m.object, Expression::Identifier(o) if o.name == "dart"))
    }
    impl<'a> Visit<'a> for V<'_> {
        fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
            if is_dart_fn(it)
                && let [_, Argument::CallExpression(_)] = &it.arguments[..]
                && let Some(e) = it.arguments[1].as_expression()
                && let Some(l) = signature_literal(e)
                && l.value
                    .as_bytes()
                    .iter()
                    .copied()
                    .filter(|&c| c == b'(')
                    .count()
                    == 1
            {
                self.signatures.insert(l.span.start);
            }
            // `dart.setMethodSignature(C, () => ({m: R, [$n]: _ti => _ti[_eval](R)}))`:
            // a method's type is a tear-off's type or the type a dynamic call
            // checks its arguments against, the `s` side like a closure's.
            if let Some(o) = method_signatures(it) {
                for p in &o.properties {
                    let oxc_ast::ast::ObjectPropertyKind::ObjectProperty(p) = p else {
                        continue;
                    };
                    let value = match &p.value {
                        Expression::ArrowFunctionExpression(a) => a.get_expression(),
                        e => Some(e),
                    };
                    if let Some(l) = value.and_then(signature_literal)
                        && l.value
                            .as_bytes()
                            .iter()
                            .copied()
                            .filter(|&c| c == b'(')
                            .count()
                            == 1
                    {
                        self.signatures.insert(l.span.start);
                    }
                }
            }
            oxc_ast_visit::walk::walk_call_expression(self, it);
        }
        fn visit_string_literal(&mut self, it: &oxc_ast::ast::StringLiteral<'a>) {
            let Some(v) = it.value.as_str() else { return };
            if function_type_recipe(v.as_bytes()) {
                if !self.signatures.contains(&it.span.start) {
                    if !self.target && std::env::var("DARTFORGE_JSPROD_TRACE").is_ok() {
                        let start = it.span.start as usize;
                        let from = (0..=start.saturating_sub(160))
                            .rev()
                            .find(|&k| self.text.is_char_boundary(k))
                            .unwrap_or(0);
                        eprintln!(
                            "[jsprod] function-type target: {v:?} after {:?}",
                            &self.text[from..start]
                        );
                    }
                    self.target = true;
                }
            } else if v.contains('"') && v.split('"').any(|p| function_type_recipe(p.as_bytes())) {
                // The rules' JSON (`JSON.parse("{\"|a\": [\"|o()\"]}")`).
                self.target = true;
            }
        }
        fn visit_template_literal(&mut self, it: &oxc_ast::ast::TemplateLiteral<'a>) {
            for q in &it.quasis {
                let v = q.value.raw.as_str();
                if function_type_recipe(v.as_bytes())
                    || (v.contains('"') && v.split('"').any(|p| function_type_recipe(p.as_bytes())))
                {
                    self.target = true;
                }
            }
            oxc_ast_visit::walk::walk_template_literal(self, it);
        }
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, text, oxc_span::SourceType::mjs()).parse();
    if !parsed.diagnostics.is_empty() {
        return true;
    }
    let mut v = V {
        signatures: rustc_hash::FxHashSet::default(),
        target: false,
        text,
    };
    v.visit_program(&parsed.program);
    v.target
}

/// A recipe-like literal (only recipe characters) with a function type (a
/// type followed by its parameter list: `~(`, `|p(`, `1(`, a record's
/// `+(`); a lone `"("` or `"(s)"` is text.
fn function_recipe(lit: &[u8]) -> bool {
    let recipe = |c: u8| c.is_ascii_alphanumeric() || b"_$|&@~#*?/<>(),;:!^+[]{}.".contains(&c);
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    if !lit.iter().all(|&c| recipe(c))
        || lit.iter().filter(|&&c| c == b'(').count() != lit.iter().filter(|&&c| c == b')').count()
    {
        return false;
    }
    // The type before the parenthesis: a class (`|p`, `lib|C`), a type
    // parameter (`1`, `0^`), or `~`, `@`, `#`, `>`, `?`, `&`, `*`, `/`, `+`.
    (1..lit.len()).any(|k| {
        if lit[k] != b'(' {
            return false;
        }
        let mut j = k;
        while j > 0 && ident(lit[j - 1]) {
            j -= 1;
        }
        if j < k {
            (j > 0 && lit[j - 1] == b'|') || lit[j..k].iter().all(u8::is_ascii_digit)
        } else {
            b"~@#^>?&*/+".contains(&lit[k - 1])
        }
    })
}

/// [`function_recipe`] without the record types (`+(…)`, `+a,b(…)`): a
/// recipe with a function type somewhere, also inside a record.
fn function_type_recipe(lit: &[u8]) -> bool {
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    function_recipe(lit)
        && (1..lit.len()).any(|k| {
            if lit[k] != b'(' {
                return false;
            }
            let mut j = k;
            while j > 0 && ident(lit[j - 1]) {
                j -= 1;
            }
            if j < k {
                (j > 0 && lit[j - 1] == b'|') || lit[j..k].iter().all(u8::is_ascii_digit)
            } else {
                b"~@#^>?&*/".contains(&lit[k - 1])
            }
        })
}

/// [`cites_function_type`]'s literal scan.
fn function_recipe_literal(text: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'"' && b[i] != b'`' && b[i] != b'\'' {
            i += 1;
            continue;
        }
        let q = b[i];
        let start = i + 1;
        let mut j = start;
        while j < b.len() && b[j] != q && b[j] != b'\n' {
            j += if b[j] == b'\\' { 2 } else { 1 };
        }
        if function_recipe(&b[start..j.min(b.len())]) {
            return true;
        }
        i = j + 1;
    }
    false
}

/// Whether `text` calls a dynamic-call helper of the runtime with its
/// `named` argument (`dart.dsend(o, "m", [a], {b: 1})`,
/// `dart.dcall(f, args, map)` in `Function.apply`): one argument beyond
/// the helper's positional ones, other than the helpers' own forwarding of
/// their `named` parameter (`named`) or a `null`. A false positive only
/// keeps the named-argument paths.
fn passes_dynamic_named(text: &str) -> bool {
    const HELPERS: &[(&str, usize)] = &[
        ("dart.dcall(", 2),
        ("dart.dgcall(", 3),
        ("dart.dsend(", 3),
        ("dart.dgsend(", 4),
        ("dart.dsendRepl(", 3),
        ("dart.dgsendRepl(", 4),
    ];
    let b = text.as_bytes();
    for (helper, positional) in HELPERS {
        for (p, _) in text.match_indices(helper) {
            // The arguments at depth 0, split by commas.
            let mut args: Vec<(usize, usize)> = Vec::new();
            let mut depth = 0i32;
            let mut start = p + helper.len();
            let mut i = start;
            let mut end = None;
            while i < b.len() {
                match b[i] {
                    b'"' | b'\'' | b'`' => {
                        let q = b[i];
                        i += 1;
                        while i < b.len() && b[i] != q {
                            i += if b[i] == b'\\' { 2 } else { 1 };
                        }
                    }
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' if depth > 0 => depth -= 1,
                    b')' => {
                        end = Some(i);
                        break;
                    }
                    b',' if depth == 0 => {
                        args.push((start, i));
                        start = i + 1;
                    }
                    _ => {}
                }
                i += 1;
            }
            let Some(end) = end else { return true };
            args.push((start, end));
            if args.len() > *positional {
                let extra = text[args[*positional].0..args[*positional].1].trim();
                if extra != "named" && extra != "null" {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether `text` holds a string literal that looks like an rti recipe with
/// a record type (`"+(|a,|b)"`, `"|F<+n(|a)>"`): `+`, then the partial
/// shape, then `(`, in a literal without spaces. A false positive only keeps
/// the record branches of `dart:_rti`.
fn cites_record_recipe(text: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'"' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut j = start;
        while j < b.len() && b[j] != b'"' && b[j] != b'\n' {
            j += if b[j] == b'\\' { 2 } else { 1 };
        }
        let lit = &b[start..j.min(b.len())];
        if !lit.contains(&b' ') {
            for (k, &c) in lit.iter().enumerate() {
                if c != b'+' {
                    continue;
                }
                let mut m = k + 1;
                while m < lit.len()
                    && (lit[m].is_ascii_alphanumeric()
                        || lit[m] == b','
                        || lit[m] == b'_'
                        || lit[m] == b'$')
                {
                    m += 1;
                }
                if m < lit.len() && lit[m] == b'(' {
                    return true;
                }
            }
        }
        i = j + 1;
    }
    false
}

/// Whether `text` holds a string literal that looks like an rti recipe with
/// a legacy type (`"|f*"`, `"0&*"`, `"|F<|a*>"`): only recipe characters, a
/// `*` after a type. A false positive only keeps the legacy branches.
fn cites_legacy_recipe(text: &str) -> bool {
    let recipe = |c: u8| c.is_ascii_alphanumeric() || b"_$|&@~#*?/<>(),;:!^+[]{}".contains(&c);
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'"' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut j = start;
        while j < b.len() && b[j] != b'"' && b[j] != b'\n' {
            j += if b[j] == b'\\' { 2 } else { 1 };
        }
        let lit = &b[start..j.min(b.len())];
        if lit.iter().all(|&c| recipe(c))
            && lit
                .windows(2)
                .any(|w| w[1] == b'*' && (w[0].is_ascii_alphanumeric() || b"&>)?".contains(&w[0])))
        {
            return true;
        }
        i = j + 1;
    }
    false
}

/// Closed world (with the SDK) → filtered emission → text verification,
/// until the fixed point; in two phases (§6.1 of the specification): the
/// first, with every signature, finds the names of dynamic dispatch; the
/// second starts again from the roots emitting only the signatures of those
/// names — whatever they kept alive only as a type goes too. If the second
/// finds new names, they go in and it starts again (the set only grows: it
/// terminates).
///
/// # Errors
///
/// Those of the emission.
pub fn emit(
    a: &dartforge_emit_js::Analysis<'_>,
    op: Options,
) -> Result<(EmittedWithSdk, Option<WorldReport>), String> {
    crate::require_main(a)?;
    crate::validate_weak_references(a)?;
    if !op.prune_user {
        let mut e = a.emit_with_sdk(None)?;
        strip_unused(&mut e);
        return Ok((e, None));
    }
    let input = dartforge_world::WorldInput {
        program: a.program,
        interner: a.interner,
        table: a.table,
        outline: a.outline,
        bodies: a.bodies,
    };
    let mut report = WorldReport::default();
    let all = std::env::var("DARTFORGE_JSPROD_SIGNATURES").is_ok_and(|v| v == "all");
    if !all
        && std::env::var("DARTFORGE_JSPROD_SIGNATURE_PHASES").map_or(true, |v| v == "0")
        && let Some((e, ids, pre)) = fixed_point(a, input, op, Signatures::Found, &mut report)?
    {
        report.recipe_ids = Some(ids);
        report.precomputed = pre;
        return Ok((e, Some(report)));
    }
    let Some((first, first_ids, first_pre)) =
        fixed_point(a, input, op, Signatures::All, &mut report)?
    else {
        report.pruning_disabled = true;
        report
            .fixes
            .push("fixed point not reached; pruning disabled".to_string());
        let mut e = a.emit_with_sdk(None)?;
        strip_unused(&mut e);
        return Ok((e, Some(report)));
    };
    if all {
        report.recipe_ids = Some(first_ids);
        report.precomputed = first_pre;
        return Ok((first, Some(report)));
    }
    let jobs = dartforge_elements::parallel::jobs();
    let mut names = names_of(&first, jobs);
    let trace = std::env::var("DARTFORGE_JSPROD_TRACE").is_ok();
    for phase in 0..8 {
        let Some((e, ids, pre)) = fixed_point(a, input, op, Signatures::Of(&names), &mut report)?
        else {
            if trace {
                eprintln!("[jsprod] signature phase {phase}: the fixed point did not converge");
            }
            break;
        };
        let new = names_of(&e, jobs);
        if new.is_subset(&names) {
            report.recipe_ids = Some(ids);
            report.precomputed = pre;
            return Ok((e, Some(report)));
        }
        if trace {
            let mut extra: Vec<&String> = new.names.difference(&names.names).collect();
            extra.sort();
            eprintln!(
                "[jsprod] signature phase {phase}: {} new name(s): {:?}",
                extra.len(),
                extra.iter().take(20).collect::<Vec<_>>()
            );
        }
        names.extend(new);
    }
    if trace {
        eprintln!("[jsprod] signature phases did not close: every signature stays");
    }
    // The second phase did not close: the first one (with every signature)
    // stands.
    report.recipe_ids = Some(first_ids);
    report.precomputed = first_pre;
    Ok((first, Some(report)))
}

/// The prefix of every closed rti recipe the emitter writes.
pub(crate) const RTI_PREFIX: &str = "dart_rti._Universe.eval(dart_rti._theUniverse(), ";

/// `t$R`, the evaluation of a closed recipe ([`alias_recipes`]). It keeps
/// what it evaluated in a `Map` of its own: `_Universe.eval` keeps the same
/// canonical objects, but reaches its cache through four calls
/// (`_theUniverse`, `evalCache`, `_Utils.mapGet`, `_Utils.asRti`), and the
/// runtime's recipes sit on hot paths (every `Future`, every `await`, the
/// `is` tests and casts of the SDK). `DARTFORGE_JSPROD_RECIPE_CACHE=0`
/// evaluates every time, as before.
fn recipe_function() -> String {
    if std::env::var("DARTFORGE_JSPROD_RECIPE_CACHE").is_ok_and(|v| v == "0") {
        format!("const t$R = r => {RTI_PREFIX}r, true);\n")
    } else {
        format!(
            "const t$M = new Map(), t$R = r => {{ let t = t$M.get(r); if (t === void 0) t$M.set(r, t = {RTI_PREFIX}r, true)); return t; }};\n"
        )
    }
}

/// Replaces `dart_rti._Universe.eval(dart_rti._theUniverse(), "R", true)` with
/// `t$R("R")` (§6.3 of the specification): the same call, through a function
/// declared once. `t$` is a prefix reserved by the emitter (a Dart identifier
/// starting with it is renamed), so `t$R` collides with nothing.
pub fn alias_recipes(js: &str) -> String {
    let mut out = String::with_capacity(js.len());
    let mut rest = js;
    while let Some(p) = rest.find(RTI_PREFIX) {
        let after = &rest[p + RTI_PREFIX.len()..];
        let b = after.as_bytes();
        // A double-quoted JS string, then `, true)`.
        let end = if b.first() == Some(&b'"') {
            let mut i = 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            (i < b.len() && after[i + 1..].starts_with(", true)")).then_some(i + 1)
        } else {
            None
        };
        match end {
            Some(f) => {
                out.push_str(&rest[..p]);
                out.push_str("t$R(");
                out.push_str(&after[..f]);
                out.push(')');
                rest = &after[f + ", true)".len()..];
            }
            None => {
                out.push_str(&rest[..p + RTI_PREFIX.len()]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Short recipe id → class name, for the table that `_rtiToString` looks up
/// (§9.5 of `docs/JS-PRODUCAO-TAMANHO.md`): of the classes whose id the emission
/// asked for, or of all when it had no filter (`None`).
pub fn recipe_names(
    a: &dartforge_emit_js::Analysis<'_>,
    ids: Option<&filter::RecipeIds>,
) -> HashMap<String, String> {
    use dartforge_elements::model::ClassId;
    let name = |c: ClassId| a.interner.resolve(a.program.class(c).name).to_string();
    match ids {
        Some(ids) => (ids.asked())
            .map(|(id, c)| (id.to_string(), name(c)))
            .collect(),
        None => (dartforge_emit_js::recipe_ids(a.program, a.interner).into_iter())
            .enumerate()
            .map(|(i, id)| (id, name(ClassId(i as u32))))
            .collect(),
    }
}

/// What DDC's `unmangleGlobalNameIfPreservedAnyways` (`js_names.dart`)
/// returns: `null`. In SDK mode with short ids, it reads the `t$N` table.
const UNMANGLE: &str = "unmangleGlobalNameIfPreservedAnyways = function unmangleGlobalNameIfPreservedAnyways(name) {\nreturn null;";

/// Puts into the file the `t$N` table of the names of the classes the text
/// can show and hooks `unmangleGlobalNameIfPreservedAnyways` to it. The
/// table is a single *string*, with the names separated by spaces in id
/// order (`dartforge_emit_js::id_number`), empty for those that do not
/// appear: one byte per class instead of the quotes and key of an object.
/// `t$I` converts the id into the number, like `id_number`. Without the
/// function in the text (nobody shows types), nothing changes.
fn name_table(js: &str, rti: &HashMap<String, String>) -> String {
    let Some(p) = js.find(UNMANGLE) else {
        return js.to_string();
    };
    let displayable = crate::rti_rules::displayable(js);
    let mut names: Vec<&str> = Vec::new();
    for k in &displayable {
        let Some(id) = k.strip_prefix('|') else {
            continue;
        };
        let (Some(name), Some(n)) = (rti.get(id), dartforge_emit_js::id_number(id)) else {
            continue;
        };
        if names.len() <= n {
            names.resize(n + 1, "");
        }
        names[n] = name.as_str();
    }
    let list = names.join(" ");
    let front = front_coded(&names);
    // The decoder slices UTF-16 units: only for ASCII names (Dart identifiers
    // are). In a small table the gain does not pay the decoder and gzip
    // loses a little: only from 1 KB saved on.
    let table = if front.len() + FRONT_DECODER.len() + 1024 < list.len()
        && names.iter().all(|n| n.is_ascii())
    {
        FRONT_DECODER.replace("#", &dartforge_emit_js::js::string_literal(&front))
    } else {
        format!(
            "{}.split(\" \")",
            dartforge_emit_js::js::string_literal(&list)
        )
    };
    let first = std::str::from_utf8(dartforge_emit_js::ID_FIRST).unwrap_or_default();
    let others = std::str::from_utf8(dartforge_emit_js::ID_NEXT).unwrap_or_default();
    let mut out = String::with_capacity(js.len() + list.len() + 400);
    // The first characters are a prefix of the following ones: one alphabet
    // serves both (`DARTFORGE_JSPROD_ONE_ID_ALPHABET=0` writes both).
    if first == ARITHMETIC_FIRST
        && others == ARITHMETIC_NEXT
        && std::env::var("DARTFORGE_JSPROD_ARITHMETIC_IDS").map_or(true, |v| v != "0")
    {
        // The alphabet's characters are three runs of character codes plus
        // `_` and `$`: their positions come from arithmetic on the code
        // instead of a 64-character literal, which gzip cannot compress.
        out.push_str(&format!(
            "var t$N = {table};\nvar t$I = function(id) {{ let d = (i) => (i = id.charCodeAt(i), {ARITHMETIC_POSITION}), n = d(1), p = {}; for (let i = 2; i < id.length; i++) {{ n += (d(i) + 1) * p; p *= {}; }} return n; }};\n",
            first.len(),
            others.len(),
        ));
    } else if others.starts_with(first)
        && std::env::var("DARTFORGE_JSPROD_ONE_ID_ALPHABET").map_or(true, |v| v != "0")
    {
        out.push_str(&format!(
            "var t$N = {table};\nvar t$I = function(id) {{ let b = \"{others}\", n = b.indexOf(id[1]), p = {}; for (let i = 2; i < id.length; i++) {{ n += (b.indexOf(id[i]) + 1) * p; p *= {}; }} return n; }};\n",
            first.len(),
            others.len(),
        ));
    } else {
        out.push_str(&format!(
            "var t$N = {table};\nvar t$I = function(id) {{ let a = \"{first}\", b = \"{others}\", n = a.indexOf(id[1]), p = {}; for (let i = 2; i < id.length; i++) {{ n += (b.indexOf(id[i]) + 1) * p; p *= {}; }} return n; }};\n",
            first.len(),
            others.len(),
        ));
    }
    out.push_str(&js[..p]);
    out.push_str(&UNMANGLE.replace(
        "return null;",
        "return name[0] === \"|\" && t$N[t$I(name)] || null;",
    ));
    out.push_str(&js[p + UNMANGLE.len()..]);
    out
}

/// The id alphabets [`name_table`] decodes by arithmetic
/// (`dartforge_emit_js::ID_FIRST` and `ID_NEXT`).
const ARITHMETIC_FIRST: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_$";
const ARITHMETIC_NEXT: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_$0123456789";

/// A character code `i` → its position in [`ARITHMETIC_NEXT`] (a JS
/// expression; `arithmetic_position` is the same in Rust).
const ARITHMETIC_POSITION: &str =
    "i > 96 ? i - 97 : i == 95 ? 52 : i > 64 ? i - 39 : i == 36 ? 53 : i + 6";

/// [`ARITHMETIC_POSITION`] in Rust, for the test.
#[cfg(test)]
fn arithmetic_position(i: u32) -> u32 {
    if i > 96 {
        i - 97
    } else if i == 95 {
        52
    } else if i > 64 {
        i - 39
    } else if i == 36 {
        53
    } else {
        i + 6
    }
}

/// The digits of the shared prefix length in [`front_coded`].
const FRONT_DIGITS: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Decodes the [`front_coded`] table (`#` is the *string*) into the array of
/// names, once, at load.
const FRONT_DECODER: &str = "(function (s) { let a = \"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ\", r = s.split(\" \"), p = \"\"; for (let i = 0; i < r.length; i++) if (r[i]) p = r[i] = p.slice(0, a.indexOf(r[i][0])) + r[i].slice(1); return r; })(#)";

/// The names table with front coding: each non-empty name is written as one
/// digit of [`FRONT_DIGITS`] (how many leading characters it shares with the
/// previous non-empty name) and the rest. Ids follow program order, so the
/// views of one ngdart component (`_ViewLiAccordionComponent0`,
/// `…Component1`) sit side by side: in limitless_ui the table goes from 50 to
/// 28 KB.
fn front_coded(names: &[&str]) -> String {
    let digits = FRONT_DIGITS.as_bytes();
    let mut out: Vec<String> = Vec::with_capacity(names.len());
    let mut prev: &str = "";
    for &n in names {
        if n.is_empty() {
            out.push(String::new());
            continue;
        }
        let k = prev
            .bytes()
            .zip(n.bytes())
            .take_while(|(a, b)| a == b)
            .count()
            .min(digits.len() - 1);
        let k = (0..=k).rev().find(|&i| n.is_char_boundary(i)).unwrap_or(0);
        out.push(format!("{}{}", digits[k] as char, &n[k..]));
        prev = n;
    }
    out.join(" ")
}

/// Removes the `var x = dart.privateName(lib, "_n");` lines whose variable
/// nothing else cites. The SDK prelude declares one per private name of the
/// library, also for the statics that are plain JS names; besides the bytes,
/// the *string* of an unused one kept a renamable static name
/// (`_getCanonicalRecipe`) reserved, since every *string* of the runtime
/// reserves (`minify::IdentifierStrings`). `DARTFORGE_JSPROD_PRIVATE_NAMES=0`
/// keeps them.
fn drop_unused_private_names(js: &str) -> String {
    if std::env::var("DARTFORGE_JSPROD_PRIVATE_NAMES").is_ok_and(|v| v == "0") {
        return js.to_string();
    }
    let mut count: HashMap<&str, usize> = HashMap::default();
    let b = js.as_bytes();
    let id = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let mut i = 0;
    while i < b.len() {
        if id(b[i]) {
            let s = i;
            while i < b.len() && id(b[i]) {
                i += 1;
            }
            *count.entry(&js[s..i]).or_default() += 1;
        } else {
            i += 1;
        }
    }
    let mut out = String::with_capacity(js.len());
    for line in js.split_inclusive('\n') {
        let unused = line
            .strip_prefix("var ")
            .and_then(|r| r.split_once(" = dart.privateName("))
            .is_some_and(|(name, rest)| {
                // `lib, "_n");` and nothing else on the line.
                let simple = rest
                    .trim_end()
                    .strip_suffix(");")
                    .and_then(|a| a.split_once(", \""))
                    .is_some_and(|(lib, n)| {
                        lib.bytes().all(id)
                            && n.strip_suffix('"').is_some_and(|n| n.bytes().all(id))
                    });
                simple && count.get(name) == Some(&1)
            });
        if !unused {
            out.push_str(line);
        }
    }
    out
}

/// The aliases of a module prelude that mean the same in every module:
/// `var $x = dartx.x;`, `var $x = dartx["+"];` and `var n = dart.privateName(L,
/// "n");` of an SDK library (declared by the *bootstrap*). The generated
/// name is a function of the value, but two modules may still give one name
/// two values (`bundle.rs` explains why each module is an IIFE).
fn prelude_alias(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line
        .strip_prefix("var ")?
        .strip_suffix(';')?
        .split_once(" = ")?;
    let ident = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
    };
    if !ident(name) {
        return None;
    }
    let ok = if let Some(x) = value.strip_prefix("dartx.") {
        ident(x)
    } else if let Some(x) = value.strip_prefix("dartx[\"") {
        x.strip_suffix("\"]")
            .is_some_and(|k| !k.contains(['"', '\\']))
    } else if let Some(args) = value
        .strip_prefix("dart.privateName(")
        .and_then(|r| r.strip_suffix(')'))
    {
        args.split_once(", \"").is_some_and(|(lib, n)| {
            ident(lib)
                && !lib.starts_with("L$")
                && n.strip_suffix('"')
                    .is_some_and(|n| !n.contains(['"', '\\']))
        })
    } else {
        false
    };
    ok.then_some((name, value))
}

/// Hoists the prelude aliases ([`prelude_alias`]) of the SDK body and of
/// each module out of their IIFEs into one declaration, placed after the
/// *bootstrap* (which creates `dartx`, `dart.privateName` and the SDK
/// namespaces). Every library then spells `dartx.add` with the same
/// variable, the 474 copies of `var _is = …` of a large program become one,
/// and gzip sees the same name in every library. An alias whose name has two
/// values in two modules stays local everywhere. Returns the declaration
/// (empty when nothing is hoisted); `DARTFORGE_JSPROD_HOIST_PRELUDES=0`
/// leaves the preludes alone.
fn hoist_preludes(bodies: &mut [&mut String]) -> String {
    use std::collections::BTreeMap;
    // name → value, or `None` when two modules disagree.
    let mut values: BTreeMap<String, Option<String>> = BTreeMap::new();
    for body in bodies.iter() {
        for line in body.lines() {
            if !line.starts_with("var ") {
                break;
            }
            if let Some((name, value)) = prelude_alias(line) {
                match values.get(name) {
                    None => {
                        values.insert(name.to_string(), Some(value.to_string()));
                    }
                    Some(Some(v)) if v != value => {
                        values.insert(name.to_string(), None);
                    }
                    _ => {}
                }
            }
        }
    }
    let hoist = |line: &str| {
        prelude_alias(line)
            .is_some_and(|(n, v)| values.get(n).is_some_and(|x| x.as_deref() == Some(v)))
    };
    for body in bodies.iter_mut() {
        let mut out = String::with_capacity(body.len());
        let mut prelude = true;
        for line in body.split_inclusive('\n') {
            if prelude && !line.starts_with("var ") {
                prelude = false;
            }
            if prelude && hoist(line.trim_end()) {
                continue;
            }
            out.push_str(line);
        }
        **body = out;
    }
    let mut decl = String::new();
    for (name, value) in &values {
        if let Some(v) = value {
            decl.push_str(&format!("var {name} = {v};\n"));
        }
    }
    decl
}

/// Assembles the single file. Each text dies as the next one is born: the file
/// passes through a dozen of them.
pub fn assemble(
    e: EmittedWithSdk,
    op: Options,
    names: Option<&crate::properties::Names>,
    rti: Option<&HashMap<String, String>>,
) -> Production {
    let t = Instant::now();
    let modules: Vec<bundle::Module> = e
        .emitted
        .modules
        .into_iter()
        .filter(|(p, _)| p != "preambulo.js")
        .map(|(p, t)| bundle::split(&p, &t))
        .collect();
    let (mut modules, cycles) = bundle::order(modules);
    // The units of the deferred imports, each in a scope of its own
    // (`parts.rs`); only when some module has one.
    let parts = crate::parts::enabled() && modules.iter().any(|m| crate::parts::has_units(&m.body));
    if parts {
        for m in modules.iter_mut() {
            if crate::parts::has_units(&m.body) {
                m.body = crate::parts::wrap_units(&m.body);
            }
        }
    }
    // The loader's host properties keep their names.
    let extended;
    let names = match names {
        Some(n) if parts => {
            let mut n = n.clone();
            n.reserved
                .extend(crate::parts::LOADER_NAMES.iter().map(|s| s.to_string()));
            extended = n;
            Some(&extended)
        }
        n => n,
    };
    let mut sdk_body = e.sdk;
    if !parts {
        let mut bodies: Vec<&mut String> = vec![&mut sdk_body];
        bodies.extend(modules.iter_mut().map(|m| &mut m.body));
        crate::constant_sites::write_single_constants(&mut bodies);
    }
    let hoisted = if std::env::var("DARTFORGE_JSPROD_HOIST_PRELUDES").map_or(true, |v| v != "0") {
        let mut bodies: Vec<&mut String> = vec![&mut sdk_body];
        bodies.extend(modules.iter_mut().map(|m| &mut m.body));
        hoist_preludes(&mut bodies)
    } else {
        String::new()
    };
    let entry = bundle::entry_from_mjs(&e.emitted.entry, &modules)
        .unwrap_or_else(|| "L$main.main()".to_string());
    // The SDK module in an IIFE, like the program's: the `var`s of its
    // prelude (`dartx` aliases, private names) are locals; what is shared
    // (`dart`, the namespaces, `dartx`) is in the *bootstrap*.
    // The SDK end marker separates, for property renaming, the runtime's
    // *strings* from the program's (`minify::SDK_END_MARKER`); it only exists
    // when that renaming is going to run, and compression deletes it.
    let names_ok = std::env::var("DARTFORGE_JSPROD_NAMES").map_or(true, |v| v != "0");
    let props = names_ok && std::env::var("DARTFORGE_JSPROD_PROPS").map_or(true, |v| v != "0");
    let marker = if op.minify && props && names.is_some() {
        format!("\"{}\";\n", minify::SDK_END_MARKER)
    } else {
        String::new()
    };
    let sdk = format!(
        "{}{}{}{hoisted}(function () {{\n{}}})();\n{marker}",
        e.bootstrap,
        if parts { crate::parts::LOADER } else { "" },
        recipe_function(),
        sdk_body
    );
    drop(sdk_body);
    let user = modules
        .iter()
        .map(|m| m.body.len() + m.namespaces.iter().map(|n| n.len() + 1).sum::<usize>())
        .sum();
    let preamble = if op.stub { bundle::STUB_PREAMBLE } else { "" };
    let mut js = bundle::assemble(&sdk, &modules, &entry, preamble);
    let (sdk_size, module_count) = (sdk.len(), modules.len());
    drop((sdk, modules));
    // rti rules only for the supertypes that some recipe cites
    // (`rti_rules.rs`); `DARTFORGE_JSPROD_RULES=0` turns it off.
    if std::env::var("DARTFORGE_JSPROD_RULES").map_or(true, |v| v != "0") {
        js = crate::rti_rules::prune(&js);
    }
    // The program's rules in one call (`rti_rules::merge_program_rules`):
    // the program starts at the line that `bundle::assemble` writes right
    // after the SDK.
    if std::env::var("DARTFORGE_JSPROD_MERGE_RULES").map_or(true, |v| v != "0") {
        js = crate::parts::per_region(&js, |js, initial| match js.find(bundle::PROGRAM_START) {
            Some(start) if initial => crate::rti_rules::merge_program_rules(js, start),
            _ if !initial => crate::rti_rules::merge_program_rules(js, 0),
            _ => js.to_string(),
        });
    }
    // After pruning the rules: the table is not a citation.
    if let Some(r) = rti
        && std::env::var("DARTFORGE_JSPROD_SHORT_RECIPE").map_or(true, |v| v != "0")
    {
        js = name_table(&js, r);
    }
    js = alias_recipes(&js);
    js = drop_unused_private_names(&js);
    // After the name table, which reads the resource lists.
    // Each part apart (`parts::per_region`): a part's classes do not exist
    // when the initial file loads.
    if std::env::var("DARTFORGE_JSPROD_BATCH_RESOURCES").map_or(true, |v| v != "0") {
        js = crate::parts::per_region(&js, |js, initial| match js.find(bundle::PROGRAM_START) {
            Some(start) if initial => crate::rti_rules::batch_program_resources(js, start),
            _ if !initial => crate::rti_rules::batch_part_resources(js),
            _ => js.to_string(),
        });
    }
    crate::timing::add("assembly", t.elapsed());
    let before_compaction = js.len();
    // `--legacy-browsers`: read while the names are the emitter's.
    let engine = if op.legacy_browsers && crate::regexp::needs_engine(&js) {
        crate::regexp::engine()
    } else {
        ""
    };
    // Identifiers by scope and whitespace (oxc); `DARTFORGE_JSPROD_NAMES=0`
    // stays with whitespace compaction only, and `DARTFORGE_JSPROD_PROPS=0`
    // turns off property renaming (`names_ok` and `props`, above).
    // The minifier may cut the parts itself (`parts::prepare_cut`).
    let mut cut: Option<Vec<(u32, String)>> = None;
    // `--legacy-browsers`: the functions to define, read by the minifier
    // before it renames, or from the text that keeps its names.
    let mut cited: Option<crate::polyfills::Cited> = None;
    let js = if op.minify && props && names.is_some() {
        let mut found = crate::polyfills::Cited::default();
        match minify::minify_for(
            &js,
            names.unwrap_or(&crate::properties::Names::default()),
            op.legacy_browsers.then_some(&mut found),
        ) {
            Ok((m, c)) => {
                cut = c;
                cited = Some(found);
                m
            }
            Err(e) => {
                eprintln!("warning: {e}; the file goes out only compacted");
                minify::compact(&js)
            }
        }
    } else if op.minify && names_ok {
        match minify::minify_names(&js) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("warning: {e}; the file goes out only compacted");
                minify::compact(&js)
            }
        }
    } else if op.minify {
        minify::compact(&js)
    } else {
        js
    };
    let polyfills = if op.legacy_browsers {
        cited
            .map_or_else(
                || {
                    let mut c = crate::polyfills::Cited::of_text(&js)?;
                    if let Some(n) = names {
                        c.drop_members(|x| n.is_only_of_dart(x));
                    }
                    Ok::<_, String>(c)
                },
                Ok,
            )
            .unwrap_or_else(|_| crate::polyfills::Cited::everything())
            .prelude()
    } else {
        String::new()
    };
    // The parts cut out of the printed file (`parts::split`).
    let (js, parts) = if let Some(cut) = cut {
        (js, cut)
    } else if parts {
        let t = Instant::now();
        let cut = crate::parts::split(&js);
        crate::timing::add("parts", t.elapsed());
        match cut {
            Ok(cut) => cut,
            Err(e) => {
                eprintln!("warning: {e}; the parts stay in the initial file");
                (js, Vec::new())
            }
        }
    } else {
        (js, Vec::new())
    };
    // Before the first statement: the parts' accessors and the `self` of the
    // preamble read `globalThis`.
    let js = if op.legacy_browsers {
        format!("{}{polyfills}{engine}{js}", bundle::DEFINE_GLOBAL_THIS)
    } else {
        js
    };
    Production {
        js,
        parts,
        modules: module_count,
        cycles,
        sdk_before: sdk_size,
        sdk_after: sdk_size,
        sdk_units: 0,
        sdk_live: 0,
        user,
        before_compaction,
        world: None,
        index: None,
        prune_time: Duration::ZERO,
        phases: Vec::new(),
        total: Duration::ZERO,
    }
}

#[cfg(test)]
mod front_coding_tests {
    use super::*;

    #[test]
    fn finds_legacy_recipes_only() {
        assert!(cites_legacy_recipe(r#"findType("|f*")"#));
        assert!(cites_legacy_recipe(r#"t$R("0&*")"#));
        assert!(!cites_legacy_recipe(r#"join(s, "*")"#));
        assert!(!cites_legacy_recipe(r#""a * b""#));
    }

    #[test]
    fn finds_record_recipes_only() {
        assert!(cites_record_recipe(r#"t$R("+(|a,|b)")"#));
        assert!(cites_record_recipe(r#"x = "|F<+n(|a)>";"#));
        assert!(!cites_record_recipe(r#"dsend(a, "+", [b])"#));
        assert!(!cites_record_recipe(r#"new RegExp("^Symbol\((_.+)\)$")"#));
        assert!(!cites_record_recipe(r#""a + b(c)""#));
    }

    /// The JS decoder of `FRONT_DECODER`, in Rust.
    fn decode(s: &str) -> Vec<String> {
        let mut prev = String::new();
        s.split(' ')
            .map(|x| {
                if x.is_empty() {
                    return String::new();
                }
                let k = FRONT_DIGITS.find(&x[..1]).unwrap();
                prev = format!("{}{}", &prev[..k], &x[1..]);
                prev.clone()
            })
            .collect()
    }

    #[test]
    fn function_targets_are_recipes_outside_closure_signatures() {
        let u =
            |r: &str| format!("dart_rti._Universe.eval(dart_rti._theUniverse(), \"{r}\", true)");
        // Signatures only: a universe recipe and an environment one.
        let s = format!(
            "f(dart.fn(x => x, {}));\ng(dart.fn(() => 1, dart_rti.instanceType(this)[_eval](\"|q(|g.0)\")));\n",
            u("|q(|p)")
        );
        assert!(!targets_function_type(&s));
        let m = format!(
            "dart.setMethodSignature(C, () => ({{__proto__: dart.getMethods(C.__proto__), m: {}, [$n]: _ti => _ti[_eval](\"~(|g.0)\")}}));",
            u("|q()")
        );
        assert!(!targets_function_type(&m));
        // A record type is not a function type; a function inside one is.
        assert!(!targets_function_type(&format!(
            "f({});",
            u("|d<+(|j,|k)>")
        )));
        assert!(!targets_function_type(&format!("f({});", u("+a,b(|j,|k)"))));
        assert!(targets_function_type(&format!("f({});", u("+(~(),|k)"))));
        // A nested function type, a type argument, an `is` target, a field
        // signature value, the rules' JSON.
        for t in [
            format!("dart.fn(x => x, {});", u("~(~())")),
            format!("new Box.new({});", u("|f<~()>")),
            format!("{}[_is](o);", u("~(|p)")),
            "dart.setFieldSignature(C, () => ({f: _ti => _ti[_eval](\"~(|g.0)\")}));".to_string(),
            "r(JSON.parse(\"{\\\"|a\\\": [\\\"|o()\\\"]}\"));".to_string(),
        ] {
            assert!(targets_function_type(&t), "{t}");
        }
        assert!(targets_function_type("f(("));
    }

    #[test]
    fn generic_function_types_are_found_in_literals_and_rules() {
        assert!(!cites_generic_function_type(
            "f(\"|q(|p)\", \"~()\", \"|f<|q>\");"
        ));
        for t in [
            "f(\"0^(0^)<|a?>\");",
            "f(\"~()<|a?>\");",
            "r(JSON.parse(\"{\\\"|a\\\": [\\\"0^(0^)<|a?>\\\"]}\"));",
            "dart.gbind(f, T);",
            "f((",
        ] {
            assert!(cites_generic_function_type(t), "{t}");
        }
    }

    #[test]
    fn arithmetic_positions_match_the_id_alphabets() {
        assert_eq!(ARITHMETIC_FIRST.as_bytes(), dartforge_emit_js::ID_FIRST);
        assert_eq!(ARITHMETIC_NEXT.as_bytes(), dartforge_emit_js::ID_NEXT);
        for (k, c) in ARITHMETIC_NEXT.bytes().enumerate() {
            assert_eq!(arithmetic_position(u32::from(c)), k as u32, "{}", c as char);
        }
    }

    #[test]
    fn front_coding_round_trips() {
        let names = [
            "int",
            "",
            "_ViewLiAccordionComponent0",
            "_ViewLiAccordionComponent1",
            "",
            "ViewLiAccordionComponentHost0",
            "int",
        ];
        let enc = front_coded(&names);
        assert_eq!(
            decode(&enc),
            names.iter().map(|s| s.to_string()).collect::<Vec<_>>()
        );
        assert!(enc.contains(" p1 "), "{enc}");
    }
}

#[cfg(test)]
mod regroup_tests {
    use super::*;

    /// The text that [`regroup`] gives to each unit, for the getter `f0` and the
    /// setter `f1` of one name in the units `get` and `set`, and the variable
    /// `v0`, their state, in the unit of both.
    fn units_of_a_pair(get: u32, set: u32, state: u32) -> Vec<String> {
        let units = dartforge_world::Units {
            of_function: vec![get, set],
            of_variable: vec![state],
            ..Default::default()
        };
        // As `push_accessor_pair` writes it.
        let text = "//@dartforge:f0\n//@dartforge:f1\n\
            //@dartforge:of0,f1\nG\n//@dartforge:of1,f0\nS\n//@dartforge:bf0,f1\nGS\n\
            //@dartforge:v0\nV\n//@dartforge:r\n";
        let (out, used) = regroup(text, &units).expect("markers");
        let parts: Vec<String> = (out.split("//@dartforge:unit "))
            .map(|p| p.replace('\n', " ").trim().to_string())
            .collect();
        assert_eq!(parts.len(), used.len() + 1, "{out}");
        parts
    }

    /// A definition of one half takes the other away, so each part that has a
    /// use defines both; the state is defined once.
    #[test]
    fn an_accessor_pair_is_defined_whole_in_each_part() {
        assert_eq!(units_of_a_pair(0, 0, 0), ["GS V"]);
        assert_eq!(units_of_a_pair(0, 2, 0), ["G V", "2 GS"]);
        assert_eq!(units_of_a_pair(2, 0, 0), ["S V", "2 GS"]);
        assert_eq!(units_of_a_pair(3, 3, 3), ["", "3 GS V"]);
        assert_eq!(units_of_a_pair(1, 3, 2), ["", "1 GS", "2 V", "3 GS"]);
    }

    /// The test of a class is the plain `instanceof` only where the class is
    /// always loaded.
    #[test]
    fn a_test_of_a_class_does_not_need_its_part() {
        // The units: 1 is of the import 0, 2 of the import 1, 3 of both.
        let units = dartforge_world::Units {
            sets: vec![vec![0], vec![1], vec![0, 1]],
            of_function: vec![0, 1, 2, 3],
            of_class: vec![0, 1, 3],
            ..Default::default()
        };
        let test = |class: u32| {
            let (start, end) = dartforge_emit_js::module::CLASS_MARK;
            let close = dartforge_emit_js::module::CLASS_MARK_END;
            format!("o instanceof {start}{class}{end}L.C{class}{close};\n")
        };
        let text: String = (0..4)
            .map(|f| format!("//@dartforge:f{f}\n{}{}{}", test(0), test(1), test(2)))
            .collect();
        let (out, used) = regroup(&text, &units).expect("markers");
        assert_eq!(used, [1, 2, 3]);
        let plain = |class: u32| format!("o instanceof L.C{class};\n");
        let held = |class: u32| format!("o instanceof (L.C{class} || $__dfp);\n");
        assert_eq!(
            out.split("//@dartforge:unit ").collect::<Vec<_>>(),
            [
                format!("{}{}{}", plain(0), held(1), held(2)),
                format!("1\n{}{}{}", plain(0), plain(1), plain(2)),
                format!("2\n{}{}{}", plain(0), held(1), plain(2)),
                format!("3\n{}{}{}", plain(0), held(1), plain(2)),
            ]
        );
    }
}
