//! JavaScript emission in the DDC module contract (docs/EMISSAO-DDC.md).
//!
//! One ES6 module per user library, linking against `dart_sdk.js`.
#![allow(
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::collapsible_else_if
)]

/// The class of the JavaScript `Map` behind a `CustomHashMap`, which finds a
/// key in its buckets (`_keyMap`) with the equality it was given and then
/// goes to this map with the key of the bucket. The equality may keep apart
/// keys that a `Map` joins (`SameValueZero`):
/// * `-0` and `0` (JS380): the key `-0` goes in as the map itself;
/// * each `NaN` (JS382), when `NaN == NaN` is false: the key of a `NaN` is an
///   object of its own for its slot of the bucket (`nan`, kept by slot in the
///   `$nan` array of the bucket, which `splice` keeps in step).
///
/// `keys`, `entries`, `forEach` and the iteration give `-0` and `NaN` back. A
/// map that never had either reads with the methods of `Map`, and each other
/// access pays one `=== 0`. Shared by the patch of the SDK sources
/// (`sdk_patches.rs`) and of `dart_sdk.js` ([`patch_dart_sdk`]).
macro_rules! custom_hash_map_table_js {
    () => {
        r#"(() => {
  class Nan {}
  class CustomHashMapTable extends Map {
    get(k) {
      return super.get(k === 0 && 1 / k < 0 ? this : k);
    }
    has(k) {
      return super.has(k === 0 && 1 / k < 0 ? this : k);
    }
    delete(k) {
      return super.delete(k === 0 && 1 / k < 0 ? this : k);
    }
    set(k, v) {
      if (k === 0 && 1 / k < 0) {
        this.$wrapped = true;
        k = this;
      }
      return super.set(k, v);
    }
    nan(bucket, i) {
      let keys = bucket.$nan;
      if (keys === void 0) keys = bucket.$nan = [];
      let k = keys[i];
      if (k === void 0) {
        k = keys[i] = new Nan();
        this.$wrapped = true;
      }
      return k;
    }
    splice(bucket, i) {
      bucket.splice(i, 1);
      if (bucket.$nan !== void 0) bucket.$nan.splice(i, 1);
    }
    keys() {
      let i = super.keys();
      if (this.$wrapped !== true) return i;
      return (function* (t) {
        for (let k of i) yield k === t ? -0 : k instanceof Nan ? NaN : k;
      })(this);
    }
    entries() {
      let i = super.entries();
      if (this.$wrapped !== true) return i;
      return (function* (t) {
        for (let e of i) yield e[0] === t ? [-0, e[1]] : e[0] instanceof Nan ? [NaN, e[1]] : e;
      })(this);
    }
    forEach(f, a) {
      for (let e of this.entries()) f.call(a, e[1], e[0], this);
    }
  }
  CustomHashMapTable.prototype[Symbol.iterator] = CustomHashMapTable.prototype.entries;
  return CustomHashMapTable;
})()"#
    };
}

/// [`custom_hash_map_table_js`] for the JavaScript `Set` behind a
/// `CustomHashSet`.
macro_rules! custom_hash_set_table_js {
    () => {
        r#"(() => {
  class Nan {}
  class CustomHashSetTable extends Set {
    has(k) {
      return super.has(k === 0 && 1 / k < 0 ? this : k);
    }
    delete(k) {
      return super.delete(k === 0 && 1 / k < 0 ? this : k);
    }
    add(k) {
      if (k === 0 && 1 / k < 0) {
        this.$wrapped = true;
        k = this;
      }
      return super.add(k);
    }
    nan(bucket, i) {
      let keys = bucket.$nan;
      if (keys === void 0) keys = bucket.$nan = [];
      let k = keys[i];
      if (k === void 0) {
        k = keys[i] = new Nan();
        this.$wrapped = true;
      }
      return k;
    }
    splice(bucket, i) {
      bucket.splice(i, 1);
      if (bucket.$nan !== void 0) bucket.$nan.splice(i, 1);
    }
    values() {
      let i = super.values();
      if (this.$wrapped !== true) return i;
      return (function* (t) {
        for (let k of i) yield k === t ? -0 : k instanceof Nan ? NaN : k;
      })(this);
    }
    entries() {
      let i = super.entries();
      if (this.$wrapped !== true) return i;
      return (function* (t) {
        for (let e of i) {
          let k = e[0] === t ? -0 : e[0] instanceof Nan ? NaN : e[0];
          yield k === e[0] ? e : [k, k];
        }
      })(this);
    }
    forEach(f, a) {
      for (let k of this.values()) f.call(a, k, k, this);
    }
  }
  CustomHashSetTable.prototype.keys = CustomHashSetTable.prototype.values;
  CustomHashSetTable.prototype[Symbol.iterator] = CustomHashSetTable.prototype.values;
  return CustomHashSetTable;
})()"#
    };
}

/// The classes of the JavaScript `Map` and `Set` behind the `LinkedMap`,
/// `LinkedSet`, `IdentityMap` and `IdentitySet` of `dart_sdk.js` (the
/// development profile; the production one patches the places where a key
/// goes in, `_oddKey` in `sdk_patches.rs`), which compare with
/// `SameValueZero`:
/// * `-0.0 == 0.0`, and the collection holds the zero added first, as on the
///   VM (JS164): the table notes `$negativeZero` when a zero comes in and it
///   had none;
/// * `NaN == NaN` is false, and each `NaN` that comes in is a key of its own
///   that no read finds (JS401): it goes in as an object of its own (`Nan`),
///   and the table notes `$nan`.
///
/// From a `-0` or a `NaN` on, `keys`, `values` and `entries` give them back.
/// Where a key goes in, one that is not a number pays a `typeof` in place of
/// the `=== 0` it paid before, and a number above zero one comparison more;
/// nothing changes where a key is read.
macro_rules! first_zero_map_js {
    () => {
        r#"(() => {
  class Nan {}
  class FirstZeroMap extends Map {
    set(k, v) {
      if (typeof k === "number" && !(k > 0 || k < 0)) {
        if (k !== k) {
          this.$nan = true;
          k = new Nan();
        } else if (!super.has(0)) this.$negativeZero = 1 / k < 0;
      }
      return super.set(k, v);
    }
    keys() {
      let i = super.keys();
      if (this.$negativeZero !== true && this.$nan !== true) return i;
      return (function* (t) {
        for (let k of i) yield k === 0 && t.$negativeZero === true ? -0 : k instanceof Nan ? NaN : k;
      })(this);
    }
    entries() {
      let i = super.entries();
      if (this.$negativeZero !== true && this.$nan !== true) return i;
      return (function* (t) {
        for (let e of i) {
          yield e[0] === 0 && t.$negativeZero === true ? [-0, e[1]] : e[0] instanceof Nan ? [NaN, e[1]] : e;
        }
      })(this);
    }
    forEach(f, a) {
      for (let e of this.entries()) f.call(a, e[1], e[0], this);
    }
  }
  FirstZeroMap.prototype[Symbol.iterator] = FirstZeroMap.prototype.entries;
  return FirstZeroMap;
})()"#
    };
}

/// [`first_zero_map_js`] for the JavaScript `Set`.
macro_rules! first_zero_set_js {
    () => {
        r#"(() => {
  class Nan {}
  class FirstZeroSet extends Set {
    add(k) {
      if (typeof k === "number" && !(k > 0 || k < 0)) {
        if (k !== k) {
          this.$nan = true;
          k = new Nan();
        } else if (!super.has(0)) this.$negativeZero = 1 / k < 0;
      }
      return super.add(k);
    }
    values() {
      let i = super.values();
      if (this.$negativeZero !== true && this.$nan !== true) return i;
      return (function* (t) {
        for (let k of i) yield k === 0 && t.$negativeZero === true ? -0 : k instanceof Nan ? NaN : k;
      })(this);
    }
    entries() {
      let i = super.entries();
      if (this.$negativeZero !== true && this.$nan !== true) return i;
      return (function* (t) {
        for (let e of i) {
          yield e[0] === 0 && t.$negativeZero === true ? [-0, -0] : e[0] instanceof Nan ? [NaN, NaN] : e;
        }
      })(this);
    }
    forEach(f, a) {
      for (let k of this.values()) f.call(a, k, k, this);
    }
  }
  FirstZeroSet.prototype.keys = FirstZeroSet.prototype.values;
  FirstZeroSet.prototype[Symbol.iterator] = FirstZeroSet.prototype.values;
  return FirstZeroSet;
})()"#
    };
}

mod accessor_inline;
mod async_machine;
pub mod body;
pub mod call;
mod call_inline;
pub mod checks;
mod closed_list_window;
mod const_slots;
mod counter_loops;
pub mod ctx;
mod deferred;
mod entry_checks;
pub mod expr;
pub mod extension_type;
mod field_holders;
mod field_writes;
pub mod filter;
mod fresh_list_append;
pub mod js;
mod js_export;
mod late_once;
pub mod module;
mod nonnegative;
pub mod own_sdk;
mod page_reads;
pub mod pattern;
mod proven_array;
pub use dartforge_analysis::rejection;
pub mod sdk_patches;
mod settled;
mod ssa;
pub mod static_slots;
mod super_parameters;
mod super_uses;
pub mod type_check;
mod typed_loops;
mod typed_read_guards;

/// What a private name given to [`module::ModState::private_sym`] is.
enum PrivateName<'a> {
    /// `C.x`: the storage of a field behind accessors.
    Storage(&'a str, &'a str),
    /// `_#C#x` and, with `true`, `_#C#x#isSet`: the storage of a `late` field.
    Late(&'a str, &'a str, bool),
    /// A name of the program, or one derived from it (`_x=`).
    Declared(&'a str),
}

impl<'a> PrivateName<'a> {
    fn of(name: &'a str) -> Self {
        // `#` and `.` are in no name of the program.
        if let Some((class, field)) = name.strip_prefix("_#").and_then(|r| r.split_once('#')) {
            return match field.strip_suffix("#isSet") {
                Some(field) => Self::Late(class, field, true),
                None => Self::Late(class, field, false),
            };
        }
        match name.split_once('.') {
            Some((class, field)) => Self::Storage(class, field),
            None => Self::Declared(name),
        }
    }
}

/// The property of a private name (or of a field storage, `C.x`/`_#C#x`) of a
/// program library in the production profile ([`module::ModState::private_sym`]):
/// the name with `.`/`#` replaced by `$` and the library tag at the end. The
/// storage of a class without a leading `_` starts with `$`.
///
/// Two names never give the same property, whatever `$` the program writes:
/// * a declared name with a `$` has a `0` before the tag, which no tag starts
///   with (the one of library 0 is `0` itself), so it is no storage and
///   [`dart_name_of_private`] still reads it;
/// * a storage whose class or field has a `$` starts with `_$$`, its kind and
///   the length of the class name;
/// * the public names with the shape of a storage are escaped by
///   [`body::js_member_name`].
pub fn production_private_name(name: &str, lib: dartforge_elements::model::LibraryId) -> String {
    let tag = recipe_tag(lib);
    let (kind, class, field) = match PrivateName::of(name) {
        PrivateName::Declared(n) => {
            let prefix = if n.starts_with('_') { "" } else { "$" };
            return if n.contains('$') {
                format!("{prefix}{n}$0{}", &tag[1..])
            } else {
                format!("{prefix}{n}{tag}")
            };
        }
        PrivateName::Storage(class, field) => ("s", class, field),
        PrivateName::Late(class, field, false) => ("l", class, field),
        PrivateName::Late(class, field, true) => ("i", class, field),
    };
    if class.contains('$') || field.contains('$') {
        return format!("_$${kind}{}{class}${field}{tag}", class.len());
    }
    match kind {
        "s" if class.starts_with('_') => format!("{class}${field}{tag}"),
        "s" => format!("${class}${field}{tag}"),
        "l" => format!("_${class}${field}{tag}"),
        _ => format!("_${class}${field}$isSet{tag}"),
    }
}

/// The variable of a module that holds the `Symbol` of the private `name` of
/// the library whose identifier is `ident` (development, and the SDK's own
/// libraries in production). The short form is only for the names that it
/// separates from the identifier and from each other; the long one has the kind
/// and the lengths. The names of the SDK (`sdk`) are a fixed set.
pub(crate) fn private_variable(ident: &str, name: &str, sdk: bool) -> String {
    let plain = |s: &str| !s.contains('$');
    let word = |s: &str| {
        let s = s.strip_prefix('_').unwrap_or(s);
        !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric())
    };
    let (separated, kind, class) = match PrivateName::of(name) {
        PrivateName::Storage(c, f) => (word(c) && plain(f), 's', c.len()),
        PrivateName::Late(c, f, set) => {
            (plain(c) && plain(f), if set { 'i' } else { 'l' }, c.len())
        }
        PrivateName::Declared(n) => match n.strip_suffix('=') {
            Some(n) => (word(n), 'w', 0),
            None => (word(n), 'd', 0),
        },
    };
    let safe = module::js_safe(name);
    if sdk || separated && plain(ident) && !ident.ends_with('_') {
        return format!("$P_{ident}_{safe}");
    }
    format!("$P{}_{ident}_{kind}{class}_{safe}", ident.len())
}

