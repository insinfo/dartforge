//! Template maps: where the code of a generated library comes from in its
//! templates (`lib/src/compiler/ngx/source_spans.dart` and
//! `lib/src/cli/template_maps.dart` of ngx_next).
//!
//! While a library is generated, the code of a template expression, binding,
//! listener or input assignment is wrapped in markers: `\x01<id>\x02` opens the
//! span `<id>` and `\x03<id>\x04` closes it. Generated code never has these
//! control characters (every string literal escapes them), so the markers
//! survive any assembly of the code. [`strip`] removes them from the finished
//! library and says where each span ended up. `ngx build` writes the result to
//! `.dart_tool/ngx/template_maps/<path of the .ngx.dart file>.map`, in the
//! format `NGXM` version 2, with the [`Fingerprint`] of the generated code: `ngx
//! serve`, `ngx check` and the editor use it to report the errors that the Dart
//! tools find in generated code at the template.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustc_hash::FxHashMap;

/// A 128-bit fingerprint of the content of a file (`Fingerprint` of
/// `ngx/fingerprint.dart`): two lanes in the style of xxHash64, each finished
/// with the avalanche of MurmurHash3. It is not the hash of the cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    pub a: u64,
    pub b: u64,
}

impl Fingerprint {
    /// The fingerprint of `bytes` (`Fingerprint.ofBytes`).
    pub fn of_bytes(bytes: &[u8]) -> Self {
        let mut builder = FingerprintBuilder::new();
        builder.add_bytes(bytes);
        builder.finish()
    }
}

impl std::fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:016x}{:016x}", self.a, self.b)
    }
}

/// `FingerprintBuilder` of `ngx/fingerprint.dart`.
struct FingerprintBuilder {
    a: u64,
    b: u64,
    words: u64,
}

const P1: u64 = 0x9E37_79B1_85EB_CA87;
const P2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const P3: u64 = 0x1656_67B1_9E37_79F9;
const P4: u64 = 0x85EB_CA77_C2B2_AE63;
const P5: u64 = 0x27D4_EB2F_1656_67C5;

impl FingerprintBuilder {
    fn new() -> Self {
        FingerprintBuilder {
            a: P1.wrapping_add(P2),
            b: P5,
            words: 0,
        }
    }

    fn add(&mut self, w: u64) {
        self.a = self
            .a
            .wrapping_add(w.wrapping_mul(P2))
            .rotate_left(31)
            .wrapping_mul(P1);
        self.b = (self.b ^ w.wrapping_mul(P4))
            .rotate_left(27)
            .wrapping_mul(P3)
            .wrapping_add(P5);
        self.words = self.words.wrapping_add(1);
    }

    fn add_bytes(&mut self, bytes: &[u8]) {
        let (words, tail) = bytes.as_chunks::<8>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        let mut last = 0u64;
        for (i, b) in tail.iter().enumerate() {
            last |= u64::from(*b) << (8 * i);
        }
        self.add(last);
        self.add(bytes.len() as u64);
    }

    fn avalanche(mut h: u64) -> u64 {
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        h ^= h >> 33;
        h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
        h ^ (h >> 33)
    }

    fn finish(&self) -> Fingerprint {
        let a = Self::avalanche(self.a ^ self.words);
        let b = Self::avalanche(self.b.wrapping_add(a));
        Fingerprint { a, b }
    }
}

/// A file that spans of generated code come from: a template, or the Dart file
/// of a component, with its text.
#[derive(Debug)]
pub(crate) struct TargetFile {
    pub path: String,
    pub text: Arc<str>,
}

/// Where in a template a span of generated code comes from: the file and the
/// range in it, in UTF-16 units (`SourceSpanTarget`).
#[derive(Clone, Debug)]
pub(crate) struct Target {
    pub file: Arc<TargetFile>,
    pub start: usize,
    pub end: usize,
}

const OPEN: u8 = 0x01;
const OPEN_END: u8 = 0x02;
const CLOSE: u8 = 0x03;
const CLOSE_END: u8 = 0x04;

thread_local! {
    static TARGETS: RefCell<Option<Vec<Target>>> = const { RefCell::new(None) };
}

/// Runs `f`, which generates a library, recording the spans of its code; returns
/// what `f` returns and the targets of the spans. Without it, [`wrap`] leaves the
/// code as it is.
pub(crate) fn recording<T>(f: impl FnOnce() -> T) -> (T, Vec<Target>) {
    let previous = TARGETS.replace(Some(Vec::new()));
    let result = f();
    let targets = TARGETS.replace(previous).unwrap_or_default();
    (result, targets)
}

