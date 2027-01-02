//! Renaming of property names (`docs/JS-PRODUCAO-TAMANHO.md` §3.1).
//!
//! The **renamable** set comes from the element model, never from the text:
//! the names the emitter gives to Dart members (instance, static and
//! top-level) and to classes, outside native and interop classes. Removed
//! from that set are the names JavaScript sees: the `external` ones, the
//! members of `@JS`/`@JSExport`/native classes and the `@JSName` of the
//! latter, the names of the members exported with `@JSExport`, the words of
//! the live `JS()` *templates*, named parameters and named *record* fields (the
//! key is built at run time), the JS protocol and — already in the text — every
//! string literal shaped like an identifier (`dsend(o, "foo")`,
//! `js_util.getProperty`). A name that reaches run time as a *string* keeps its
//! source name: the program's output does not change.

use dartforge_elements::model::{ClassId, FunctionKind};
use dartforge_types::table::Type;
use rustc_hash::FxHashSet as HashSet;

/// JavaScript protocol names and host properties used by the engine,
/// emitted code or bootstrap, which must survive property minification.
const JS_PROTOCOL: &[&str] = &[
    "toString",
    "valueOf",
    "toJSON",
    "then",
    "catch",
    "finally",
    "length",
    "name",
    "message",
    "stack",
    "constructor",
    "prototype",
    "call",
    "apply",
    "bind",
    "next",
    "done",
    "value",
    "return",
    "throw",
    "get",
    "set",
    "handleEvent",
    "dartMainRunner",
    "caller",
    "callee",
    "arguments",
    "__proto__",
    "toLocaleString",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "default",
    "enumerable",
    "configurable",
    "writable",
    // Members of built-in objects that the emitter, the *bootstrap* and the
    // *templates* call directly (`$constCache.get`, `Object.create`,
    // `a.push`): a Dart member with the same name cannot be renamed.
    "create",
    "defineProperty",
    "defineProperties",
    "getOwnPropertyDescriptor",
    "getOwnPropertyNames",
    "getOwnPropertySymbols",
    "getPrototypeOf",
    "setPrototypeOf",
    "keys",
    "values",
    "entries",
    "assign",
    "freeze",
    "isFrozen",
    "seal",
    "is",
    "fromEntries",
    "has",
    "delete",
    "clear",
    "add",
    "forEach",
    "size",
    "push",
    "pop",
    "shift",
    "unshift",
    "slice",
    "splice",
    "concat",
    "join",
    "reverse",
    "sort",
    "indexOf",
    "lastIndexOf",
    "includes",
    "find",
    "findIndex",
    "filter",
    "map",
    "reduce",
    "reduceRight",
    "some",
    "every",
    "fill",
    "copyWithin",
    "flat",
    "flatMap",
    "from",
    "of",
    "isArray",
    "at",
    "charCodeAt",
    "codePointAt",
    "charAt",
    "fromCharCode",
    "fromCodePoint",
    "substring",
    "substr",
    "toUpperCase",
    "toLowerCase",
    "trim",
    "trimStart",
    "trimEnd",
    "split",
    "replace",
    "replaceAll",
    "match",
    "matchAll",
    "search",
    "startsWith",
    "endsWith",
    "padStart",
    "padEnd",
    "repeat",
    "localeCompare",
    "normalize",
    "raw",
    "exec",
    "test",
    "source",
    "flags",
    "global",
    "multiline",
    "ignoreCase",
    "unicode",
    "sticky",
    "lastIndex",
    "index",
    "input",
    "groups",
    "iterator",
    "asyncIterator",
    "hasInstance",
    "toPrimitive",
    "toStringTag",
    "for",
    "keyFor",
    "description",
    "resolve",
    "reject",
    "all",
    "allSettled",
    "race",
    "any",
    "parse",
    "stringify",
    "floor",
    "ceil",
    "round",
    "trunc",
    "abs",
    "max",
    "min",
    "pow",
    "sqrt",
    "random",
    "sign",
    "log",
    "exp",
    "isNaN",
    "isFinite",
    "isInteger",
    "isSafeInteger",
    "toFixed",
    "toPrecision",
    "toExponential",
    "parseInt",
    "parseFloat",
    "buffer",
    "byteLength",
    "byteOffset",
    "subarray",
    "BYTES_PER_ELEMENT",
    "now",
    "getTime",
    "ownKeys",
    "construct",
    "deleteProperty",
    "error",
    "warn",
    "info",
    "debug",
    "cause",
    "lineNumber",
    "columnNumber",
    "fileName",
    "stackTraceLimit",
    "captureStackTrace",
    // The pruning verifier calls these host properties of Node.
    // A Dart member with the same name must not rename the host access.
    "on",
    "exit",
    "stderr",
    "write",
];

