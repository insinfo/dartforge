//! JavaScript text: expressions with precedence, and indented writing.

/// Precedences (higher binds tighter).
pub const P_PRIMARY: u8 = 20;
pub const P_NEW: u8 = 19;
pub const P_UNARY: u8 = 17;
pub const P_MUL: u8 = 15;
pub const P_ADD: u8 = 14;
pub const P_SHIFT: u8 = 13;
pub const P_REL: u8 = 12;
pub const P_EQ: u8 = 11;
pub const P_BITAND: u8 = 10;
pub const P_BITXOR: u8 = 9;
pub const P_BITOR: u8 = 8;
pub const P_AND: u8 = 7;
pub const P_OR: u8 = 6;
pub const P_COND: u8 = 4;
pub const P_ASSIGN: u8 = 3;
pub const P_YIELD: u8 = 2;
pub const P_COMMA: u8 = 1;

/// Measurement counters (the `memory_emit_js` example): how many `Js` values were built,
/// how many bytes they carry, how many times `at` borrowed the text, how many
/// times it needed parentheses, and how many names/literals were formatted.
pub static JS_BUILT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static JS_BYTES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static AT_BORROWS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static AT_PARENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static NAMES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[inline]
fn bump(c: &std::sync::atomic::AtomicUsize, n: usize) {
    c.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
}

/// An already written JS expression, with the precedence of its outermost operator.
#[derive(Clone, Debug)]
pub struct Js {
    pub code: String,
    pub prec: u8,
}

impl Js {
    pub fn new(code: impl Into<String>, prec: u8) -> Js {
        let code = code.into();
        bump(&JS_BUILT, 1);
        bump(&JS_BYTES, code.len());
        Js { code, prec }
    }
    pub fn prim(code: impl Into<String>) -> Js {
        Js::new(code, P_PRIMARY)
    }
    /// The text, parenthesized if the precedence is lower than `min`. Borrows
    /// the text in the common case (no parentheses): whoever interpolates it in
    /// a `format!` does not pay for a copy per child.
    pub fn at(&self, min: u8) -> std::borrow::Cow<'_, str> {
        if self.prec < min {
            bump(&AT_PARENS, 1);
            std::borrow::Cow::Owned(format!("({})", self.code))
        } else {
            bump(&AT_BORROWS, 1);
            std::borrow::Cow::Borrowed(&self.code)
        }
    }
    /// Like [`Js::at`], consuming the `Js`: returns the text itself without copying.
    pub fn into_at(self, min: u8) -> String {
        if self.prec < min {
            bump(&AT_PARENS, 1);
            format!("({})", self.code)
        } else {
            self.code
        }
    }
    pub fn paren(&self) -> Js {
        Js::prim(format!("({})", self.code))
    }
}

/// Whether the expression `code` is a reference to a member (`a.b`, `a[0]`,
/// `((a.b))`): called as it is, it gives its object to the function as `this`.
/// Besides a name, only a member in any number of parentheses is a reference,
/// and a member ends with its name or with `]`. The placeholder of a final
/// field of `this` (`crate::accessor_inline`) may become `this.f`. The answer
/// may be yes for a value in parentheses that ends like a member.
pub fn is_member_reference(code: &str) -> bool {
    let mut code = code.trim();
    if code.ends_with(')') {
        // A call, or a value that is already separated from its object.
        if !code.starts_with('(') || code.starts_with("(0, ") {
            return false;
        }
        code = code.trim_end_matches([')', ' ']);
    }
    let name = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    code.ends_with([']', '\u{1}']) || code.trim_end_matches(name).ends_with(['.', '#'])
}

/// JS string literal from UTF-16 code units (lone surrogates become `\uXXXX`).
pub fn string_literal_units(units: impl Iterator<Item = u16>) -> String {
    let mut out = String::with_capacity(16);
    out.push('"');
    let units: Vec<u16> = units.collect();
    let mut i = 0;
    while i < units.len() {
        let u = units[i];
        match u {
            0x22 => out.push_str("\\\""),
            0x5C => out.push_str("\\\\"),
            0x0A => out.push_str("\\n"),
            0x0D => out.push_str("\\r"),
            0x09 => out.push_str("\\t"),
            0x08 => out.push_str("\\b"),
            0x0C => out.push_str("\\f"),
            0x0B => out.push_str("\\v"),
            0x2028 => out.push_str("\\u2028"),
            0x2029 => out.push_str("\\u2029"),
            0x00..=0x1F | 0x7F => out.push_str(&format!("\\u{:04X}", u)),
            0xD800..=0xDBFF => {
                if i + 1 < units.len() && (0xDC00..=0xDFFF).contains(&units[i + 1]) {
                    let hi = u32::from(u) - 0xD800;
                    let lo = u32::from(units[i + 1]) - 0xDC00;
                    let cp = 0x10000 + (hi << 10) + lo;
                    out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                    i += 1;
                } else {
                    out.push_str(&format!("\\u{:04X}", u));
                }
            }
            0xDC00..=0xDFFF => out.push_str(&format!("\\u{:04X}", u)),
            _ => out.push(char::from_u32(u32::from(u)).unwrap_or('\u{FFFD}')),
        }
        i += 1;
    }
    out.push('"');
    out
}