/// Whether spans are being recorded.
pub(crate) fn is_recording() -> bool {
    TARGETS.with_borrow(Option::is_some)
}

/// Opens a span of `target`: the marker and the id that closes it.
pub(crate) fn open(target: Target) -> Option<(String, usize)> {
    TARGETS.with_borrow_mut(|targets| {
        let targets = targets.as_mut()?;
        let id = targets.len();
        targets.push(target);
        Some((format!("\x01{id}\x02"), id))
    })
}

/// The marker that closes the span `id`.
pub(crate) fn close(id: usize) -> String {
    format!("\x03{id}\x04")
}

/// `code` wrapped in the markers of a span of `target`; unchanged when it is
/// empty or nothing is recorded (`SourceSpanRecorder.wrap`).
pub(crate) fn wrap(code: String, target: impl FnOnce() -> Option<Target>) -> String {
    if code.is_empty() || !is_recording() {
        return code;
    }
    let Some(target) = target() else {
        return code;
    };
    match open(target) {
        Some((marker, id)) => format!("{marker}{code}{}", close(id)),
        None => code,
    }
}

/// The markers of `text` and where they are: `(start, end, is_open, id)`.
fn markers(text: &str) -> Vec<(usize, usize, bool, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(found) = bytes[i..].iter().position(|b| *b == OPEN || *b == CLOSE) {
        let start = i + found;
        let mut j = start + 1;
        let mut id = 0usize;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            id = id
                .saturating_mul(10)
                .saturating_add(usize::from(bytes[j] - b'0'));
            j += 1;
        }
        // `[\x01\x03][0-9]+[\x02\x04]`.
        if j > start + 1 && j < bytes.len() && matches!(bytes[j], OPEN_END | CLOSE_END) {
            let is_open = bytes[start] == OPEN;
            let matches = bytes[j] == if is_open { OPEN_END } else { CLOSE_END };
            out.push((start, j + 1, is_open, if matches { id } else { usize::MAX }));
            i = j + 1;
        } else {
            i = start + 1;
        }
    }
    out
}

/// The lines of a text in UTF-16 units (`_Lines`): they end at `\n`, `\r\n`
/// and `\r`.
struct UnitLines {
    starts: Vec<usize>,
}

impl UnitLines {
    fn new(text: &str) -> Self {
        let mut starts = vec![0];
        let mut units = 0;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            units += c.len_utf16();
            match c {
                '\n' => starts.push(units),
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                        units += 1;
                    }
                    starts.push(units);
                }
                _ => {}
            }
        }
        UnitLines { starts }
    }

    /// The 1-based line and column of an offset in units.
    fn of(&self, offset: usize) -> (u64, u64) {
        let line = self.starts.partition_point(|s| *s <= offset) - 1;
        (line as u64 + 1, (offset - self.starts[line]) as u64 + 1)
    }
}

/// The lines of a text (`_Lines`), with byte offsets: they end at `\n`, `\r\n`
/// and `\r`. Columns are in UTF-16 units.
struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        let bytes = text.as_bytes();
        let mut starts = vec![0];
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\n' => starts.push(i + 1),
                b'\r' => {
                    if bytes.get(i + 1) == Some(&b'\n') {
                        i += 1;
                    }
                    starts.push(i + 1);
                }
                _ => {}
            }
            i += 1;
        }
        Lines { text, starts }
    }

    /// The 1-based line and column of a byte offset.
    fn of(&self, offset: usize) -> (u64, u64) {
        let line = self.starts.partition_point(|s| *s <= offset) - 1;
        let start = self.starts[line];
        let slice = &self.text.as_bytes()[start..offset.min(self.text.len())];
        let column = if slice.is_ascii() {
            slice.len()
        } else {
            String::from_utf8_lossy(slice).encode_utf16().count()
        };
        (line as u64 + 1, column as u64 + 1)
    }
}

/// Where the template spans of a generated library ended up
/// (`GeneratedSourceMap`): nine numbers per span, by generated start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SourceMap {
    pub sources: Vec<String>,
    pub spans: Vec<u64>,
}