/// What the minifier may rename and what it must keep.
#[derive(Default, Clone)]
pub struct Names {
    pub renamable: HashSet<String>,
    pub reserved: HashSet<String>,
    /// Names that the program reads from JavaScript objects: the `external`
    /// ones, those of `@JS(…)` and the words of the live `JS()` *templates*.
    pub external: HashSet<String>,
    /// Named parameters and named record fields that keep their names.
    pub keys: HashSet<String>,
    /// Labels of the program's libraries (`dartforge_emit_js::recipe_tag`):
    /// the properties of private names end with them.
    pub tags: HashSet<String>,
    /// Cohabitation groups (`docs/JS-PRODUCAO-TAMANHO.md` §13.1): for each
    /// class without subtypes, the JS names of the instance members of its
    /// whole supertype chain (superclasses, mixins, interfaces and `on`),
    /// which are the only renamable names an object of that class can carry.
    /// Two names that never share a group may get the same short name, as the
    /// field slots of `dart2js`. Empty when the sharing is off
    /// (`DARTFORGE_JSPROD_SHARED_NAMES=0`).
    pub groups: Vec<Vec<String>>,
    /// Names that may live outside the instances of the classes of
    /// [`Names::groups`]: statics and constructors (on the constructor
    /// function), top-level members, classes and the static fields of
    /// [`dartforge_emit_js::static_slots`] (on the library objects) and the
    /// runtime helpers. They never share a short name.
    pub solitary: HashSet<String>,
}

impl Names {
    /// Whether a property with this name is only of Dart objects: something of
    /// the program declares it, and nothing reads it from a JavaScript object.
    /// The renaming may still keep it (`at` of [`JS_PROTOCOL`]).
    pub fn is_only_of_dart(&self, name: &str) -> bool {
        (self.renamable.contains(name) || self.keys.contains(name)) && !self.external.contains(name)
    }
}

/// The class `c` is of the browser or of the program's JavaScript, or an export gives its
/// members to JavaScript.
fn has_interop_annotation(ctx: &dartforge_emit_js::ctx::Ctx<'_>, c: ClassId) -> bool {
    use dartforge_types::js_annotations::{ANONYMOUS, ANY_JS, EXPORT, STATIC};
    let (p, i) = (ctx.program, ctx.interner);
    let kinds = ANY_JS | ANONYMOUS | STATIC | EXPORT;
    if (ctx.js_annotations().class(c)).is_some_and(|of| of.has(kinds)) {
        return true;
    }
    let Some(d) = p
        .class(c)
        .decl
        .filter(|_| p.library(p.class(c).library).is_sdk)
    else {
        return false;
    };
    p.unit(d.unit).ast.decl(d.decl).metadata.iter().any(|a| {
        a.name.last().is_some_and(|n| {
            matches!(
                i.resolve(n.sym),
                "JS" | "JSExport" | "anonymous" | "staticInterop" | "Native" | "JsPeerInterface"
            )
        })
    })
}