pub fn string_literal(s: &str) -> String {
    bump(&NAMES, 1);
    string_literal_units(s.encode_utf16())
}

/// Writer with indentation.
pub struct Writer {
    pub out: String,
    pub indent: usize,
}

impl Default for Writer {
    /// Buffer with 1 KiB to start: a function body grows without reallocating
    /// over its first few dozen lines (an empty `String` reallocates at every
    /// doubling: 8, 16, 32… bytes).
    fn default() -> Self {
        Writer {
            out: String::with_capacity(1024),
            indent: 0,
        }
    }
}

impl Writer {
    pub fn line(&mut self, s: &str) {
        for _ in 0..self.indent {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }
    pub fn open(&mut self, s: &str) {
        self.line(s);
        self.indent += 1;
    }
    pub fn close(&mut self, s: &str) {
        self.indent = self.indent.saturating_sub(1);
        self.line(s);
    }
    pub fn push_raw(&mut self, s: &str) {
        self.out.push_str(s);
    }
    /// Writes the indentation of the current line (used by the `emit_line!`,
    /// `open_block!` and `close_block!` macros, which format straight into the buffer).
    pub fn write_indent(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("  ");
        }
    }
    /// Ends the current line.
    pub fn end_line(&mut self) {
        self.out.push('\n');
    }
}

/// `emit_line!(w, "…{}", x)` writes the line, formatting **inside** the buffer of
/// the [`Writer`], without the intermediate `String` that `w.line(&format!(…))` allocates.
#[macro_export]
macro_rules! emit_line {
    ($w:expr, $($a:tt)*) => {{
        use std::fmt::Write as _;
        $w.write_indent();
        let _ = write!($w.out, $($a)*);
        $w.end_line();
    }};
}

/// Like [`emit_line!`], opening a block (indents the following lines).
#[macro_export]
macro_rules! open_block {
    ($w:expr, $($a:tt)*) => {{
        $crate::emit_line!($w, $($a)*);
        $w.indent += 1;
    }};
}

/// Like [`emit_line!`], closing the open block.
#[macro_export]
macro_rules! close_block {
    ($w:expr, $($a:tt)*) => {{
        $w.indent = $w.indent.saturating_sub(1);
        $crate::emit_line!($w, $($a)*);
    }};
}

/// JS reserved words and names the module uses; Dart identifiers equal to
/// these get a `$` appended.
pub fn is_reserved(name: &str) -> bool {
    matches!(
        name,
        "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "import"
            | "in"
            | "instanceof"
            | "new"
            | "null"
            | "return"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
            | "let"
            | "static"
            | "implements"
            | "interface"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "await"
            | "async"
            | "arguments"
            | "eval"
            | "undefined"
            | "NaN"
            | "Infinity"
            | "Object"
            | "Symbol"
            | "Array"
            | "Math"
            | "JSON"
            | "Map"
            | "Set"
            | "Promise"
            | "String"
            | "Number"
            | "Boolean"
            | "Error"
            | "Function"
            | "Reflect"
            | "Proxy"
            | "Date"
            | "RegExp"
            | "globalThis"
            | "window"
            | "self"
            | "global"
            | "dart"
            | "dartx"
            | "core"
            | "dart_rti"
            | "_interceptors"
            | "_js_helper"
            | "_internal"
            | "collection"
            | "convert"
            | "math"
            | "typed_data"
            | "isolate"
            | "developer"
            | "io"
            | "js"
            | "js_util"
            | "js_interop"
            | "html"
            | "svg"
            | "web_audio"
            | "web_gl"
            | "indexed_db"
            | "html_common"
            | "_native_typed_data"
            | "_isolate_helper"
            | "_js_primitives"
            | "_foreign_helper"
            | "_ddc_only"
            | "_debugger"
            | "_js_names"
            | "_js_types"
            | "_metadata"
            | "_http"
            | "CT"
            | "C"
            | "I"
            | "asyncScope"
            | "constructor"
            | "prototype"
            | "__proto__"
            | "of"
            | "toString"
            | "valueOf"
            | "hasOwnProperty"
    )
}

/// The libraries of the SDK and the private names that a module declares
/// besides those of [`is_reserved`], and the parameter that holds the named
/// arguments of a function.
fn is_module_name(name: &str) -> bool {
    matches!(
        name,
        "_is"
            | "_as"
            | "_eval"
            | "_bind"
            | "_current"
            | "_datum"
            | "_yieldStar"
            | "_array_flags"
            | "_async_status_codes"
            | "_dart2js_only"
            | "_dart2js_runtime_metrics"
            | "_invocation_mirror_constants"
            | "_js"
            | "_js_annotations"
            | "_js_embedded_names"
            | "_js_shared_embedded_names"
            | "_late_helper"
            | "_recipe_syntax"
            | "_rti"
            | "_runtime"
            | "js_interop_unsafe"
            | "opts"
    )
}