/// The Dart name of a [`production_private_name`] property (without the tag),
/// when the text has its shape.
pub fn dart_name_of_private(s: &str) -> Option<&str> {
    if !s.starts_with('_') {
        return None;
    }
    let (base, tag) = s.rsplit_once('$')?;
    (!base.is_empty()
        && !tag.is_empty()
        && tag
            .bytes()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase()))
    .then_some(base)
}

/// Classes that get the one-letter ids in the rti recipes of SDK mode
/// ([`recipe_ids`]): the ones that show up most in any program.
const FREQUENT_CLASSES: &[(&str, &str)] = &[
    ("dart:core", "int"),
    ("dart:core", "String"),
    ("dart:core", "bool"),
    ("dart:core", "double"),
    ("dart:core", "num"),
    ("dart:core", "Object"),
    ("dart:core", "Null"),
    ("dart:core", "List"),
    ("dart:core", "Map"),
    ("dart:core", "Iterable"),
    ("dart:core", "Function"),
    ("dart:async", "Future"),
    ("dart:core", "Set"),
    ("dart:core", "Type"),
    ("dart:core", "Record"),
    ("dart:core", "Symbol"),
    ("dart:core", "Comparable"),
    ("dart:core", "Iterator"),
    ("dart:core", "MapEntry"),
    ("dart:core", "Duration"),
    ("dart:core", "DateTime"),
    ("dart:core", "StackTrace"),
    ("dart:core", "Enum"),
    ("dart:core", "Pattern"),
    ("dart:core", "Match"),
    ("dart:core", "Error"),
    ("dart:core", "Exception"),
    ("dart:async", "Stream"),
    ("dart:async", "StreamSubscription"),
    ("dart:async", "Completer"),
    ("dart:async", "FutureOr"),
    ("dart:_interceptors", "JSArray"),
    ("dart:_interceptors", "JSString"),
    ("dart:_interceptors", "JSNumber"),
    ("dart:_interceptors", "JSInt"),
    ("dart:_interceptors", "JSBool"),
    ("dart:_interceptors", "JSObject"),
    ("dart:_interceptors", "LegacyJavaScriptObject"),
    ("dart:_interceptors", "JavaScriptObject"),
    ("dart:_interceptors", "JavaScriptFunction"),
    ("dart:_interceptors", "NativeError"),
    ("dart:_js_helper", "TrustedGetRuntimeType"),
    ("dart:_internal", "EfficientLengthIterable"),
    ("dart:collection", "LinkedHashMap"),
    ("dart:collection", "LinkedHashSet"),
    ("dart:collection", "ListBase"),
    ("dart:collection", "MapBase"),
];

/// First character of a recipe id ([`recipe_ids`]).
pub const ID_FIRST: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_$";
/// Following characters of a recipe id.
pub const ID_NEXT: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_$0123456789";

/// The ordinal of an id from [`recipe_ids`] (the inverse of the numbering):
/// `a` is 0, `$` is 53, `aa` is 54.
///
/// ```
/// assert_eq!(dartforge_emit_js::id_number("a"), Some(0));
/// assert_eq!(dartforge_emit_js::id_number("aa"), Some(54));
/// assert_eq!(dartforge_emit_js::id_number("ba"), Some(55));
/// assert_eq!(dartforge_emit_js::id_number("ab"), Some(54 + 54));
/// // Any text of a program may ask: no id has a number this large.
/// assert_eq!(dartforge_emit_js::id_number("aaaaaaaaaaaaa"), None);
/// ```
pub fn id_number(id: &str) -> Option<usize> {
    let b = id.as_bytes();
    let first = *b.first()?;
    let mut n = ID_FIRST.iter().position(|c| *c == first)?;
    let mut weight = ID_FIRST.len();
    for c in &b[1..] {
        let digit = ID_NEXT.iter().position(|x| x == c)? + 1;
        n = n.checked_add(digit.checked_mul(weight)?)?;
        weight = weight.checked_mul(ID_NEXT.len())?;
    }
    Some(n)
}

/// The short id of each class (index: `ClassId`) in the rti recipes of SDK mode
/// (`Ctx::class_recipe`, `docs/JS-PRODUCAO-TAMANHO.md` §9.5): first the
/// `FREQUENT_CLASSES`, then the others in program order, each one with the
/// next name of the sequence `a`, `b`, …, `$`, `aa`, `ba`… (the first letter out
/// of 54, the following ones out of 64). A function of the program only: the
/// emitter, the checker and the name table arrive at the same id.
pub fn recipe_ids(
    program: &dartforge_elements::model::Program,
    interner: &dartforge_intern::Interner,
) -> Vec<String> {
    recipe_ids_ranked(program, interner, |_, _| 0u8)
}

/// Like [`recipe_ids`], with the classes ordered by `rank` first (lower
/// first; inside a rank, the `FREQUENT_CLASSES` and then program order). The
/// production profile ranks by the closed world, so that the live classes get
/// the short ids and the name table has no holes for dead ones; whoever
/// emits, checks or tabulates the text must use the same ranking.
pub fn recipe_ids_ranked<K: Ord>(
    program: &dartforge_elements::model::Program,
    interner: &dartforge_intern::Interner,
    rank: impl Fn(dartforge_elements::model::ClassId, bool) -> K,
) -> Vec<String> {
    use dartforge_elements::model::{ClassId, Element};
    const FIRST: &[u8] = ID_FIRST;
    const OTHERS: &[u8] = ID_NEXT;
    let name = |mut n: usize| -> String {
        let mut s = vec![FIRST[n % FIRST.len()]];
        n /= FIRST.len();
        while n > 0 {
            n -= 1;
            s.push(OTHERS[n % OTHERS.len()]);
            n /= OTHERS.len();
        }
        String::from_utf8(s).unwrap_or_default()
    };
    // Position among the frequent classes (`usize::MAX` for the others).
    let mut frequent = vec![usize::MAX; program.classes.len()];
    for (k, (uri, n)) in FREQUENT_CLASSES.iter().enumerate() {
        let Some(lib) = program.libraries.iter().position(|l| l.uri == *uri) else {
            continue;
        };
        let Some(sym) = interner.lookup(n) else {
            continue;
        };
        if let Some(Element::Class(c)) = program
            .library(dartforge_elements::model::LibraryId(lib as u32))
            .declared
            .get(&sym)
            .and_then(|b| b.getter)
            && frequent[c.0 as usize] == usize::MAX
        {
            frequent[c.0 as usize] = k;
        }
    }
    let mut order: Vec<(K, usize, u32)> = (0..program.classes.len() as u32)
        .map(|i| {
            let f = frequent[i as usize];
            (rank(ClassId(i), f != usize::MAX), f, i)
        })
        .collect();
    order.sort();
    let order = order.into_iter().map(|(_, _, i)| ClassId(i));
    let mut out = vec![String::new(); program.classes.len()];
    for (k, c) in order.into_iter().enumerate() {
        out[c.0 as usize] = name(k);
    }
    out
}

/// The `dart:core` function a production SDK patch provides for a call of
/// `fid` with `positional` positional arguments and no named or type
/// arguments (`Object.hash(a, b)` → `_hash2(a, b)`); the emitter writes the
/// call to it and the closed world (`dartforge_world`) uses it instead of
/// `fid`. `None` when `fid` has no specialization or the patch is absent.
pub fn arity_specialization(
    program: &dartforge_elements::model::Program,
    interner: &dartforge_intern::Interner,
    fid: dartforge_elements::model::FunctionElementId,
    positional: usize,
) -> Option<dartforge_elements::model::FunctionElementId> {
    use dartforge_elements::model::Element;
    let core = program.core?;
    let f = program.function(fid);
    let class = f.class?;
    if f.library != core
        || !f.static_
        || interner.resolve(program.class(class).name) != "Object"
        || interner.resolve(f.name) != "hash"
        || !(2..=20).contains(&positional)
    {
        return None;
    }
    match program
        .library(core)
        .declared
        .get(&interner.lookup(&format!("_hash{positional}"))?)?
        .getter?
    {
        Element::Function(g) if program.function(g).library == core => Some(g),
        _ => None,
    }
}

/// The `dart:core` function a production SDK patch provides for a call of
/// the top-level `print` with one positional argument: `_printLine`, which
/// takes the line already converted (the emitter converts the argument as
/// an interpolation would, by its static type). The closed world
/// (`dartforge_world`) uses the same rule. `None` when `fid` is not
/// `print` or the patch is absent (`DARTFORGE_JSPROD_PRINT_LINE=0`).
pub fn print_line_specialization(
    program: &dartforge_elements::model::Program,
    interner: &dartforge_intern::Interner,
    fid: dartforge_elements::model::FunctionElementId,
    positional: usize,
) -> Option<dartforge_elements::model::FunctionElementId> {
    use dartforge_elements::model::Element;
    let core = program.core?;
    let f = program.function(fid);
    if f.library != core
        || f.class.is_some()
        || positional != 1
        || interner.resolve(f.name) != "print"
    {
        return None;
    }
    match program
        .library(core)
        .declared
        .get(&interner.lookup("_printLine")?)?
        .getter?
    {
        Element::Function(g) if program.function(g).library == core => Some(g),
        _ => None,
    }
}

/// Short library tag in the rti recipes of the production profile
/// (`Ctx::class_recipe` in SDK mode): `$` + the id in base 36. It starts with
/// `$`, which no SDK library identifier uses.
pub fn recipe_tag(lib: dartforge_elements::model::LibraryId) -> String {
    let mut n = lib.0;
    let mut d: Vec<u8> = Vec::new();
    loop {
        let r = (n % 36) as u8;
        d.push(if r < 10 { b'0' + r } else { b'a' + r - 10 });
        n /= 36;
        if n == 0 {
            break;
        }
    }
    d.reverse();
    format!("${}", String::from_utf8(d).unwrap_or_default())
}
pub mod ty;

/// Language options (`--language-version`, `--enable-experiment`) of the caller of
/// [`compile_with`]; see `docs/VERSOES-LINGUAGEM.md`.
pub use dartforge_elements::sdk::LanguageOptions;

/// What `dartdevc` declares for `fromEnvironment` (`addGeneratedVariables`),
/// over a definition of the user: the development profile runs the asserts.
pub const DEVELOPMENT_DECLARATION: &str = "dart.web.assertions_enabled=true";

use dartforge_diagnostics::Diagnostic;
use dartforge_elements::model::Program;
use dartforge_intern::Interner;
use dartforge_types::resolve::OutlineTypes;
use dartforge_types::resolved::BodyTypes;
use dartforge_types::table::{CoreTypes, TypeTable};

/// Emission result: the modules (file name, text) and `main.mjs`.
pub struct Emitted {
    pub modules: Vec<(String, String)>,
    pub entry: String,
    /// The module of every library of the program, emitted this time or not.
    pub paths: std::sync::Arc<std::collections::BTreeSet<String>>,
}

/// The analyzed program (elements, outline, bodies), handed to callers compiling
/// in the production profile so they can compute the closed world before emitting.
pub struct Analysis<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a TypeTable,
    pub core: &'a CoreTypes,
    pub outline: &'a OutlineTypes,
    pub bodies: &'a BodyTypes,
}