/// Computes the sets from the model. `js_names` are the words of the live
/// `JS()` *templates* (`dartforge_world::World::js_names`).
pub fn compute(
    a: &dartforge_emit_js::Analysis<'_>,
    js_names: &HashSet<String>,
    named_args: Option<&rustc_hash::FxHashMap<String, String>>,
) -> Names {
    use dartforge_elements::model::ClassKind;
    use dartforge_emit_js::body::{js_member_name, static_member_name, top_level_name};
    let (p, i, table) = (a.program, a.interner, a.table);
    let ctx = a.ctx();
    let mut n = Names::default();
    for (k, l) in p.libraries.iter().enumerate() {
        if !l.is_sdk {
            n.tags.insert(dartforge_emit_js::recipe_tag(
                dartforge_elements::model::LibraryId(k as u32),
            ));
        }
    }
    // Interop: `@JS` classes, extension types (those of `package:web` are the
    // DOM) and the ones annotated as native or exported.
    let interop: Vec<bool> = (0..p.classes.len())
        .map(|k| {
            let c = ClassId(k as u32);
            has_interop_annotation(&ctx, c)
                || ctx.is_js_class(c)
                || p.class(c).kind == ClassKind::ExtensionType
        })
        .collect();
    // The JS names given by `@JS(a.b)` (class, library, member).
    let parts = |s: &str, r: &mut HashSet<String>| {
        for x in s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')) {
            if !x.is_empty() {
                r.insert(x.to_string());
            }
        }
    };
    for jc in ctx.js_classes.values() {
        if let Some(x) = &jc.name {
            parts(x, &mut n.reserved);
        }
    }
    for x in ctx
        .js_libs
        .values()
        .chain(ctx.fn_js.values())
        .chain(ctx.var_js.values())
        .flatten()
    {
        parts(x, &mut n.reserved);
    }
    n.external = n.reserved.clone();
    let from_interop = |c: Option<ClassId>| c.is_some_and(|c| interop[c.0 as usize]);
    for (k, c) in p.classes.iter().enumerate() {
        let name = i.resolve(c.name).to_string();
        if interop[k] {
            n.reserved.insert(name);
        } else {
            n.renamable.insert(name);
        }
    }
    for (k, f) in p.functions.iter().enumerate() {
        let name = i.resolve(f.name);
        if matches!(
            f.kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        ) {
            if f.external
                && f.class
                    .is_some_and(|c| ctx.js_classes.get(&c).is_some_and(|j| j.anonymous))
            {
                for param in &a.outline.functions[k].parameters {
                    if let Some(s) = param.name {
                        n.reserved
                            .insert(dartforge_emit_js::js::legacy_name(i.resolve(s)).to_string());
                    }
                }
            }
            // `C.new`, `C.name`: a class property that only the text cites
            // (`new C.new(…)`, `C.name.call(this, …)`).
            if f.class.is_some_and(|c| !interop[c.0 as usize]) {
                n.renamable.insert(if name.is_empty() {
                    "new".to_string()
                } else {
                    static_member_name(name)
                });
            }
            continue;
        }
        if name.is_empty() {
            continue;
        }
        let js = if f.class.is_some() && !f.static_ {
            js_member_name(name)
        } else if f.class.is_some() {
            static_member_name(name)
        } else if f.extension.is_none() {
            top_level_name(name)
        } else {
            // An `external` instance member of an extension on an interop
            // type is a JS property read, call or write on the receiver.
            if f.external && !f.static_ {
                n.external.insert(name.trim_end_matches("_=").to_string());
            }
            if f.external && !f.static_ && !p.library(f.library).is_sdk {
                n.reserved.insert(name.trim_end_matches("_=").to_string());
            }
            continue;
        };
        // An SDK `external` with a *patch* (`unsafeCast`, `identical`) is
        // ordinary Dart: the body comes from the patch, nothing in JS calls
        // it by name.
        let external_js = f.external && !(p.library(f.library).is_sdk && f.patched_by.is_some());
        if external_js {
            n.external.insert(js.clone());
            n.external.insert(name.to_string());
        }
        if external_js || from_interop(f.class) {
            if let Some(property) = name.strip_prefix("JS$") {
                let property = property.trim_end_matches("_=").to_string();
                if external_js {
                    n.external.insert(property.clone());
                }
                n.reserved.insert(property);
            }
            n.reserved.insert(js);
            n.reserved.insert(name.to_string());
        } else {
            n.renamable.insert(js);
        }
    }
    for v in p.variables.iter() {
        let name = i.resolve(v.name);
        if name.is_empty() || v.extension.is_some() {
            continue;
        }
        let js = if v.class.is_some() && !v.static_ {
            js_member_name(name)
        } else if v.class.is_some() {
            static_member_name(name)
        } else {
            top_level_name(name)
        };
        if v.external {
            n.external.insert(js.clone());
            n.external.insert(name.to_string());
        }
        if v.external || from_interop(v.class) {
            if let Some(property) = name.strip_prefix("JS$") {
                let property = property.trim_end_matches("_=").to_string();
                if v.external {
                    n.external.insert(property.clone());
                }
                n.reserved.insert(property);
            }
            n.reserved.insert(js);
            n.reserved.insert(name.to_string());
        } else {
            n.renamable.insert(js);
        }
    }
    // The exported members, by the name JavaScript uses: a member may be
    // annotated on its own, in a class that is not, and `@JSExport('open')` may
    // give it the name of a Dart member of another class.
    n.reserved.extend(ctx.export_names());
    // Named parameters and named record fields: the key of the arguments
    // object and the record's *getter* are built by name at run time.
    let mut positionals = 0;
    for t in 0..table.len() {
        match table.get(dartforge_types::table::TypeId(t as u32)) {
            Type::Function { named, .. } => {
                for (s, _, _) in named.iter() {
                    // With the named-argument map (`named_args.rs`) the key is
                    // the short one, and the source name stays free for the
                    // members of the same name.
                    let name = i.resolve(*s);
                    match named_args.and_then(|m| m.get(name)) {
                        Some(short) => n.reserved.insert(short.clone()),
                        None => {
                            n.keys.insert(name.to_string());
                            n.reserved.insert(name.to_string())
                        }
                    };
                }
            }
            Type::Record {
                positional, named, ..
            } => {
                for (s, _) in named.iter() {
                    n.keys.insert(i.resolve(*s).to_string());
                    n.reserved.insert(i.resolve(*s).to_string());
                }
                positionals = positionals.max(positional.len());
            }
            _ => {}
        }
    }
    // The names of the call sites' named arguments: a dynamic call puts them
    // in the arguments object (`d.m(alpha: 1)` gives `{alpha: 1}`) whether or
    // not a function declares them, and `noSuchMethod` reads them back as the
    // `Symbol`s of `Invocation.namedArguments`. A name that no function type
    // has would otherwise be renamed along with a member of the same name.
    let mut labels: HashSet<dartforge_intern::SymbolId> = HashSet::default();
    for u in &p.units {
        for e in &u.ast.exprs {
            if let dartforge_frontend::ast::ExprKind::Call { arguments, .. } = &e.kind {
                labels.extend(arguments.args.iter().filter_map(|x| x.name).map(|x| x.sym));
            }
        }
    }
    for s in labels {
        let name = i.resolve(s);
        match named_args.and_then(|m| m.get(name)) {
            Some(short) => n.reserved.insert(short.clone()),
            None => {
                n.keys.insert(name.to_string());
                n.reserved.insert(name.to_string())
            }
        };
    }
    // The positional getters (`$1`, `$2`, ...) of every record shape, the
    // program's and the SDK's (`Iterable.indexed`): the record class names
    // them `"$" + index` at run time, so a Dart member of the same name
    // (`const int $1 = 0x31;` of the `charcode` package, a static, an
    // extension or extension type member) must not make them renamable.
    for k in 1..=positionals {
        n.keys.insert(format!("${k}"));
        n.reserved.insert(format!("${k}"));
    }
    // The helpers that the *bootstrap* and the emitter hang on `dart`, on
    // each library, on the record shapes (`$constRecords`) and on the generic
    // functions (`$constInstances`): names of the
    // generated JS, used only by the text itself.
    for x in [
        "privateName",
        "lateFields",
        "$constCache",
        "$C",
        "$constRecords",
        "$constTearOffs",
        "$constInstances",
    ] {
        n.renamable.insert(x.to_string());
    }
    // The static fields that the library objects hold under names of the
    // emitter's own. Solitary: an instance member of the program may have the
    // same name (`int Holder$left`), and two of those may share a short name,
    // which two fields of one library object must not.
    for x in ctx.static_slots().names() {
        n.renamable.insert(x.to_string());
        n.solitary.insert(x.to_string());
    }
    // `new` in the *templates* (`#.new = function`,
    // `Object.getPrototypeOf(#).new`) is the Dart constructor, never a
    // JavaScript property: renamed along with it.
    n.reserved
        .extend(js_names.iter().filter(|w| *w != "new").cloned());
    if js_names.is_empty() {
        // Without a world the live *templates* are not known: any name may be
        // read by one.
        n.external = n.renamable.union(&n.keys).cloned().collect();
    }
    n.external.extend(js_names.iter().cloned());
    n.reserved.extend(JS_PROTOCOL.iter().map(|s| s.to_string()));
    // The `@JSName` of the members of native classes (`textContent` of
    // `Node.text`, `appendChild` of `Node.append`): the emitted member reads
    // or writes the host property by that name, so a Dart member that has the
    // same name must not make it renamable. Only a collision changes the sets:
    // without one, nothing renames the name and the text stays the same.
    for x in ctx.js_names.values() {
        if n.renamable.contains(x) || n.keys.contains(x) {
            n.reserved.insert(x.clone());
            n.external.insert(x.clone());
        }
    }
    if std::env::var("DARTFORGE_JSPROD_SHARED_NAMES").map_or(true, |v| v != "0") {
        cohabitation(a, &mut n);
    }
    n
}