/// Removes the markers of the spans in `targets` from `text`: the code, and where
/// the spans are in it (`SourceSpanRecorder.strip`). A marker that does not
/// match the recorded spans is kept as text.
pub(crate) fn strip(text: String, targets: &[Target]) -> (String, SourceMap) {
    let found = markers(&text);
    let mut starts: Vec<usize> = Vec::new();
    let mut ends: Vec<Option<usize>> = Vec::new();
    let mut ids: Vec<usize> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut removed = 0;
    let mut kept: Vec<(usize, usize)> = Vec::new();
    for (start, end, is_open, id) in found {
        let valid = id < targets.len() && (is_open || stack.last().is_some_and(|k| ids[*k] == id));
        if !valid {
            continue;
        }
        if is_open {
            stack.push(starts.len());
            starts.push(start - removed);
            ends.push(None);
            ids.push(id);
        } else if let Some(k) = stack.pop() {
            ends[k] = Some(start - removed);
        }
        kept.push((start, end));
        removed += end - start;
    }
    if kept.is_empty() {
        return (text, SourceMap::default());
    }
    let mut code = String::with_capacity(text.len() - removed);
    let mut copied = 0;
    for (start, end) in kept {
        code.push_str(&text[copied..start]);
        copied = end;
    }
    code.push_str(&text[copied..]);
    let map = source_map(&code, &starts, &ends, &ids, targets);
    (code, map)
}

/// `GeneratedSourceMap._fromSpans`.
fn source_map(
    code: &str,
    starts: &[usize],
    ends: &[Option<usize>],
    ids: &[usize],
    targets: &[Target],
) -> SourceMap {
    let generated = Lines::new(code);
    let mut templates: FxHashMap<&str, UnitLines> = FxHashMap::default();
    let mut index: FxHashMap<&str, u64> = FxHashMap::default();
    let mut map = SourceMap::default();
    let mut same_range: Vec<usize> = Vec::new();
    for i in 0..starts.len() {
        let start = starts[i];
        let Some(end) = ends[i].filter(|end| *end > start) else {
            continue;
        };
        let t = &targets[ids[i]];
        // Nested spans with the same range and target add nothing.
        if let Some(first) = same_range.first()
            && (starts[*first] != start || ends[*first] != Some(end))
        {
            same_range.clear();
        }
        let repeats = same_range.iter().any(|k| {
            let o = &targets[ids[*k]];
            o.start == t.start && o.end == t.end && o.file.path == t.file.path
        });
        if repeats {
            continue;
        }
        same_range.push(i);
        let (line, column) = generated.of(start);
        let (end_line, end_column) = generated.of(end);
        let lines = templates
            .entry(&t.file.path)
            .or_insert_with(|| UnitLines::new(&t.file.text));
        let (sl, sc) = lines.of(t.start);
        let (sel, sec) = lines.of(t.end.max(t.start));
        let source = *index.entry(&t.file.path).or_insert_with(|| {
            map.sources.push(t.file.path.clone());
            map.sources.len() as u64 - 1
        });
        map.spans
            .extend([line, column, end_line, end_column, source, sl, sc, sel, sec]);
    }
    map
}

/// Writes LEB128 numbers, signed ones in zigzag, and UTF-8 strings with their
/// length.
#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn uint(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.0.push((v as u8 & 0x7F) | 0x80);
            v >>= 7;
        }
        self.0.push(v as u8);
    }

    fn sint(&mut self, v: i64) {
        let zigzag = if v >= 0 {
            (v as u64) << 1
        } else {
            (v.unsigned_abs() << 1) - 1
        };
        self.uint(zigzag);
    }

    fn string(&mut self, s: &str) {
        self.uint(s.len() as u64);
        self.0.extend_from_slice(s.as_bytes());
    }
}

/// `NGXM` and the version of the format.
const MAGIC: [u8; 5] = [0x4E, 0x47, 0x58, 0x4D, 2];

impl SourceMap {
    /// The binary form (`GeneratedSourceMap.encode`): `relativize` turns the
    /// absolute paths of the templates into what is stored.
    pub fn encode(&self, fingerprint: &str, relativize: impl Fn(&str) -> String) -> Vec<u8> {
        let mut w = Writer(MAGIC.to_vec());
        w.string(fingerprint);
        w.uint(self.sources.len() as u64);
        for s in &self.sources {
            w.string(&relativize(s));
        }
        w.uint((self.spans.len() / 9) as u64);
        let (mut line, mut column, mut source_line, mut source_column) = (1i64, 1i64, 1i64, 1i64);
        let signed = |v: u64| v as i64;
        for s in self.spans.as_chunks::<9>().0 {
            let [gl, gc, gel, gec, src, sl, sc, sel, sec] = [
                signed(s[0]),
                signed(s[1]),
                signed(s[2]),
                s[3] as i64,
                s[4] as i64,
                signed(s[5]),
                signed(s[6]),
                signed(s[7]),
                s[8] as i64,
            ];
            w.sint(gl - line);
            w.sint(if gl == line { gc - column } else { gc });
            w.sint(gel - gl);
            w.uint(gec as u64);
            w.uint(src as u64);
            w.sint(sl - source_line);
            w.sint(sc - source_column);
            w.sint(sel - sl);
            w.uint(sec as u64);
            (line, column, source_line, source_column) = (gl, gc, sl, sc);
        }
        w.0
    }
}