impl<'a> Analysis<'a> {
    /// Emission context without a filter (for queries: interop, JS names).
    pub fn ctx(&self) -> ctx::Ctx<'a> {
        ctx::Ctx::new(
            self.program,
            self.interner,
            self.table,
            self.core,
            self.outline,
            self.bodies,
        )
    }

    /// [`Analysis::ctx`] with the facts that the emissions of this program share, for a
    /// question between two of them. `emissions` must be of this analysis.
    pub fn ctx_of(&self, emissions: &mut Emissions) -> ctx::Ctx<'a> {
        ctx::Ctx::with_facts(
            self.program,
            self.interner,
            self.table,
            self.core,
            self.outline,
            self.bodies,
            &mut emissions.facts,
        )
    }

    /// Emits the program. `filter: None` is exactly [`emit_program`].
    pub fn emit<'b>(&'b self, filter: Option<&'b dyn filter::Liveness>) -> Result<Emitted, String> {
        let mut ctx: ctx::Ctx<'b> = ctx::Ctx::new(
            self.program,
            self.interner,
            self.table,
            self.core,
            self.outline,
            self.bodies,
        );
        ctx.filter = filter;
        module::emit_with_cache(&ctx, None, None).map_err(|ds| {
            ds.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }

    /// Emits the program **and the SDK** through our own pipeline (SDK mode,
    /// [`own_sdk`]; `docs/JS-PRODUCAO-SDK-PROPRIO.md`). The SDK bodies must
    /// have been inferred ([`SdkBodies::Inferred`]).
    ///
    /// # Errors
    ///
    /// The language errors found during emission, one per line.
    pub fn emit_with_sdk<'b>(
        &'b self,
        filter: Option<&'b dyn filter::Liveness>,
    ) -> Result<EmittedWithSdk, String> {
        self.emit_part_with_sdk(filter, None, &mut Emissions::default(), None)
    }

    /// Like [`Analysis::emit_with_sdk`], but with `part` the program modules
    /// are only those of its libraries. The result does not run: it is for
    /// reading what those modules and the SDK cite. `emissions` keeps what
    /// one emission of this program leaves to the next. With `threads`, the
    /// classes and libraries are emitted on several; the text is the same.
    ///
    /// # Errors
    ///
    /// The language errors found during emission, one per line.
    pub fn emit_part_with_sdk<'b>(
        &'b self,
        filter: Option<&'b dyn filter::Liveness>,
        part: Option<&Part>,
        emissions: &mut Emissions,
        threads: Option<Threads<'_>>,
    ) -> Result<EmittedWithSdk, String> {
        let mut ctx: ctx::Ctx<'b> = ctx::Ctx::with_facts(
            self.program,
            self.interner,
            self.table,
            self.core,
            self.outline,
            self.bodies,
            &mut emissions.facts,
        );
        let mode = (emissions.sdk)
            .get_or_insert_with(|| std::sync::Arc::new(own_sdk::SdkMode::new(&ctx)))
            .clone();
        ctx.sdk = Some(mode);
        ctx.filter = filter;
        let join = |ds: Vec<Diagnostic>| {
            ds.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let only = part.map(|p| &p.libraries);
        // The type check reports what one context saw.
        let fragments = threads
            .filter(|t| t.jobs > 1 && ctx.type_check.is_none())
            .map(|t| module::emit_fragments(&ctx, only, t.jobs, t.filter))
            .map(std::cell::RefCell::new);
        let emitted = module::emit_with_cache(&ctx, only, fragments.as_ref()).map_err(join)?;
        let (sdk, mut dartx) = own_sdk::emit_sdk_module(&ctx, fragments.as_ref());
        let errors = std::mem::take(&mut *ctx.errors.borrow_mut());
        if !errors.is_empty() {
            return Err(join(errors));
        }
        // The `dartx` symbols that the program modules reference in the prelude
        // (`var $x = dartx.x;`), so the *bootstrap* creates each of them once.
        for (_, t) in &emitted.modules {
            for line in t.lines() {
                let Some(r) = line.strip_prefix("var $") else {
                    continue;
                };
                let Some((_, value)) = r.split_once(" = dartx") else {
                    continue;
                };
                let value = value.trim_end_matches(';');
                if let Some(n) = value.strip_prefix('.') {
                    dartx.insert(n.to_string());
                } else if let Some(n) = value
                    .strip_prefix("[\"")
                    .and_then(|x| x.strip_suffix("\"]"))
                {
                    dartx.insert(n.replace("\\\\", "\\").replace("\\\"", "\""));
                }
            }
        }
        let late_fields = part.is_some_and(|p| p.late_fields)
            || sdk.contains("dart.lateFields(")
            || emitted
                .modules
                .iter()
                .any(|(_, t)| t.contains("dart.lateFields("));
        let bootstrap = own_sdk::bootstrap(&ctx, &dartx, late_fields);
        Ok(EmittedWithSdk {
            emitted,
            sdk,
            bootstrap,
            late_fields,
        })
    }
}

/// The program and the SDK emitted through our own pipeline ([`Analysis::emit_with_sdk`]).
pub struct EmittedWithSdk {
    /// The program modules, as in [`Analysis::emit`].
    pub emitted: Emitted,
    /// The SDK module (without the *bootstrap*).
    pub sdk: String,
    /// The *bootstrap*: `dart`, the namespaces, `dartx` and its symbols.
    pub bootstrap: String,
    /// Whether the *bootstrap* defines `dart.lateFields`.
    pub late_fields: bool,
}

/// What the emissions of one program share ([`Analysis::emit_part_with_sdk`],
/// [`Analysis::ctx_of`]): nothing in it depends on the filter.
#[derive(Default)]
pub struct Emissions {
    facts: ctx::FactsCache,
    sdk: Option<std::sync::Arc<own_sdk::SdkMode>>,
}

/// Hands a filter to the function it receives. Each thread calls it, so that
/// the filter may keep memos that are not shared.
pub type FilterSource<'f> = dyn Fn(&mut dyn FnMut(&dyn filter::Liveness)) + Sync + 'f;

/// The threads of one emission ([`Analysis::emit_part_with_sdk`]).
#[derive(Clone, Copy)]
pub struct Threads<'f> {
    pub jobs: usize,
    /// Gives each thread a filter that answers like the emission's.
    pub filter: &'f FilterSource<'f>,
}

/// The program modules of a partial emission
/// ([`Analysis::emit_part_with_sdk`]).
pub struct Part {
    /// Ids of the libraries whose modules are emitted.
    pub libraries: rustc_hash::FxHashSet<u32>,
    /// A module left out calls `dart.lateFields`, which the *bootstrap* defines
    /// on demand.
    pub late_fields: bool,
}

/// Emits one module per non-SDK library of the program, plus `main.mjs`.
pub fn emit_program(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
) -> Result<Emitted, Vec<Diagnostic>> {
    emit_program_with_cache(program, interner, table, core, outline, bodies, None)
}

/// Like [`emit_program`], keeping the emitted fragments so the next compilation
/// reuses what did not change.
#[allow(clippy::too_many_arguments)]
pub fn emit_program_with_cache(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
    cache: Option<&std::cell::RefCell<module::FragmentCache>>,
) -> Result<Emitted, Vec<Diagnostic>> {
    emit_program_with_facts(
        program,
        interner,
        table,
        core,
        outline,
        bodies,
        cache,
        &mut Default::default(),
    )
}

/// Like [`emit_program_with_cache`], for a session that keeps the program:
/// `facts` are those of `program`, or empty, and stay for the next emission.
#[allow(clippy::too_many_arguments)]
pub fn emit_program_with_facts(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
    cache: Option<&std::cell::RefCell<module::FragmentCache>>,
    facts: &mut ctx::FactsCache,
) -> Result<Emitted, Vec<Diagnostic>> {
    let ctx = ctx::Ctx::with_facts(program, interner, table, core, outline, bodies, facts);
    module::emit_with_cache(&ctx, None, cache)
}

/// Emits only the modules that contain one of the given libraries, for the
/// resident session (`dartforge dev`): the JS of a library that did not change,
/// and whose dependencies did not change their API, is still valid.
///
/// `Emitted::modules` carries only the emitted modules; `Emitted::entry` (the
/// `main.mjs`) always comes, because it is cheap and depends only on the entry
/// point. Also returns how long building the emission context took.
pub fn emit_modules(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
    libraries: &[dartforge_elements::model::LibraryId],
) -> Result<(Emitted, std::time::Duration), Vec<Diagnostic>> {
    emit_modules_with_cache(
        program, interner, table, core, outline, bodies, libraries, None,
    )
}

/// Like [`emit_modules`], reusing the fragments (text per class and per library)
/// already emitted. The session invalidates those of the changed libraries before
/// calling: that is what makes an edit re-emit one class instead of the 1,343 of a
/// module with 345 libraries in a cycle.
#[allow(clippy::too_many_arguments)]
pub fn emit_modules_with_cache(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
    libraries: &[dartforge_elements::model::LibraryId],
    cache: Option<&std::cell::RefCell<module::FragmentCache>>,
) -> Result<(Emitted, std::time::Duration), Vec<Diagnostic>> {
    emit_modules_with_facts(
        program,
        interner,
        table,
        core,
        outline,
        bodies,
        libraries,
        cache,
        &mut Default::default(),
    )
}

/// [`emit_modules_with_cache`] with the facts of [`emit_program_with_facts`].
#[allow(clippy::too_many_arguments)]
pub fn emit_modules_with_facts(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    bodies: &BodyTypes,
    libraries: &[dartforge_elements::model::LibraryId],
    cache: Option<&std::cell::RefCell<module::FragmentCache>>,
    facts: &mut ctx::FactsCache,
) -> Result<(Emitted, std::time::Duration), Vec<Diagnostic>> {
    let t = std::time::Instant::now();
    let ctx = ctx::Ctx::with_facts(program, interner, table, core, outline, bodies, facts);
    let context = t.elapsed();
    let only: rustc_hash::FxHashSet<u32> = libraries.iter().map(|l| l.0).collect();
    module::emit_with_cache(&ctx, Some(&only), cache).map(|e| (e, context))
}

/// Per-phase timings and counts of a compilation (`dartforge compile-js --timings`).
#[derive(Debug, Default, Clone)]
pub struct Report {
    /// `(phase, duration)` in the order the phases ran.
    pub phases: Vec<(&'static str, std::time::Duration)>,
    /// SDK units (`.dart`), patches included.
    pub sdk_units: usize,
    /// User and package units.
    pub user_units: usize,
    pub libraries: usize,
    /// Dart sources that came from in-memory generation, not from disk.
    pub generated_sources: usize,
    pub outline_warnings: usize,
    pub body_warnings: usize,
    pub modules: usize,
    /// `"read"`, `"built"` or `""` (disabled/unavailable).
    pub sdk_cache: &'static str,
    /// Sub-phases of `load_lenient` (printed under "load program").
    pub load: dartforge_elements::model::LoadTimes,
}

impl Report {
    /// Records a phase measured from `start`.
    pub fn phase(&mut self, name: &'static str, start: std::time::Instant) {
        self.phases.push((name, start.elapsed()));
    }

    /// One line of text per phase, with the total.
    pub fn text(&self) -> String {
        let mut out = String::new();
        let mut total = std::time::Duration::ZERO;
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
        for (name, d) in &self.phases {
            out.push_str(&format!("{name:<24}{:>9.1} ms\n", ms(*d)));
            total += *d;
            if *name == "load program" {
                let c = &self.load;
                let sub = [
                    ("parallel read+lex", c.parallel_read_lex),
                    ("serial read+lex", c.read),
                    ("parse", c.parse),
                    ("SDK from cache", c.sdk_cache),
                    ("directives/URIs", c.directives),
                    ("outline: declarations", c.outline_declarations),
                    ("outline: reexports", c.outline_reexports),
                    ("outline: scopes", c.outline_scopes),
                    ("outline: supertypes", c.outline_supertypes),
                ];
                for (n, d) in sub {
                    out.push_str(&format!("  {n:<22}{:>9.1} ms\n", ms(d)));
                }
                out.push_str(&format!(
                    "  {:<22}{:>9} files, {:.2} MiB, {} waves\n",
                    "read",
                    c.files_read,
                    c.bytes_read as f64 / 1_048_576.0,
                    c.waves
                ));
            }
        }
        out.push_str(&format!(
            "{:<24}{:>9.1} ms\n",
            "total",
            total.as_secs_f64() * 1000.0
        ));
        out.push_str(&format!(
            "units: {} SDK + {} user/packages; {} libraries; {} modules; warnings: {} outline + {} bodies; SDK cache: {}\n",
            self.sdk_units, self.user_units, self.libraries, self.modules, self.outline_warnings, self.body_warnings,
            if self.sdk_cache.is_empty() { "not used" } else { self.sdk_cache }
        ));
        out
    }
}

/// Runs the whole pipeline (elements → outline → bodies → emission) for an entry point.
///
/// `sdk_lib` is the SDK's `lib/` (discovered through `PATH` when `None`).
pub fn compile(
    entry: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
) -> Result<Emitted, String> {
    compile_with_report(entry, sdk_lib, packages, &Default::default()).map(|(e, _)| e)
}

/// The project's `package_config.json`, from the given path or discovered from the
/// entry point.
fn package_config(
    entry: &std::path::Path,
    packages: Option<&std::path::Path>,
) -> Option<dartforge_elements::config::PackageConfig> {
    packages
        .map(|p| p.to_path_buf())
        .or_else(|| dartforge_elements::config::PackageConfig::discover(entry))
        .and_then(|p| dartforge_elements::config::PackageConfig::load_valid(&p).ok())
}

/// `DARTFORGE_GENERATED_PKGS=a,b` restricts generation to those packages — useful
/// for comparing against the disk without changing anything else.
fn package_filter() -> Option<std::collections::HashSet<String>> {
    std::env::var("DARTFORGE_GENERATED_PKGS")
        .ok()
        .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
}

/// Like [`compile`], also returning the per-phase timing [`Report`]. The
/// compilation recurses over the expressions, so it has a stack of its own,
/// whatever the caller's.
pub fn compile_with_report(
    entry: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
) -> Result<(Emitted, Report), String> {
    dartforge_elements::parallel::on_deep_stack(|| {
        compile_with_report_and_generator(entry, sdk_lib, packages, language, None)
    })
}

/// Whoever produces the generated sources (the build engine, `crates/build`) from
/// the program loaded without them — the `BuildStep.resolver` in one pass.
pub type Generator<'a> =
    &'a dyn Fn(
        &dartforge_elements::model::Program,
        &Interner,
    ) -> Result<std::sync::Arc<dartforge_elements::generated::Generation>, String>;