/// Fills [`Names::groups`] and [`Names::solitary`] from the element model.
///
/// An instance member of class `C` gives the names its emission may use on
/// the instances: the member name ([`dartforge_emit_js::body::js_member_name`]) and, for a program
/// library, the private or storage property
/// ([`dartforge_emit_js::production_private_name`]). The SDK's private names
/// are symbols and do not matter here. Every other element (static,
/// constructor, top-level, class) puts all of its spellings in the solitary
/// set, and a renamed name that no group knows is treated as solitary by the
/// assignment: an unknown name never shares.
///
/// The groups are conservative: the interfaces' members are included (a
/// `noSuchMethod` forwarder puts them on the class), and so are dead classes.
fn cohabitation(a: &dartforge_emit_js::Analysis<'_>, n: &mut Names) {
    use dartforge_emit_js::body::{js_member_name, static_member_name, top_level_name};
    use dartforge_emit_js::production_private_name;
    let (p, i) = (a.program, a.interner);
    let classes = p.classes.len();
    let mut declared: Vec<HashSet<String>> = vec![HashSet::default(); classes];
    let spellings =
        |name: &str, lib: dartforge_elements::model::LibraryId, out: &mut dyn FnMut(String)| {
            let sdk = p.library(lib).is_sdk;
            if name.starts_with('_') {
                if !sdk {
                    out(production_private_name(name, lib));
                }
            } else {
                out(name.to_string());
                if !sdk {
                    out(production_private_name(name, lib));
                }
            }
        };
    for f in p.functions.iter() {
        let name = i.resolve(f.name);
        if name.is_empty() || f.extension.is_some() {
            continue;
        }
        let instance = f.class.is_some()
            && !f.static_
            && !matches!(
                f.kind,
                FunctionKind::Constructor | FunctionKind::SyntheticConstructor
            );
        if instance {
            let c = f.class.map_or(0, |c| c.0 as usize);
            let js = js_member_name(name.trim_end_matches('='));
            spellings(&js, f.library, &mut |x| {
                declared[c].insert(x);
            });
        } else {
            for x in [
                name.to_string(),
                static_member_name(name),
                top_level_name(name),
            ] {
                spellings(&x, f.library, &mut |y| {
                    n.solitary.insert(y);
                });
            }
        }
    }
    for v in p.variables.iter() {
        let name = i.resolve(v.name);
        if name.is_empty() || v.extension.is_some() {
            continue;
        }
        if v.class.is_some() && !v.static_ {
            let c = v.class.map_or(0, |c| c.0 as usize);
            let js = js_member_name(name);
            spellings(&js, v.library, &mut |x| {
                declared[c].insert(x);
            });
        } else {
            for x in [
                name.to_string(),
                static_member_name(name),
                top_level_name(name),
            ] {
                spellings(&x, v.library, &mut |y| {
                    n.solitary.insert(y);
                });
            }
        }
    }
    for c in p.classes.iter() {
        let name = i.resolve(c.name);
        spellings(name, c.library, &mut |y| {
            n.solitary.insert(y);
        });
    }
    for x in [
        "privateName",
        "lateFields",
        "$constCache",
        "$C",
        "$constRecords",
        "$constTearOffs",
        "$constInstances",
        "new",
    ] {
        n.solitary.insert(x.to_string());
    }
    // Only the classes without subtypes: the names of a class are a subset of
    // those of each of its subtypes.
    let h = dartforge_world::Hierarchy::new(p, i);
    let mut leaf = vec![true; classes];
    for c in 0..classes {
        for s in h.supertypes(ClassId(c as u32)) {
            if s.0 as usize != c {
                leaf[s.0 as usize] = false;
            }
        }
    }
    for (c, _) in leaf.iter().enumerate().filter(|(_, l)| **l) {
        let mut g: HashSet<&String> = HashSet::default();
        for s in h.supertypes(ClassId(c as u32)) {
            g.extend(declared[s.0 as usize].iter());
        }
        if !g.is_empty() {
            let mut g: Vec<String> = g.into_iter().cloned().collect();
            g.sort_unstable();
            n.groups.push(g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    #[ignore = "requires Node on PATH"]
    fn pruning_verifier_keeps_node_stderr_and_exit() {
        let names = Names {
            renamable: ["exit", "on", "stderr", "write"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            reserved: JS_PROTOCOL.iter().map(|s| s.to_string()).collect(),
            ..Names::default()
        };
        let js = crate::bundle::assemble(
            "",
            &[],
            "dart_podado('missing')",
            crate::bundle::STUB_PREAMBLE,
        );
        let minified = crate::minify::minify_with_properties(&js, &names)
            .unwrap()
            .0;
        let mut node = Command::new("node")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        node.stdin
            .take()
            .unwrap()
            .write_all(minified.as_bytes())
            .unwrap();
        let run = node.wait_with_output().unwrap();
        assert_eq!(
            run.status.code(),
            Some(97),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(run.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&run.stderr).replace("\r\n", "\n"),
            "DARTFORGE-PODADO: missing\n"
        );
    }
}