/// The directory of the template maps, under the root of the package.
const DIRECTORY: [&str; 3] = [".dart_tool", "ngx", "template_maps"];

/// The template map of the generated library at `generated`, in the package at
/// `root`; `None` when it is outside the package (`templateMapPathFor`).
pub(crate) fn map_path(root: &Path, generated: &Path) -> Option<PathBuf> {
    let relative = generated.strip_prefix(root).ok()?;
    if relative.as_os_str().is_empty() {
        return None;
    }
    let mut path = root.to_path_buf();
    for part in DIRECTORY {
        path.push(part);
    }
    let mut name = relative.as_os_str().to_os_string();
    name.push(".map");
    path.push(name);
    Some(path)
}

/// Whether `path` is in the directory of the template maps of a package.
pub(crate) fn is_map_path(path: &Path) -> bool {
    let parts: Vec<_> = path.components().map(|c| c.as_os_str()).collect();
    parts
        .windows(DIRECTORY.len())
        .any(|w| w.iter().zip(DIRECTORY).all(|(a, b)| *a == b))
}

/// `path` as the map stores it: relative to `root`, with `/`, when it is inside.
fn relative(root: &str, path: &str) -> String {
    let inside = path
        .strip_prefix(root)
        .and_then(|rest| rest.strip_prefix(['/', '\\']))
        .filter(|rest| !rest.is_empty());
    match inside {
        Some(rest) => rest.replace('\\', "/"),
        None => path.replace('\\', "/"),
    }
}

/// The bytes of the template map of a generated library with `code`.
pub(crate) fn encode(root: &Path, code: &str, map: &SourceMap) -> Vec<u8> {
    let fingerprint = Fingerprint::of_bytes(code.as_bytes()).to_string();
    let root = root.to_string_lossy();
    let root = root.trim_end_matches(['/', '\\']);
    map.encode(&fingerprint, |p| relative(root, p))
}

/// The text of the map with the bytes `bytes`, one line per span, or `None` when
/// they are not a map of this format (`GeneratedSourceMap.decode`). For tools
/// that compare maps.
pub fn describe_encoded(bytes: &[u8]) -> Option<String> {
    use std::fmt::Write as _;
    struct Reader<'a>(&'a [u8], usize);
    impl Reader<'_> {
        fn uint(&mut self) -> Option<u64> {
            let mut v = 0u64;
            let mut shift = 0;
            while shift < 63 {
                let b = *self.0.get(self.1)?;
                self.1 += 1;
                v |= u64::from(b & 0x7F) << shift;
                if b < 0x80 {
                    return Some(v);
                }
                shift += 7;
            }
            None
        }
        fn sint(&mut self) -> Option<i64> {
            let v = self.uint()?;
            Some(if v % 2 == 0 {
                (v >> 1) as i64
            } else {
                -(v.div_ceil(2) as i64)
            })
        }
        fn string(&mut self) -> Option<String> {
            let n = usize::try_from(self.uint()?).ok()?;
            let s = self.0.get(self.1..self.1.checked_add(n)?)?;
            self.1 += n;
            String::from_utf8(s.to_vec()).ok()
        }
    }
    let mut r = Reader(bytes, 0);
    if bytes.get(..MAGIC.len())? != MAGIC {
        return None;
    }
    r.1 = MAGIC.len();
    let mut out = format!("fingerprint {}\n", r.string()?);
    let sources: Vec<String> = (0..r.uint()?).map(|_| r.string()).collect::<Option<_>>()?;
    let (mut line, mut column, mut source_line, mut source_column) = (1i64, 1i64, 1i64, 1i64);
    for _ in 0..r.uint()? {
        let (dl, c, del, gec, src) = (r.sint()?, r.sint()?, r.sint()?, r.uint()?, r.uint()?);
        let (dsl, dsc, dsel, sec) = (r.sint()?, r.sint()?, r.sint()?, r.uint()?);
        let gl = line + dl;
        let gc = if dl == 0 { column + c } else { c };
        let (sl, sc) = (source_line + dsl, source_column + dsc);
        let source = sources.get(usize::try_from(src).ok()?)?;
        let _ = writeln!(
            out,
            "{gl}:{gc}-{}:{gec} {source}:{sl}:{sc}-{}:{sec}",
            gl + del,
            sl + dsel
        );
        (line, column, source_line, source_column) = (gl, gc, sl, sc);
    }
    (r.1 == bytes.len()).then_some(out)
}