/// Locates the Dart API used by the macro executor, without looking it up for
/// programs that do not apply macros.
fn macros_api(entry: &std::path::Path) -> Option<std::path::PathBuf> {
    if let Some(p) = std::env::var_os("DARTFORGE_MACROS_API").map(std::path::PathBuf::from) {
        return p.join("pubspec.yaml").is_file().then_some(p);
    }
    let bases = [
        std::env::current_exe().ok(),
        std::env::current_dir().ok(),
        Some(entry.to_path_buf()),
    ];
    for base in bases.into_iter().flatten() {
        for dir in base.ancestors() {
            let p = dir.join("packages/macros");
            if p.join("pubspec.yaml").is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Like [`compile_with_report`], with the project's source generator.
pub fn compile_with_report_and_generator(
    entry: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
    generator: Option<Generator<'_>>,
) -> Result<(Emitted, Report), String> {
    let (emitted, mut rel) =
        compile_with_generator(entry, sdk_lib, packages, language, generator, |a| {
            // The emission needs less than the analysis left free.
            dartforge_allocator::trim();
            emit_program(a.program, a.interner, a.table, a.core, a.outline, a.bodies).map_err(
                |ds| {
                    ds.iter()
                        .map(|d| d.to_string())
                        .collect::<Vec<_>>()
                        .join("\n")
                },
            )
        })?;
    rel.modules = emitted.modules.len();
    Ok((emitted, rel))
}

/// The whole pipeline up to body inference; emission is up to the caller
/// (`finish`), which receives the analyzed program. The production profile
/// computes the closed world in there, before emitting (`crates/emit_js_production`).
pub fn compile_with<R>(
    entry: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
    finish: impl FnOnce(&Analysis<'_>) -> Result<R, String>,
) -> Result<(R, Report), String> {
    compile_with_generator(entry, sdk_lib, packages, language, None, finish)
}

/// Like [`compile_with`], with the source generator (the build engine).
pub fn compile_with_generator<R>(
    entry: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
    generator: Option<Generator<'_>>,
    finish: impl FnOnce(&Analysis<'_>) -> Result<R, String>,
) -> Result<(R, Report), String> {
    compile_with_options(
        entry,
        sdk_lib,
        packages,
        language,
        generator,
        SdkBodies::Outline,
        finish,
    )
}

/// What [`compile_with_options`] does with the bodies of the SDK libraries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SdkBodies {
    /// Only the outline: the program runs on `dart_sdk.js`.
    Outline,
    /// Inferred as the program's, from the sources with `sdk_patches`: what
    /// SDK mode ([`Analysis::emit_with_sdk`]) and the closed world with the
    /// SDK need.
    Inferred {
        /// `--legacy-browsers`: the patches' JavaScript has no syntax newer
        /// than ES2017.
        legacy_browsers: bool,
    },
}

/// Like [`compile_with_generator`], with the choice of the SDK's bodies.
///
/// # Errors
///
/// The same as [`compile_with_generator`].
pub fn compile_with_options<R>(
    entry: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
    generator: Option<Generator<'_>>,
    sdk_bodies: SdkBodies,
    finish: impl FnOnce(&Analysis<'_>) -> Result<R, String>,
) -> Result<(R, Report), String> {
    use dartforge_elements::sdk::SdkLayout;
    use std::time::Instant;
    let mut rel = Report::default();
    let t = Instant::now();
    let sdk_dir = match sdk_lib {
        Some(p) => p.to_path_buf(),
        None => SdkLayout::discover()
            .unwrap_or_else(|| std::path::PathBuf::from("C:/tools/dartsdk-3.6.2/lib")),
    };
    let mut sdk = SdkLayout::load(&sdk_dir, "dartdevc")?;
    require_supported_sdk(&sdk)?;
    language.apply(&mut sdk)?;
    sdk.libraries_by_uri = true;
    dartforge_elements::environment::CompilationEnvironment::new(
        dartforge_elements::environment::EnvironmentTarget::JavaScript,
        &sdk,
        false,
        &language.defines,
    )?
    .install(&mut sdk);
    // The production profile compiles the SDK too: the patches that drop
    // dynamic dispatch from the runtime (`sdk_patches`).
    if let SdkBodies::Inferred { legacy_browsers } = sdk_bodies
        && std::env::var("DARTFORGE_JSPROD_SDK_PATCHES").map_or(true, |v| v != "0")
    {
        let dir = dartforge_elements::SdkCache::directory()
            .ok_or("no folder for the corrected SDK: set DARTFORGE_CACHE_DIR")?;
        sdk_patches::apply(&mut sdk, &dir.join("js-sdk-patches"), legacy_browsers)?;
    }
    rel.phase("SDK layout", t);
    // Cache of the analyzed SDK (`sdk-<hash>.bin` in the cache directory); the first
    // compilation builds it. `DARTFORGE_SDK_CACHE=0` turns it off.
    let t = Instant::now();
    let cache = if std::env::var("DARTFORGE_SDK_CACHE").is_ok_and(|v| v == "0") {
        None
    } else {
        match dartforge_elements::SdkCache::open_or_build(&sdk, "dartdevc") {
            Ok((c, opened)) => {
                rel.sdk_cache = if opened { "read" } else { "built" };
                Some(c)
            }
            Err(e) => {
                eprintln!("warning: SDK cache unavailable ({e}); reading the SDK from files");
                None
            }
        }
    };
    rel.phase("SDK cache", t);
    let t = Instant::now();
    let mut interner = Interner::new();
    // In-memory generated sources. With `generator` (the build engine, wired in
    // by `compile-js` when the project uses `build_runner`), generation comes from
    // it. `DARTFORGE_GENERATED` stays for one cycle as a synonym:
    // `build_runner` = support only (what `build_runner` already wrote — this is
    // how we verify that reading from memory gives the same JS as reading from
    // disk), `ng` = the engine (the default when there is a generator), `none` =
    // off.
    let mode = std::env::var("DARTFORGE_GENERATED").ok();
    let generated = match (mode.as_deref(), generator) {
        (Some("none"), _) => None,
        (Some("ng"), None) => {
            return Err("DARTFORGE_GENERATED=ng requires the build engine: the project does not use build_runner".into());
        }
        (Some("ng") | None, Some(g)) => {
            // Phase 1: load the project without the generated sources, only so
            // the engine has a semantic database — this is the
            // `BuildStep.resolver` of `package:build`. Loading is lenient: the
            // missing `.template.dart` files become diagnostics and the rest of
            // the program stays standing.
            let t_phase1 = Instant::now();
            let mut names_phase1 = Interner::new();
            let (program, _) =
                dartforge_elements::load::load_lenient(entry, &sdk, packages, &mut names_phase1);
            rel.phase("engine: resolution load", t_phase1);
            let t_engine = Instant::now();
            let g = g(&program, &names_phase1)?;
            rel.phase("build engine", t_engine);
            Some(g)
        }
        (Some("build_runner"), _) => {
            let cfg = package_config(entry, packages);
            cfg.map(|c| {
                dartforge_elements::generated::from_build_runner(
                    &c,
                    &[".template.dart", ".css.shim.dart"],
                    package_filter().as_ref(),
                )
            })
        }
        _ => None,
    };
    if let Some(g) = &generated {
        rel.generated_sources = g.len();
        if std::env::var("DARTFORGE_GENERATED_DEBUG").is_ok() {
            let mut v: Vec<String> = g.paths().map(|p| p.display().to_string()).collect();
            v.sort();
            eprintln!("generation: {} sources", v.len());
            for c in v.iter().take(3) {
                eprintln!("  {c}");
            }
            for c in v.iter().filter(|c| c.contains("limitless")).take(3) {
                eprintln!("  L {c}");
            }
        }
    }
    let generated_for_macros = generated.clone();
    let (program, elements_diags) = dartforge_elements::load::load_lenient_generated(
        entry,
        &sdk,
        packages,
        &mut interner,
        cache,
        None,
        generated,
    );
    rel.phase("load program", t);
    rel.load = program.times.clone();
    // Parts of the SDK have URI `file:///…/lib/core/int.dart`; what decides is the library.
    rel.sdk_units = program
        .units
        .iter()
        .filter(|u| program.library(u.library).is_sdk)
        .count();
    rel.user_units = program.units.len() - rel.sdk_units;
    rel.libraries = program.libraries.len();
    // No phase fails silently: load diagnostics (file or package not found,
    // syntax) abort, and so do the compile-time errors of the type phases
    // ([`rejection`]).
    if !elements_diags.is_empty() {
        let errors = rejection::load_errors(&program, &elements_diags);
        for e in &errors {
            eprintln!("{e}");
        }
        return Err(format!("{} error(s) loading the program", errors.len()));
    }
    // Macros (docs/MACROS-PROTOCOLO.md): only if the program declares some
    // `macro` class — without a pending application we do not start an executor.
    // By default the Dart VM runs our API; with `DARTFORGE_MACROS_NATIVE` (a
    // `dartforge` built with the `native` feature) the executor is the native one
    // (D4). The host reloads the augmentation straight from memory.
    let mut program = if dartforge_macros_host::has_macros(&program) {
        let t = Instant::now();
        let pending = dartforge_macros_host::pending_applications(&program, &interner);
        let mut vm = if pending.is_empty() {
            None
        } else {
            let api = macros_api(entry)
                .ok_or("macros API missing: set DARTFORGE_MACROS_API to packages/macros")?;
            let dart = std::env::var_os("DARTFORGE_MACROS_DART")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    let exe = if cfg!(windows) { "dart.exe" } else { "dart" };
                    let in_sdk = sdk.root.parent().unwrap_or(&sdk.root).join("bin").join(exe);
                    if in_sdk.is_file() {
                        in_sdk
                    } else {
                        std::path::PathBuf::from(exe)
                    }
                });
            let package_config_path = packages
                .map(std::path::Path::to_path_buf)
                .or_else(|| dartforge_elements::config::PackageConfig::discover(entry));
            let cfg = dartforge_macros_host::vm::VmConfig {
                dart,
                api,
                work_dir: dartforge_macros_host::vm::work_dir(
                    entry,
                    package_config_path.as_deref(),
                ),
            };
            // Native executor (D4): the bootstrap compiled by `compile-native` of
            // the given `dartforge`, with no Dart VM.
            match std::env::var_os("DARTFORGE_MACROS_NATIVE") {
                Some(compiler) => {
                    let native = dartforge_macros_host::native::NativeConfig {
                        compiler: std::path::PathBuf::from(compiler),
                        sdk_lib: sdk.root.clone(),
                        api: cfg.api.clone(),
                        work_dir: cfg.work_dir.join("native"),
                    };
                    Some(dartforge_macros_host::native::start(
                        &native,
                        &pending,
                        package_config_path.as_deref(),
                    )?)
                }
                None => Some(dartforge_macros_host::vm::start(
                    &cfg,
                    &pending,
                    package_config_path.as_deref(),
                )?),
            }
        };
        let mut unavailable = dartforge_macros_host::executor::Unavailable::default();
        let executor: &mut dyn dartforge_macros_host::executor::MacroExecutor = match vm.as_mut() {
            Some(vm) => vm,
            None => &mut unavailable,
        };
        // Incremental reload: between one application and the next only the macro
        // augmentation changes; the other units are reused.
        let mut reload =
            |i: &mut Interner, g, u: &mut dartforge_elements::unit_cache::AnalyzedUnitCache| {
                dartforge_elements::load::load_lenient_generated(
                    entry,
                    &sdk,
                    packages,
                    i,
                    None,
                    Some(u),
                    g,
                )
            };
        match dartforge_macros_host::apply_incremental(
            program,
            &mut interner,
            generated_for_macros,
            &mut reload,
            executor,
            None,
        ) {
            Ok(s) => {
                for a in &s.warnings {
                    eprintln!("warning: {a}");
                }
                rel.phase("macros", t);
                s.program
            }
            Err(ds) => {
                for d in &ds {
                    eprintln!("error: {d}");
                }
                return Err(format!("{} error(s) in macros", ds.len()));
            }
        }
    } else {
        program
    };
    if let Some(access) = language.private_library_access {
        program.private_library_access = access;
    }
    let t = Instant::now();
    let mut table = TypeTable::new();
    table.for_compile = true;
    table.web_target = true;
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, outline_diags, outline_units) =
        dartforge_types::resolve_outline_with_units(&program, &interner, &mut table, &core);
    rel.phase("outline (types)", t);
    let t = Instant::now();
    let user_libraries: Vec<_> = program
        .libraries
        .iter()
        .enumerate()
        .filter(|(_, library)| !library.is_sdk)
        .map(|(i, _)| dartforge_elements::model::LibraryId(i as u32))
        .collect();
    // Constant legality needs the identities of local reads and constructor
    // parameters, even when emission can resolve them in its own scopes.
    let all: Vec<dartforge_elements::model::LibraryId>;
    let to_infer = if sdk_bodies != SdkBodies::Outline {
        all = (0..program.libraries.len() as u32)
            .map(dartforge_elements::model::LibraryId)
            .collect();
        &all
    } else {
        &user_libraries
    };
    let (bodies, body_diags, body_units) = dartforge_types::infer_library_bodies_with_units(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        to_infer,
        true,
    );
    rel.phase("body inference", t);
    // The compile-time errors refuse the program, as with the official
    // compilers; they are looked for before pruning. SDK constants remain
    // opaque; their public declarations still determine constructor legality.
    let t = Instant::now();
    let inferred = user_libraries.iter().copied().collect();
    let outline_count = outline_diags.len();
    let typed = outline_units
        .into_iter()
        .map(Some)
        .zip(outline_diags)
        .chain(body_units.into_iter().zip(body_diags))
        .collect();
    let (mut errors, warnings) = rejection::check(
        &mut rejection::Analyzed {
            program: &program,
            interner: &interner,
            table: &mut table,
            core: &core,
            outline: &outline,
            bodies: &bodies,
            libraries: &user_libraries,
            inferred: &inferred,
            bounds: None,
        },
        typed,
        outline_count,
    );
    if language.internal_libraries {
        errors.retain(|e| !rejection::is_internal_library(e));
    }
    rel.phase("compile-time errors", t);
    if !errors.is_empty() {
        for e in &errors {
            eprintln!("{e}");
        }
        return Err(rejection::summary(&errors));
    }
    (rel.outline_warnings, rel.body_warnings) = warnings.print(&program);
    let t = Instant::now();
    let emitted = finish(&Analysis {
        program: &program,
        interner: &interner,
        table: &table,
        core: &core,
        outline: &outline,
        bodies: &bodies,
    })?;
    rel.phase("emission", t);
    let t = Instant::now();
    drop(bodies);
    drop(outline);
    drop(table);
    drop(program);
    drop(interner);
    rel.phase("free memory", t);
    Ok((emitted, rel))
}

/// Writes `text` to `p` only if the current content is different (timestamp left
/// intact when nothing changed: Vite/HMR does not reload). Returns whether it wrote.
fn write_if_changed(p: &std::path::Path, text: &str, compare: bool) -> Result<bool, String> {
    if !compare {
        std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        return Ok(true);
    }
    if let Ok(current) = std::fs::read(p) {
        if current == text.as_bytes() {
            return Ok(false);
        }
    }
    std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(true)
}

/// Writes the modules and `main.mjs` into `dir` and copies `dart_sdk.js`.
///
/// Returns how many files were actually written (those identical to what was
/// already on disk are not rewritten).
pub fn write(
    emitted: &Emitted,
    dir: &std::path::Path,
    dart_sdk_js: &std::path::Path,
) -> Result<usize, String> {
    write_with_options(emitted, dir, dart_sdk_js, true)
}

/// Like [`write()`], optionally skipping the comparison with the file on disk.
///
/// The resident session (`dartforge dev`) already knows which modules changed,
/// from the text of the previous compilation that it keeps in memory: re-reading
/// the file to compare would cost a read of megabytes per large module.
pub fn write_with_options(
    emitted: &Emitted,
    dir: &std::path::Path,
    dart_sdk_js: &std::path::Path,
    compare: bool,
) -> Result<usize, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut written = 0usize;
    for (path, text) in &emitted.modules {
        let p = dir.join(path);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        written += usize::from(write_if_changed(&p, text, compare)?);
    }
    written += usize::from(write_if_changed(
        &dir.join("main.mjs"),
        &emitted.entry,
        true,
    )?);
    // The copy carries the runtime corrections ([`patch_dart_sdk`]); a copy
    // of another length (written before them) is replaced.
    // The resident session writes on every edit: the patched length of each
    // source (by path, size and modification time) is remembered, so an
    // up-to-date copy costs two `stat`s.
    /// (source, its length, its modification time, the patched length).
    type PatchedLength = (std::path::PathBuf, u64, Option<std::time::SystemTime>, u64);
    static PATCHED_LENGTHS: std::sync::Mutex<Vec<PatchedLength>> =
        std::sync::Mutex::new(Vec::new());
    let dest = dir.join("dart_sdk.js");
    let asked = std::time::SystemTime::now();
    let meta =
        std::fs::metadata(dart_sdk_js).map_err(|e| format!("{}: {e}", dart_sdk_js.display()))?;
    let key = (meta.len(), meta.modified().ok());
    let stamp = dartforge_elements::unit_cache::FileStamp::of(&meta);
    let known = PATCHED_LENGTHS.lock().ok().and_then(|v| {
        v.iter()
            .find(|(p, l, m, _)| p == dart_sdk_js && (*l, *m) == key)
            .map(|e| e.3)
    });
    let dest_len = std::fs::metadata(&dest).ok().map(|m| m.len());
    if known.is_none() || dest_len != known {
        let source = std::fs::read_to_string(dart_sdk_js)
            .map_err(|e| format!("{}: {e}", dart_sdk_js.display()))?;
        let patched = patch_dart_sdk(&source);
        if dest_len != Some(patched.len() as u64) {
            std::fs::write(&dest, patched.as_bytes())
                .map_err(|e| format!("{} → {}: {e}", dart_sdk_js.display(), dest.display()))?;
        }
        if dartforge_elements::file_mark::is_settled(stamp.mtime_ns, asked)
            && let Ok(mut v) = PATCHED_LENGTHS.lock()
        {
            v.retain(|(p, ..)| p != dart_sdk_js);
            v.push((
                dart_sdk_js.to_path_buf(),
                key.0,
                key.1,
                patched.len() as u64,
            ));
        }
    }
    Ok(written)
}

/// Refuses an SDK whose libraries the JavaScript targets do not compile.
///
/// # Errors
/// Those of [`dartforge_elements::sdk::SdkLayout::require_supported`].
pub fn require_supported_sdk(sdk: &dartforge_elements::sdk::SdkLayout) -> Result<(), String> {
    use dartforge_frontend::LanguageVersion;
    sdk.require_supported("JavaScript", &[LanguageVersion::FLOOR])
}

/// The development profile's corrections to DDC's `dart_sdk.js`, where its
/// runtime prints differently from the VM. Each one is an exact text
/// replacement; a text not found (another SDK) stays as DDC wrote it.
///
/// * the type parameters of a generic function type print as on the VM
///   (`TypeParameter::CanonicalNameCString`): `Y0`, `Y1`… and, inside `n`
///   enclosing type parameters, `F<n>Y0`…, where DDC prints `T<n + 1>`
///   (`_functionRtiToString`; the production profile patches the same
///   line of `rti.dart`, `sdk_patches`);
/// * the named parameters of a dynamic call are checked against objects
///   without a prototype, so that a parameter named after a member of
///   `Object.prototype` (`toString`, `hasOwnProperty`…) is found as itself
///   (the production profile patches `rti.dart` and `operations.dart`);
/// * `WeakReference` and `Finalizer` work where JavaScript has no `WeakRef` or
///   no `FinalizationRegistry` (Chrome before 84, Firefox before 79, Safari
///   before 14.1), as in dart2js: the reference keeps its target, which is
///   legal because collection is never guaranteed, and the finalizer never
///   calls back (the production profile patches `core_patch.dart`).
/// * a constant holding `-0.0` is not the one holding `0.0`: the key `-0`
///   of the canonicalization tables (`_lookupNonTerminal`) goes in as
///   `dart.constants`, since a `Map` does not separate it from `0`
///   (`docs/PENDENCIAS.md`, JS45; the production profile patches
///   `operations.dart`, `sdk_patches`);
/// * the runtime of a 3.14 SDK gets back `bind`, which the emitter calls: the
///   method bound to its object, where `tearoff` resolves the member at each
///   call for DDC's hot reload. Its own tear-offs become the same thing, so
///   that both kinds are equal by object and method (the production profile
///   patches `operations.dart` and `interceptors.dart`, `sdk_patches::v3_14`).
/// * a `null` that is `undefined` in JavaScript (a hole of a list, a group of a
///   regular expression that did not match, the result of a function without a
///   `return`) is the key `null` of the identity maps and sets, which are a
///   JavaScript `Map` and `Set` (JS22; the production profile has its own
///   tables, `sdk_patches`);
/// * `o.call(x)` with a dynamic `o` that is a JavaScript object is `o(x)`,
///   a `NoSuchMethodError`, as in dart2js and DDC, which lower it so; a Dart
///   object keeps its member `call` (JS158; the production profile patches
///   `operations.dart`, `sdk_patches`);
/// * a dynamic call of a name that only JavaScript gives to every object, like
///   `valueOf`, finds no member of a Dart object, as in dart2js (JS216);
/// * a function of JavaScript made in another page is a function, although it
///   is not an `instanceof` the `Function` of this one (JS215);
/// * `dart.dcall` takes the object whose member holds the function, which a
///   function of JavaScript gets as `this` (JS347);
/// * `Uri.base` throws where there is no `location`, as in the production profile;
/// * an object of a host interface whose constructor is not a global, or of
///   another frame, gets its native class by its tag, as in dart2js (JS183);
/// * `RegExp.allMatches` ends when it starts in the middle of a surrogate pair with
///   `unicode: true`, and steps over a whole pair after an empty match; from there,
///   `String.indexOf` does not go below its start (JS209; the production profile
///   patches `regexp_helper.dart` and `js_string.dart`, `sdk_patches`).
/// * `await` on a future written by the user hands its `then` a function of
///   the type of that future, and an error thrown there completes the function
///   at once (JS116; the production profile patches `async_patch.dart`).
/// * the initializer of a final static that reads the static runs again, as on
///   the VM and in dart2js, and the outer run throws (JS297; the production
///   profile patches `operations.dart` and `errors.dart`, `sdk_patches`).
/// * an object is the same constant whatever the order in which its fields were
///   written (`dart.const`): DDC writes the constants of the SDK as literals, in
///   the reverse order of a constructor, and without the `$ti` that the
///   constructor adds to a class whose superclass has type parameters; two
///   constructors of a class may also differ. The key has the fields in one order,
///   that of their first use, and the reified type, which already tells `$ti`
///   (JS230; the production profile writes the SDK with one shape).
/// * a member that only `int` has does not exist on a dynamic number that is not
///   an integer (JS150; the production profile patches `operations.dart`).
/// * a dynamic call that the value of a field or a getter refuses, or that finds
///   `null` there, is refused by that value, and not by the `noSuchMethod` of the
///   object that has the member, and a refused call has its named arguments in the
///   order of their names (JS386; the production profile patches
///   `operations.dart`).
/// * a method taken with `super` has the type and the default type arguments of the
///   superclass's, and not those of the one that the class of the object has (JS392; the
///   production profile patches `operations.dart`).
/// * each mutator of a constant set or map throws, also one that would change
///   nothing, and before it calls a function (JS405; the production profile patches
///   `linked_hash_set.dart` and `linked_hash_map.dart`).
/// * `first =` and `last =` of an empty list throw the error of `first` and `last`
///   (JS406; the production profile patches `js_array.dart`).
///
/// ```
/// let line = r#"      genericContext[$add]("T" + dart.strSafe(offset + i));"#;
/// assert!(dartforge_emit_js::patch_dart_sdk(line).contains(r#""Y" + dart.strSafe(i - 1)"#));
/// let call = "  if (typeof obj == \"function\" && name == \"call\") {\n    return dart.dgcall(obj, typeArgs, args, named);";
/// assert!(dartforge_emit_js::patch_dart_sdk(call).contains("|| dart.isJsInterop(obj))"));
/// assert_eq!(dartforge_emit_js::patch_dart_sdk("a;\r\nb;\r\n"), "a;\nb;\n");
/// ```
pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
    const EDITS: &[(&str, &str)] = &[
        (
            r#"  let originalTarget = obj === void 0 ? f : obj;
"#,
            r#"  let originalTarget = obj === void 0 ? f : obj;
  let value = f;
"#,
        ),
        (
            r#"    ftype = f[dart._functionRti];
  }
"#,
            r#"    ftype = f[dart._functionRti];
    if (ftype != null && f === value && obj !== void 0) {
      originalTarget = f;
      displayName = "call";
    }
  }
"#,
        ),
        (
            "dart.getOwnPropertyNames(namedArgs)",
            "dart.getOwnPropertyNames(namedArgs).sort()",
        ),
        (
            "dart._canonicalMember = function _canonicalMember(obj, name) {\n",
            r#"dart._isOnlyOfInt = function _isOnlyOfInt(n) {
  return n === "isEven" || n === "isOdd" || n === "bitLength" || n === "~" ||
    n === "toSigned" || n === "toUnsigned" || n === "gcd" || n === "modPow" ||
    n === "modInverse" || n === "oneBitCount" || n === "trailingZeroBitCount";
};
dart._canonicalMember = function _canonicalMember(obj, name) {
  if (typeof obj == "number" && Math.floor(obj) !== obj && dart._isOnlyOfInt(name)) return null;
"#,
        ),
        (
            "(args), {isMethod: true}));\n  }\n  let f = obj != null ? obj[symbol] : null;",
            "(args), {namedArguments: named, typeArguments: typeArgs || [], isMethod: true}));\n  }\n  let f = obj != null ? obj[symbol] : null;",
        ),
        (
            r#"genericContext[$add]("T" + dart.strSafe(offset + i));"#,
            r#"genericContext[$add](offset === 0 ? "Y" + dart.strSafe(i - 1) : "F" + dart.strSafe(offset) + "Y" + dart.strSafe(i - 1));"#,
        ),
        (
            "  let requiredNamed = {};\n  let optionalNamed = {};\n  let allNamed",
            "  let requiredNamed = Object.create(null);\n  let optionalNamed = Object.create(null);\n  let allNamed",
        ),
        (
            "if (!(requiredNamed.hasOwnProperty(name) || optionalNamed.hasOwnProperty(name))) {",
            "if (!(name in requiredNamed || name in optionalNamed)) {",
        ),
        (
            "requiredNames[$where](name => !namedActuals.hasOwnProperty(name))",
            "requiredNames[$where](name => !Object.prototype.hasOwnProperty.call(namedActuals, name))",
        ),
        (
            "this[_weakRef] = new WeakRef(object);",
            r#"this[_weakRef] = typeof WeakRef == "function" ? new WeakRef(object) : {deref: () => object};"#,
        ),
        (
            "this[_registry] = new FinalizationRegistry(",
            r#"this[_registry] = typeof FinalizationRegistry != "function" ? {register() {}, unregister() {}} : new FinalizationRegistry("#,
        ),
        (
            "dart._lookupNonTerminal = function _lookupNonTerminal(map, key) {\n  let result = map.get(key);",
            "dart._lookupNonTerminal = function _lookupNonTerminal(map, key) {\n  if (key === 0 && 1 / key < 0) key = dart.constants;\n  let result = map.get(key);",
        ),
        (
            "dart.tearoff = function tearoff(context, immediateMethodTargetOrLabel, property) {\n  if (context == null) context = _interceptors.jsNull;\n",
            r#"dart._checkModuleNullSafetyMode = function _checkModuleNullSafetyMode(isModuleSound) {};
dart.bind = function bind(obj, name, method, providedType, holder) {
  if (obj == null) obj = _interceptors.jsNull;
  if (method == null) method = obj[name];
  if (typeof method != "function") return dart._lateTearoff(obj, null, name);
  let f = method.bind(obj);
  f._boundObject = obj;
  f._boundMethod = method;
  if (holder == null) holder = dart.getTypeSignatureContainer(obj);
  let methods = dart.getMethods(holder);
  let methodType = providedType ?? (methods == null ? null : dart.rtiFromSignature(obj, methods[name]));
  if (methodType != null) {
    if (dart_rti.isGenericFunctionType(methodType)) {
      f._defaultTypeArgs = dart.rtiFromSignature(obj, dart.getMethodsDefaultTypeArgs(holder)[name]);
    }
    f[dart._functionRti] = methodType;
  }
  return f;
};
dart.tearoff = function tearoff(context, immediateMethodTargetOrLabel, property) {
  if (context == null) context = _interceptors.jsNull;
  return dart.bind(context, dart._canonicalMember(context, property));
};
dart._lateTearoff = function _lateTearoff(context, immediateMethodTargetOrLabel, property) {
"#,
        ),
        (
            "if (f == null || dart.test(f._boundObject[f._boundName] == null)) {",
            "if (f == null || f._boundMethod == null) {",
        ),
        (
            "return boundObj === otherFn._boundObject && originalFn._boundName === otherFn._boundName && originalFn._boundMethodTarget === otherFn._boundMethodTarget;",
            "return boundObj === otherFn._boundObject && originalFn._boundMethod === otherFn._boundMethod;",
        ),
        (
            r#"    let boundName = this._boundName;
    let boundMethodTarget = this._boundMethodTarget;
    let hash = 17 * 31 + core.identityHashCode(boundName) & 536870911;
    hash = hash * 31 + core.identityHashCode(boundMethodTarget) & 536870911;
    if (!this._isStaticTearoff) {
      hash = hash * 31 + dart.hashCode(boundObj) & 536870911;
    }
    return hash;
"#,
            r#"    let boundMethod = this._boundMethod;
    let hash = 17 * 31 + dart.hashCode(boundObj) & 536870911;
    return hash * 31 + core.identityHashCode(boundMethod) & 536870911;
"#,
        ),
        // JS343: two equal instantiations of a generic function have one hash
        // (`sdk_patches`).
        (
            "    let boundObj = this._boundObject;\n    if (boundObj == null) return core.identityHashCode(this);\n",
            concat!(
                "    let originalFn = this._originalFn;\n    if (originalFn != null) {\n",
                "      let hash = 17 * 31 + dart.hashCode(originalFn) & 536870911;\n",
                "      return hash * 31 + core.identityHashCode(this._typeArgs) & 536870911;\n    }\n",
                "    let boundObj = this._boundObject;\n    if (boundObj == null) return core.identityHashCode(this);\n"
            ),
        ),
        (
            "  if (typeof obj == \"function\" && name == \"call\") {\n    return dart.dgcall(obj, typeArgs, args, named);",
            "  if (name == \"call\" && (typeof obj == \"function\" || dart.isJsInterop(obj))) {\n    return dart.dgcall(obj, typeArgs, args, named);",
        ),
        // JS380, JS382: the JavaScript map and set of `CustomHashMap` and
        // `CustomHashSet` keep `-0` apart from `0`, and each `NaN` apart, with
        // a key of its own for the slot of the bucket that holds it
        // ([`custom_hash_map_table_js`]).
        (
            "  this[_map$3] = new Map();\n  this[_keyMap] = new Map();",
            concat!(
                "  this[_map$3] = new (_js_helper.$customHashMapTable || (_js_helper.$customHashMapTable = ",
                custom_hash_map_table_js!(),
                "))();\n  this[_keyMap] = new Map();"
            ),
        ),
        (
            "  this[_map$4] = new Set();\n  this[_keyMap] = new Map();",
            concat!(
                "  this[_map$4] = new (_js_helper.$customHashSetTable || (_js_helper.$customHashSetTable = ",
                custom_hash_set_table_js!(),
                "))();\n  this[_keyMap] = new Map();"
            ),
        ),
        (
            "          if (equals(k, key)) {\n            let value = this[_map$].get(k);\n",
            "          if (equals(k, key)) {\n            let value = this[_map$].get(k === k ? k : this[_map$].nan(buckets, i));\n",
        ),
        (
            "        if (equals(k, key)) {\n          key = k;\n          break;\n        }\n        if ((i = i + 1) >= n) {\n          buckets.push(key);\n          break;\n        }\n      }\n    }\n    this[_map$].set(key, value);\n",
            "        if (equals(k, key)) {\n          key = k === k ? k : this[_map$].nan(buckets, i);\n          break;\n        }\n        if ((i = i + 1) >= n) {\n          buckets.push(key);\n          break;\n        }\n      }\n    }\n    if (key !== key) key = this[_map$].nan(keyMap.get(hash), keyMap.get(hash).length - 1);\n    this[_map$].set(key, value);\n",
        ),
        (
            "        if (equals(k, key)) return this[_map$].get(k);\n      }\n      buckets.push(key);\n    }\n    let value = ifAbsent();\n    if (value == null) value = null;\n    this[_map$].set(key, value);\n",
            "        if (equals(k, key)) return this[_map$].get(k === k ? k : this[_map$].nan(buckets, i));\n      }\n      buckets.push(key);\n    }\n    if (key !== key) key = this[_map$].nan(keyMap.get(hash), keyMap.get(hash).length - 1);\n    let value = ifAbsent();\n    if (value == null) value = null;\n    this[_map$].set(key, value);\n",
        ),
        (
            "          if (n === 1) {\n            keyMap.delete(hash);\n          } else {\n            buckets.splice(i, 1);\n          }\n          let map = this[_map$];\n",
            "          let map = this[_map$];\n          if (k !== k) k = map.nan(buckets, i);\n          if (n === 1) {\n            keyMap.delete(hash);\n          } else {\n            map.splice(buckets, i);\n          }\n",
        ),
        (
            "      buckets.push(key);\n    }\n    this[_map$].add(key);\n",
            "      buckets.push(key);\n    }\n    if (key !== key) key = this[_map$].nan(keyMap.get(hash), keyMap.get(hash).length - 1);\n    this[_map$].add(key);\n",
        ),
        (
            "          if (n === 1) {\n            keyMap.delete(hash);\n          } else {\n            buckets.splice(i, 1);\n          }\n          this[_map$].delete(k);\n",
            "          if (k !== k) k = this[_map$].nan(buckets, i);\n          if (n === 1) {\n            keyMap.delete(hash);\n          } else {\n            this[_map$].splice(buckets, i);\n          }\n          this[_map$].delete(k);\n",
        ),
        // JS164: the sets and maps of `-0.0`/`0.0` hold the zero added first,
        // and `lookup` gives it ([`first_zero_map_js`]).
        (
            "(_js_helper.LinkedMap.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$] = new Map();\n  this[_keyMap] = new Map();",
            concat!(
                "(_js_helper.LinkedMap.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$] = new (_js_helper.$firstZeroMap || (_js_helper.$firstZeroMap = ",
                first_zero_map_js!(),
                "))();\n  this[_keyMap] = new Map();"
            ),
        ),
        (
            "(_js_helper.LinkedMap.from = function(_ti, entries) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$] = new Map();\n  this[_keyMap] = new Map();",
            concat!(
                "(_js_helper.LinkedMap.from = function(_ti, entries) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$] = new (_js_helper.$firstZeroMap || (_js_helper.$firstZeroMap = ",
                first_zero_map_js!(),
                "))();\n  this[_keyMap] = new Map();"
            ),
        ),
        (
            "(_js_helper.LinkedSet.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$0] = new Set();\n  this[_keyMap] = new Map();",
            concat!(
                "(_js_helper.LinkedSet.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$0] = new (_js_helper.$firstZeroSet || (_js_helper.$firstZeroSet = ",
                first_zero_set_js!(),
                "))();\n  this[_keyMap] = new Map();"
            ),
        ),
        (
            "(_js_helper.IdentityMap.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$1] = new Map();\n  this[_modifications$1] = 0;",
            concat!(
                "(_js_helper.IdentityMap.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$1] = new (_js_helper.$firstZeroMap || (_js_helper.$firstZeroMap = ",
                first_zero_map_js!(),
                "))();\n  this[_modifications$1] = 0;"
            ),
        ),
        (
            "(_js_helper.IdentityMap.from = function(_ti, entries) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$1] = new Map();\n  this[_modifications$1] = 0;",
            concat!(
                "(_js_helper.IdentityMap.from = function(_ti, entries) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$1] = new (_js_helper.$firstZeroMap || (_js_helper.$firstZeroMap = ",
                first_zero_map_js!(),
                "))();\n  this[_modifications$1] = 0;"
            ),
        ),
        (
            "(_js_helper.IdentitySet.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$2] = new Set();\n  this[_modifications$2] = 0;",
            concat!(
                "(_js_helper.IdentitySet.new = function(_ti) {\n  this.$ti = this.$ti || _ti || dart.getReifiedType(this);\n  this[_map$2] = new (_js_helper.$firstZeroSet || (_js_helper.$firstZeroSet = ",
                first_zero_set_js!(),
                "))();\n  this[_modifications$2] = 0;"
            ),
        ),
        (
            "    return this[_map$].has(key) ? key : null;\n",
            "    return this[_map$].has(key) ? key === 0 ? this[_map$].$negativeZero === true ? -0 : 0 : key : null;\n",
        ),
        (
            "[_is](element) && this[_map$].has(element) ? element : null;\n",
            "[_is](element) && this[_map$].has(element) ? element === 0 ? this[_map$].$negativeZero === true ? -0 : 0 : element : null;\n",
        ),
        (
            "  containsKey(key) {\n    return this[_map$].has(key);",
            "  containsKey(key) {\n    return this[_map$].has(key ?? null);",
        ),
        (
            "        map.set(key, value);\n      }, dart_rti.instanceType(this)[_eval](\"~(IdentityMap.K,IdentityMap.V)\")));",
            "        map.set(key ?? null, value);\n      }, dart_rti.instanceType(this)[_eval](\"~(IdentityMap.K,IdentityMap.V)\")));",
        ),
        (
            "  _get(key) {\n    let value = this[_map$].get(key);",
            "  _get(key) {\n    let value = this[_map$].get(key ?? null);",
        ),
        (
            "[_eval](\"IdentityMap.V\")[_as](value);\n    let map = this[_map$];\n    let length = map.size;\n    map.set(key, value);",
            "[_eval](\"IdentityMap.V\")[_as](value);\n    let map = this[_map$];\n    let length = map.size;\n    map.set(key ?? null, value);",
        ),
        (
            "[_eval](\"IdentityMap.V\")[_as](value$);\n    let map = this[_map];\n    let length = map.size;\n    map.set(key, value$);",
            "[_eval](\"IdentityMap.V\")[_as](value$);\n    let map = this[_map];\n    let length = map.size;\n    map.set(key ?? null, value$);",
        ),
        (
            "    if (this[_map$].has(key)) {\n      return this[_map$].get(key);",
            "    if (this[_map$].has(key ??= null)) {\n      return this[_map$].get(key);",
        ),
        (
            "  remove(key) {\n    let value = this[_map$].get(key);\n    if (this[_map$].delete(key)) {",
            "  remove(key) {\n    let value = this[_map$].get(key ??= null);\n    if (this[_map$].delete(key)) {",
        ),
        (
            "    map.set(entries[i], entries[i + 1]);\n  }\n}).prototype = _js_helper.IdentityMap.prototype;",
            "    map.set(entries[i] ?? null, entries[i + 1]);\n  }\n}).prototype = _js_helper.IdentityMap.prototype;",
        ),
        (
            "  contains(element) {\n    return this[_map$].has(element);",
            "  contains(element) {\n    return this[_map$].has(element ?? null);",
        ),
        (
            "[_eval](\"IdentitySet.E\")[_is](element) && this[_map$].has(element) ?",
            "[_eval](\"IdentitySet.E\")[_is](element) && this[_map$].has(element ?? null) ?",
        ),
        (
            "    if (map.has(element)) return false;\n    map.add(element);",
            "    if (map.has(element ??= null)) return false;\n    map.add(element);",
        ),
        (
            "    for (let key of objects) {\n      map.add(key);",
            "    for (let key of objects) {\n      map.add(key ?? null);",
        ),
        (
            "    if (this[_map$].delete(element)) {",
            "    if (this[_map$].delete(element ?? null)) {",
        ),
        (
            "dart._extensionMap = new Map();\n",
            concat!(
                "dart._extensionMap = new Map();\ndart._nativeClassByTag = ",
                sdk_patches::native_class_by_tag!(),
                "(dart._extensionMap, dart._extensionType, dart._applyExtension);\n"
            ),
        ),
        (
            "dart.applyExtension = function applyExtension(name, nativeObject) {\n",
            "dart.applyExtension = function applyExtension(name, nativeObject) {\n  if (dart._nativeClassByTag(nativeObject) != null || nativeObject[dart._extensionType] != null) return;\n",
        ),
        (
            "  dart._applyExtension(jsType, dartExtType);\n};\ndart.applyExtensionForTesting",
            "  dart._applyExtension(jsType, dartExtType);\n  dart._nativeClassByTag.registered(jsType, dartExtType);\n};\ndart.applyExtensionForTesting",
        ),
        (
            "        window.FontFaceSet = Object.getPrototypeOf(window.document.fonts).constructor;\n",
            "        let fonts = Object.getPrototypeOf(window.document.fonts), type = fonts.constructor;\n        if (type.prototype !== fonts) {\n          (type = function() {}).prototype = fonts;\n          Object.defineProperty(fonts, \"constructor\", {value: type, writable: true, configurable: true});\n        }\n        window.FontFaceSet = type;\n",
        ),
        (
            "$filesystem]() {\n    return this.filesystem;",
            "$filesystem]() {\n    let value = this.filesystem;\n    if (value != null) dart._nativeClassByTag(value);\n    return value;",
        ),
        (
            "    return this.root;\n  }\n};\ndart.addRtiResources(html$.FileSystem,",
            "    let value = this.root;\n    if (value != null) dart._nativeClassByTag(value);\n    return value;\n  }\n};\ndart.addRtiResources(html$.FileSystem,",
        ),
        (
            "          if (classRef == null) classRef = _interceptors.LegacyJavaScriptObject;",
            "          if (classRef == null) classRef = dart._nativeClassByTag(obj);\n          if (classRef == null) classRef = _interceptors.LegacyJavaScriptObject;",
        ),
        (
            "          return dart_rti.instanceType(obj);\n        }\n        return dart_rti._Universe",
            "          return dart_rti.instanceType(obj);\n        }\n        if (dart._nativeClassByTag(obj) != null) return dart_rti.instanceType(obj);\n        return dart_rti._Universe",
        ),
        (
            "          return dart_rti.instanceType(obj);\n        }\n        return T$.LegacyJavaScriptObject()",
            "          return dart_rti.instanceType(obj);\n        }\n        if (dart._nativeClassByTag(obj) != null) return dart_rti.instanceType(obj);\n        return T$.LegacyJavaScriptObject()",
        ),
        (
            "    if (dart.isJsInterop(obj)) return obj[f];",
            "    if (dart.isJsInterop(obj)) return dart._nativeClassByTag(obj) != null ? dart.dload(obj, field) : obj[f];",
        ),
        (
            "    if (dart.isJsInterop(obj)) return obj[f] = value;",
            "    if (dart.isJsInterop(obj)) return dart._nativeClassByTag(obj) != null ? dart.dput(obj, field, value) : obj[f] = value;",
        ),
        (
            "  let ftype = dart.getMethodType(obj, symbol);\n",
            "  let ftype = dart.getMethodType(obj, symbol);\n  if (ftype == null && dart.isJsInterop(obj) && dart._nativeClassByTag(obj) != null) return dart.callMethod(obj, name, typeArgs, args, named, displayName);\n",
        ),
        (
            "  if (ftype == null) {\n    if (typeArgs != null) {\n",
            "  if (ftype == null) {\n    if (obj !== void 0 && (displayName in Object.prototype || typeof obj == \"function\" && displayName in Function.prototype) && !dart.isJsInterop(obj) && ((o) => {\n      while (o !== null && !Object.prototype.hasOwnProperty.call(o, displayName)) o = Object.getPrototypeOf(o);\n      if (o !== Object.prototype && o !== Function.prototype) return false;\n      const member = Object.getOwnPropertyDescriptor(o, displayName);\n      return member.get !== void 0 || member.value === f;\n    })(obj)) return callNSM(\"Dynamic call of null.\");\n    if (typeArgs != null) {\n",
        ),
        (
            "  let f = obj != null ? obj[symbol] : null;\n",
            "  let f = obj == null || typeof obj == \"function\" && (symbol == \"caller\" || symbol == \"arguments\") && !dart.isJsInterop(obj) ? null : obj[symbol];\n",
        ),
        (
            "function _checkAndCall(f, ftype, obj, typeArgs, args, named, displayName) {\n",
            "function _checkAndCall(f, ftype, obj, typeArgs, args, named, displayName, holder = obj, defaults = null) {\n  let written = typeArgs;\n",
        ),
        (
            "typeArguments: typeArgs || [], isMethod: true, failureMessage:",
            "typeArguments: written || [], isMethod: true, failureMessage:",
        ),
        (
            "      typeArgs = f._defaultTypeArgs;\n",
            "      typeArgs = defaults ?? f._defaultTypeArgs;\n",
        ),
        (
            "  if (ftype != null && dart_rti.isGenericFunctionType(ftype) && typeArgs == null) {\n    typeArgs = dart.getMethodDefaultTypeArgs(obj, symbol);\n  }\n  return dart._checkAndCall(f, ftype, obj, typeArgs, args, named, displayName);\n",
            "  let defaults = ftype != null && typeArgs == null && dart_rti.isGenericFunctionType(ftype) ? dart.getMethodDefaultTypeArgs(obj, symbol) : null;\n  if (f == null && ftype == null && obj != null && ((o) => {\n    while (o !== null && !Object.prototype.hasOwnProperty.call(o, symbol)) o = Object.getPrototypeOf(o);\n    const member = o === null ? null : Object.getOwnPropertyDescriptor(o, symbol);\n    return member !== null && (member.get !== void 0 || \"value\" in member);\n  })(typeof obj == \"function\" ? null : Object(obj))) {\n    return dart._checkAndCall(null, null, void 0, typeArgs, args, named, \"call\");\n  }\n  return dart._checkAndCall(f, ftype, obj, typeArgs, args, named, displayName, void 0, defaults);\n",
        ),
        (
            "    if (named != null) args.push(named);\n    return f.apply(obj, args);\n  }\n  if (dart_rti.isGenericFunctionType(ftype)) {\n",
            "    if (named != null) args.push(named);\n    return f.apply(holder, args);\n  }\n  if (dart_rti.isGenericFunctionType(ftype)) {\n",
        ),
        (
            "dart.dcall = function dcall(f, args, named = null) {\n  return dart._checkAndCall(f, null, void 0, null, args, named, f.name);\n",
            "dart.dcall = function dcall(f, args, named = null, holder) {\n  return dart._checkAndCall(f, null, void 0, null, args, named, f.name, holder);\n",
        ),
        (
            "dart.dcall = function dcall(f, args, named = null) {\n  return dart._checkAndCall(f, null, void 0, null, args, named, f._boundName || f.name);\n",
            "dart.dcall = function dcall(f, args, named = null, holder) {\n  return dart._checkAndCall(f, null, void 0, null, args, named, f._boundName || f.name, holder);\n",
        ),
        (
            "  if (!(f instanceof Function)) {\n",
            "  if (typeof f != \"function\") {\n",
        ),
        (
            "      let value = obj[f];\n      if (value !== void 0) return value;",
            "      let value = Object.prototype.hasOwnProperty.call(Object.getPrototypeOf(obj), f) ? obj[f] : void 0;\n      if (value !== void 0) return value;",
        ),
        (
            "    if (!!dart.global.location) {\n      return dart.global.location.href;\n    }\n    return \"\";",
            "    return dart.global.location?.href ?? null;",
        ),
        (
            "this[_nextIndex$] + 1 < string.length && _js_helper._AllMatchesIterator._isLeadSurrogate(string[$codeUnitAt](this[_nextIndex$])) && _js_helper._AllMatchesIterator._isTrailSurrogate(string[$codeUnitAt](this[_nextIndex$] + 1))) {",
            "nextIndex + 1 < string.length && _js_helper._AllMatchesIterator._isLeadSurrogate(string[$codeUnitAt](nextIndex)) && _js_helper._AllMatchesIterator._isTrailSurrogate(string[$codeUnitAt](nextIndex + 1))) {",
        ),
        (
            "firstMatchAfter(re, this, start);\n      return match == null ? -1 : match.start;",
            "firstMatchAfter(re, this, start);\n      return match == null ? -1 : match.start < start ? start : match.start;",
        ),
        // JS116: the continuation of an `await` on a future written by the
        // user takes the type argument of that future, and the error that its
        // `then` throws completes the function at once, or goes to the zone when
        // the function has ended (see `sdk_patches`).
        // The development output calls these helpers, those of dart2js, and
        // not the `async.async` of DDC.
        (
            r#"    object.then(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true), thenCallback, {onError: errorCallback});
"#,
            r#"    try {
      object.then(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true), dart.fn(value => thenCallback(value), dart_rti.evalInInstance(object, "@(Future.T)")), {onError: errorCallback});
    } catch (e) {
      if (completer != null) completer.isSync = true;
      throw e;
    }