/// `K<module>$…`, the names of the constant slots (`crate::const_slots`).
fn is_slot_name(name: &str) -> bool {
    name.strip_prefix('K')
        .and_then(|rest| rest.split_once('$'))
        .is_some_and(|(module, _)| !module.is_empty() && module.bytes().all(|b| b.is_ascii_digit()))
}

/// JS identifier for the Dart name of a local variable/function: never one that
/// the prelude of the module declares, which the local would hide. The text of a
/// constant tells its value because of this (`crate::const_slots`): a name of the
/// prelude in it is not a local.
///
/// ```
/// use dartforge_emit_js::js::ident;
/// assert_eq!(ident("length"), "length");
/// assert_eq!(ident("core"), "core$");
/// assert_eq!(ident("_current"), "_current$");
/// // `$length` is the alias of `dartx.length`; `length$` has one too.
/// assert_eq!(ident("$length"), "l$$length");
/// assert_eq!(ident("l$$length"), "l$l$$length");
/// assert_eq!(ident("K1$0123456789ab"), "l$K1$0123456789ab");
/// ```
pub fn ident(name: &str) -> String {
    bump(&NAMES, 1);
    if name.starts_with('$') || name.starts_with("l$") || is_slot_name(name) {
        // An alias of the prelude (`$length`, `$P_main__x`) may end in `$`, but
        // none starts with `l`.
        format!("l${name}")
    } else if is_reserved(name)
        || is_module_name(name)
        || name.starts_with("t$")
        || name.starts_with("L$")
    {
        format!("{name}$")
    } else {
        name.to_string()
    }
}

/// The name of a local whose JavaScript name `base` is taken, for the `n`th time:
/// not `t$1` for `t`, which is a temporary (`FnEmitter::temp`).
///
/// ```
/// use dartforge_emit_js::js::renamed;
/// assert_eq!(renamed("x", 1), "x$1");
/// assert_eq!(renamed("t", 1), "t$l1");
/// ```
pub fn renamed(base: &str, n: usize) -> String {
    match base {
        "t" => format!("t$l{n}"),
        _ => format!("{base}${n}"),
    }
}

/// The escape used by package:js for Dart keywords and private names.
///
/// ```
/// assert_eq!(dartforge_emit_js::js::legacy_name("JS$class"), "class");
/// ```
pub fn legacy_name(name: &str) -> &str {
    name.strip_prefix("JS$").unwrap_or(name)
}

/// A computed key defines an own property even for the prototype setter.
pub(crate) fn legacy_literal_key(name: &str) -> String {
    let key = legacy_name(name);
    if key != name {
        format!("[{}]", string_literal(key))
    } else {
        prop_key(key)
    }
}

/// The access to a path of properties (`a.b`) from an object.
pub fn path_access(path: &str) -> String {
    path.split('.').map(prop_access).collect()
}

/// JS property access: a plain identifier or `['...']`.
pub fn prop_access(name: &str) -> String {
    bump(&NAMES, 1);
    if is_js_ident(name) {
        format!(".{name}")
    } else {
        format!("[{}]", string_literal(name))
    }
}

pub fn is_js_ident(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
        && !matches!(
            name,
            "break"
                | "case"
                | "catch"
                | "class"
                | "const"
                | "continue"
                | "debugger"
                | "default"
                | "delete"
                | "do"
                | "else"
                | "enum"
                | "export"
                | "extends"
                | "false"
                | "finally"
                | "for"
                | "function"
                | "if"
                | "import"
                | "in"
                | "instanceof"
                | "new"
                | "null"
                | "return"
                | "super"
                | "switch"
                | "this"
                | "throw"
                | "true"
                | "try"
                | "typeof"
                | "var"
                | "void"
                | "while"
                | "with"
                | "yield"
                | "let"
                | "static"
        )
}

/// Property key in an object literal or a class member.
pub fn prop_key(name: &str) -> String {
    bump(&NAMES, 1);
    if is_js_ident(name) {
        name.to_string()
    } else {
        format!("[{}]", string_literal(name))
    }
}

/// The test that `opts` carries the named argument `key`: `"key" in opts`,
/// or the own-property test for a name `Object.prototype` has
/// (`constructor`, `toString`…), which `in` would find inherited.
pub fn has_named(opts: &str, key: &str) -> String {
    const PROTOTYPE: &[&str] = &[
        "constructor",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toLocaleString",
        "toString",
        "valueOf",
        "__proto__",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
    ];
    if PROTOTYPE.contains(&key) {
        format!("dart.hOP.call({opts}, {})", string_literal(key))
    } else {
        format!("{} in {opts}", string_literal(key))
    }
}

/// The JS property of a record's named field: the runtime renames
/// `constructor` and `prototype` to `_constructor` and `_prototype`.
pub fn record_field_access(name: &str) -> String {
    match name {
        "constructor" | "prototype" => prop_access(&format!("_{name}")),
        _ => prop_access(name),
    }
}