/// The text of `map` for a test: one line per span.
#[cfg(test)]
pub(crate) fn describe(map: &SourceMap) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for s in map.spans.as_chunks::<9>().0 {
        let _ = writeln!(
            out,
            "{}:{}-{}:{} {}:{}:{}-{}:{}",
            s[0], s[1], s[2], s[3], map.sources[s[4] as usize], s[5], s[6], s[7], s[8]
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_are_those_of_the_official_compiler() {
        // Printed by `Fingerprint.ofBytes` of ngx_next afa0013.
        for (text, expected) in [
            ("", "7ca89ba1967f4f5ae815291c01b1e927"),
            ("a", "93005a64c62e8fbb32b12d8ff6bd994a"),
            ("abcdefg", "7ce8a80ab238fadbc81a357719566c02"),
            ("abcdefgh", "29379f7f3b9452b4a237324f03f21e0c"),
            ("abcdefghi", "766372f5835b292c7eac54f89c337322"),
            ("é😀 \n\r\t", "74bda8200a86f912902356b3354e257d"),
            ("abcdefghijklmnop", "e271a5cf6ee5ded15c65ace3f2cfc1a4"),
        ] {
            assert_eq!(Fingerprint::of_bytes(text.as_bytes()).to_string(), expected);
        }
        let x = "x".repeat(1000);
        assert_eq!(
            Fingerprint::of_bytes(x.as_bytes()).to_string(),
            "fcdfb7ef670c17650392568969203e7e"
        );
    }

    #[test]
    fn maps_are_encoded_as_by_the_official_compiler() {
        let map = SourceMap {
            sources: vec!["/r/lib/a.html".into(), "/x/b.dart".into()],
            spans: vec![
                1, 5, 1, 9, 0, 2, 3, 2, 7, 3, 1, 4, 2, 1, 10, 1, 10, 4, 3, 2, 3, 4, 0, 1, 1, 1, 2,
            ],
        };
        let relativize = |p: &str| p.strip_prefix("/r/").unwrap_or(p).to_string();
        let bytes = map.encode("abc", relativize);
        // Printed by `GeneratedSourceMap.encode` of ngx_next afa0013.
        let expected = [
            78, 71, 88, 77, 2, 3, 97, 98, 99, 2, 10, 108, 105, 98, 47, 97, 46, 104, 116, 109, 108,
            9, 47, 120, 47, 98, 46, 100, 97, 114, 116, 3, 0, 8, 0, 9, 0, 2, 4, 0, 7, 4, 2, 2, 2, 1,
            16, 3, 0, 4, 0, 2, 0, 4, 0, 17, 0, 0, 2,
        ];
        assert_eq!(bytes, expected);
    }

    #[test]
    fn markers_are_stripped_and_nested_repeats_dropped() {
        let file = Arc::new(TargetFile {
            path: "/t.html".to_string(),
            text: Arc::from("ab\r\ncdé"),
        });
        let target = |start, end| Target {
            file: Arc::clone(&file),
            start,
            end,
        };
        let ((), targets) = recording(|| {
            let inner = wrap("x.é".to_string(), || Some(target(4, 6)));
            assert!(inner.starts_with('\x01'));
            let same = wrap(inner, || Some(target(4, 6)));
            let outer = wrap(format!("f({same})"), || Some(target(0, 1)));
            let stray = "\x017\x02";
            let code = format!("// {stray}\nv = {outer};");
            let (code, map) = strip(code, &TARGETS.with_borrow(|t| t.clone().unwrap()));
            assert_eq!(code, format!("// {stray}\nv = f(x.é);"));
            assert_eq!(
                describe(&map),
                "2:5-2:11 /t.html:1:1-1:2\n2:7-2:10 /t.html:2:1-2:3\n"
            );
        });
        assert_eq!(targets.len(), 3);
        assert_eq!(wrap("a".to_string(), || Some(target(0, 1))), "a");
    }

    #[test]
    fn maps_are_under_the_dart_tool_directory() {
        let root = Path::new("/p");
        let generated = root.join("lib").join("a.ngx.dart");
        let expected = root
            .join(".dart_tool")
            .join("ngx")
            .join("template_maps")
            .join("lib")
            .join("a.ngx.dart.map");
        assert_eq!(map_path(root, &generated), Some(expected.clone()));
        assert!(is_map_path(&expected));
        assert!(!is_map_path(&generated));
        assert_eq!(map_path(root, Path::new("/q/a.ngx.dart")), None);
        assert_eq!(relative("/p", "/p/lib/a.html"), "lib/a.html");
        assert_eq!(relative("/p", "/q/a.html"), "/q/a.html");
    }
}