"#,
        ),
        (
            "async._asyncRethrow = function _asyncRethrow(object, completer) {\n",
            r#"async._asyncRethrow = function _asyncRethrow(object, completer) {
  if (completer.isCompleted) completer = async._makeAsyncAwaitCompleter(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true));
"#,
        ),
        // JS345: an error of the delivery itself goes to the caller, and not the one of a
        // `null` that the function cannot give (JS391, see `sdk_patches`).
        (
            "async._asyncReturn = function _asyncReturn(object, completer) {\n  completer.complete(object);\n",
            r#"async._asyncReturn = function _asyncReturn(object, completer) {
  try {
    completer.complete(object);
  } catch (error) {
    async._undelivered = true;
    if (object == null) async._undelivered = dart_rti.evalInInstance(completer, "_AsyncAwaitCompleter.T")[_is](object);
    throw error;
  }
"#,
        ),
        (
            "        } catch (error) {\n          result = error;\n",
            "        } catch (error) {\n          if (async._undelivered) {\n            async._undelivered = false;\n            throw error;\n          }\n          async._undelivered = true;\n          result = error;\n",
        ),
        // JS351 (see `sdk_patches`), in three pieces of text.
        (
            "    async._nextCallback = async._lastCallback = newEntry;\n    if (!async._isInCallbackLoop) {\n",
            "    if (!async._isInCallbackLoop) {\n",
        ),
        (
            "    }\n  } else {\n    lastCallback.next = newEntry;\n",
            "    }\n    async._nextCallback = newEntry;\n    async._lastCallback = newEntry;\n  } else {\n    lastCallback.next = newEntry;\n",
        ),
        (
            "    async._nextCallback = async._lastPriorityCallback = entry;\n",
            "    async._nextCallback = entry;\n    async._lastPriorityCallback = entry;\n",
        ),
        (
            "async._asyncAwait = function _asyncAwait(object, bodyFunction, completer) {\n  async._awaitOnObject(object, bodyFunction);\n",
            "async._asyncAwait = function _asyncAwait(object, bodyFunction, completer) {\n  async._awaitOnObject(object, bodyFunction, completer);\n",
        ),
        (
            "async._awaitOnObject = function _awaitOnObject(object, bodyFunction) {\n",
            "async._awaitOnObject = function _awaitOnObject(object, bodyFunction, completer) {\n",
        ),
        // JS405 (see `sdk_patches`): a set of Dart has no symbols for these, a map has.
        (
            r#"  remove(value) {
    return dart.throw(_js_helper.ImmutableSet._unsupported());
  }
"#,
            r#"  remove(value) {
    return dart.throw(_js_helper.ImmutableSet._unsupported());
  }
  removeAll(elements) {
    return dart.throw(_js_helper.ImmutableSet._unsupported());
  }
  retainAll(elements) {
    return dart.throw(_js_helper.ImmutableSet._unsupported());
  }
  removeWhere(test) {
    return dart.throw(_js_helper.ImmutableSet._unsupported());
  }
  retainWhere(test) {
    return dart.throw(_js_helper.ImmutableSet._unsupported());
  }
"#,
        ),
        (
            r#"  remove(key) {
    return dart.throw(_js_helper.ImmutableMap._unsupported());
  }
"#,
            r#"  remove(key) {
    return dart.throw(_js_helper.ImmutableMap._unsupported());
  }
  update(key, update, opts) {
    return dart.throw(_js_helper.ImmutableMap._unsupported());
  }
  updateAll(update) {
    return dart.throw(_js_helper.ImmutableMap._unsupported());
  }
  removeWhere(test) {
    return dart.throw(_js_helper.ImmutableMap._unsupported());
  }
"#,
        ),
        (
            "dart.defineExtensionMethods(_js_helper.ImmutableMap, [\n",
            "dart.defineExtensionMethods(_js_helper.ImmutableMap, [\n  'update',\n  'updateAll',\n  'removeWhere',\n",
        ),
        // JS406 (see `sdk_patches`).
        (
            "    if (this[$isEmpty]) dart.throw(new core.IndexError.withLength(0, this[$length], {indexable: this}));\n    this[$_set](0, element);\n",
            "    if (this[$isEmpty]) dart.throw(_internal.IterableElementError.noElement());\n    this[$_set](0, element);\n",
        ),
        (
            "    if (this[$isEmpty]) dart.throw(new core.IndexError.withLength(0, this[$length], {indexable: this}));\n    this[$_set](this[$length] - 1, element);\n",
            "    if (this[$isEmpty]) dart.throw(_internal.IterableElementError.noElement());\n    this[$_set](this[$length] - 1, element);\n",
        ),
        (
            "dart.constants = new Map();\n",
            "dart.constants = new Map();\ndart._constFields = new Map();\n",
        ),
        (
            "dart.const = function const_(obj) {\n  let names = dart.getOwnNamesAndSymbols(obj);\n",
            r#"dart.const = function const_(obj) {
  let names = [], fields = dart._constFields;
  for (let name of dart.getOwnNamesAndSymbols(obj)) {
    if (name === "$ti") continue;
    let order = fields.get(name), i = names.length;
    if (order === void 0) fields.set(name, order = fields.size);
    for (; i > 0 && fields.get(names[i - 1]) > order; i--) names[i] = names[i - 1];
    names[i] = name;
  }
"#,
        ),
    ];
    steps_of_the_sdk(replace_each(
        text,
        EDITS.iter().chain(LAZY_FIELD_EDITS).chain(BIND_EDITS),
    ))
}

/// The `async` functions of `dart_sdk.js` itself, with what the steps of ours do for the
/// loop of [`patch_dart_sdk`] (JS345).
fn steps_of_the_sdk(text: std::borrow::Cow<'_, str>) -> std::borrow::Cow<'_, str> {
    const STEP: &str = "(t$errorCode, t$result) => {\n";
    if !text.contains(STEP) {
        return text;
    }
    let taken = async_machine::TAKEN;
    let mut text = text.replace(STEP, &format!("{STEP}if (t$errorCode === 1) {taken}\n"));
    for error in ["t$result", "t$currentError", "t$errorStack.at(-1)"] {
        let call = format!("async._asyncRethrow({error}, t$completer)");
        text = text.replace(&format!("return {call};"), &async_machine::deliver(&call));
    }
    text.into()
}

/// The edits of `dart.defineLazyField` in [`patch_dart_sdk`].
const LAZY_FIELD_EDITS: &[(&str, &str)] = &[
    (
        "    if (init == null) return value;\n    if (final && initialized) dart.throwLateInitializationError(name);\n",
        "    if (init == null) return value;\n",
    ),
    (
        "    initialized = true;\n    try {\n      value = init();\n    } catch (e) {\n      initialized = false;\n      throw e;\n    }\n",
        "    const result = init();\n    if (final && init == null) dart.throwLateInitializationError(name);\n    value = result;\n",
    ),
    // The text of a newer SDK is already the whole message.
    (
        "  dart.throw(new _internal.LateError.new(name));\n",
        "  dart.throw(new _internal.LateError.fieldADI(name));\n",
    ),
];

/// The edit of `dart.bind` in [`patch_dart_sdk`], for a `dart_sdk.js` that has one (that of
/// 3.14 has none, and gets ours with its `dart.tearoff`).
const BIND_EDITS: &[(&str, &str)] = &[(
    r#"dart.bind = function bind(obj, name, method) {
  if (obj == null) obj = _interceptors.jsNull;
  if (method == null) method = obj[name];
  let f = method.bind(obj);
  f._boundObject = obj;
  f._boundMethod = method;
  let methodType = dart.getMethodType(obj, name);
  if (methodType != null) {
    if (dart_rti.isGenericFunctionType(methodType)) {
      let defaultTypeArgs = dart.getMethodDefaultTypeArgs(obj, name);
"#,
    r#"dart.bind = function bind(obj, name, method, providedType, holder) {
  if (obj == null) obj = _interceptors.jsNull;
  if (method == null) method = obj[name];
  let f = method.bind(obj);
  f._boundObject = obj;
  f._boundMethod = method;
  if (holder == null) holder = dart.getTypeSignatureContainer(obj);
  let methods = dart.getMethods(holder);
  let methodType = providedType ?? (methods == null ? null : dart.rtiFromSignature(obj, methods[name]));
  if (methodType != null) {
    if (dart_rti.isGenericFunctionType(methodType)) {
      let defaultTypeArgs = dart.rtiFromSignature(obj, dart.getMethodsDefaultTypeArgs(holder)[name]);
"#,
)];

/// `dart_sdk.js` with the corrections of [`patch_dart_sdk`] that the emitted code counts on
/// and no other, for the production profile over that file: an initialized `late final`
/// static is an ordinary lazy field, which is only right when the field runs its
/// initializer again (JS297), and `super.m` gives `dart.bind` the superclass (JS392).
pub fn patch_what_the_code_needs(text: &str) -> std::borrow::Cow<'_, str> {
    replace_each(text, LAZY_FIELD_EDITS.iter().chain(BIND_EDITS))
}

/// `text` with the first occurrence of the first text of each edit, when there is
/// one, replaced by the second.
fn replace_each<'t>(
    text: &'t str,
    edits: impl IntoIterator<Item = &'t (&'static str, &'static str)>,
) -> std::borrow::Cow<'t, str> {
    // A copy with the line ends of Windows: the corrections have `\n`.
    let mut out = if text.contains("\r\n") {
        std::borrow::Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        std::borrow::Cow::Borrowed(text)
    };
    for (old, new) in edits {
        if out.contains(old) {
            out = std::borrow::Cow::Owned(out.replacen(old, new, 1));
        } else if old.contains("$]") {
            // DDC 3.14 writes some private names without the `$` at the end.
            let (old, new) = (old.replace("$]", "]"), new.replace("$]", "]"));
            if out.contains(&old) {
                out = std::borrow::Cow::Owned(out.replacen(&old, &new, 1));
            }
        }
    }
    out
}

/// Path of the `dart_sdk.js` generated by `scripts/generate-dart-sdk.ps1`: the
/// distribution's (`dartforge_elements::distribution`), otherwise the repository's.
pub fn default_dart_sdk_js() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DARTFORGE_DART_SDK_JS") {
        return std::path::PathBuf::from(p);
    }
    if let Some(p) = dartforge_elements::distribution::in_lib("ddc/dart_sdk.js") {
        return p;
    }
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/ddc/dart_sdk.js")
}

#[cfg(test)]
mod interop_tests {
    use super::{body::js_member_name, js};

    #[test]
    fn legacy_escape_is_removed_once_only_on_js_keys() {
        assert_eq!(js::legacy_name("JS$JS$class"), "JS$class");
        assert_eq!(js::legacy_name("beforeJS$name"), "beforeJS$name");
        assert_eq!(js::legacy_literal_key("JS$__proto__"), r#"["__proto__"]"#);
        assert_eq!(js::legacy_literal_key("JS$_prop"), r#"["_prop"]"#);
        assert_eq!(js_member_name("JS$class"), "JS$class");
    }

    #[test]
    fn dart_and_js_property_names_are_independent() {
        for name in ["constructor", "prototype"] {
            assert_eq!(js_member_name(name), format!("_{name}"));
            assert_eq!(js::prop_access(name), format!(".{name}"));
        }
        assert_eq!(js::prop_access("__proto__"), ".__proto__");
        assert_eq!(js_member_name("[]"), "_get");
        assert_eq!(js_member_name("[]="), "_set");
    }

    #[test]
    fn js_index_assignment_keeps_operand_order_and_precedence() {
        use js::{Js, P_ASSIGN, P_COMMA, P_COND};
        let write = super::body::FnEmitter::js_index_set(
            &Js::new("test ? a : b", P_COND),
            &Js::prim("next()"),
            &Js::new("first(), last()", P_COMMA),
        );
        assert_eq!(write.prec, P_ASSIGN);
        assert_eq!(write.code, "(test ? a : b)[next()] = (first(), last())");
    }
}

#[cfg(test)]
mod private_name_tests {
    use super::{body::js_member_name, private_variable, production_private_name};
    use dartforge_elements::model::LibraryId;
    use std::collections::HashMap;

    /// Every name of up to four characters over `C`, `_` and `$`.
    fn identifiers() -> Vec<String> {
        let mut all = vec![String::new()];
        let mut last = all.clone();
        for _ in 0..4 {
            last = last
                .iter()
                .flat_map(|s| ["C", "_", "$"].map(|c| format!("{s}{c}")))
                .collect();
            all.extend(last.iter().cloned());
        }
        all.remove(0);
        all
    }

    /// The names given to `private_sym`: the private ones and the storages.
    fn names() -> Vec<String> {
        let ids = identifiers();
        let mut names: Vec<String> = Vec::new();
        for n in ids.iter().filter(|n| n.starts_with('_')) {
            names.push(n.clone());
            names.push(format!("{n}="));
        }
        for class in ids.iter().filter(|n| n.len() <= 3) {
            for field in ids.iter().filter(|n| n.len() <= 3) {
                names.push(format!("{class}.{field}"));
                names.push(format!("_#{class}#{field}"));
                names.push(format!("_#{class}#{field}#isSet"));
            }
        }
        names
    }

    #[test]
    fn production_properties_are_distinct() {
        let mut seen: HashMap<String, String> = HashMap::new();
        for name in names() {
            // Libraries 0 (`$0`), 12 (`$c`) and 36 (`$10`).
            for lib in [0, 12, 36] {
                let key = production_private_name(&name, LibraryId(lib));
                let owner = format!("{name} of {lib}");
                if let Some(other) = seen.insert(key.clone(), owner.clone()) {
                    panic!("{key}: {other} and {owner}");
                }
            }
        }
        // No public member has the property of a private name: neither one of
        // the short names nor one written like a storage.
        let mut public: HashMap<String, String> = HashMap::new();
        let written: Vec<String> = seen.keys().cloned().collect();
        let ends = ["", "$", "$$"];
        for name in identifiers().iter().chain(&written) {
            for end in ends {
                let name = format!("{name}{end}");
                if name.starts_with('_') {
                    continue;
                }
                let key = js_member_name(&name);
                assert!(!seen.contains_key(&key), "{name}: {}", seen[&key]);
                if let Some(other) = public.insert(key.clone(), name.clone()) {
                    assert_eq!(other, name, "{key}");
                }
            }
        }
    }

    #[test]
    fn module_variables_are_distinct() {
        let mut seen: HashMap<String, String> = HashMap::new();
        for ident in ["a", "a_", "a__C", "a__C_", "a$", "a$C", "a__C__C", "a__$C"] {
            for name in names() {
                let owner = format!("{name} of {ident}");
                let key = private_variable(ident, &name, false);
                if let Some(other) = seen.insert(key.clone(), owner.clone()) {
                    panic!("{key}: {other} and {owner}");
                }
            }
        }
    }

    #[test]
    fn common_names_keep_the_short_form() {
        let lib = LibraryId(48);
        assert_eq!(production_private_name("_x", lib), "_x$1c");
        assert_eq!(production_private_name("C.x", lib), "$C$x$1c");
        assert_eq!(production_private_name("_#C#x", lib), "_$C$x$1c");
        assert_eq!(private_variable("lib", "_x", false), "$P_lib__x");
        assert_eq!(private_variable("lib", "C.x", false), "$P_lib_C$x");
        assert_eq!(js_member_name("$ti"), "$ti$");
        assert_eq!(js_member_name("$ti$"), "$ti$$");
        assert_eq!(js_member_name("$item"), "$item");
    }
}
