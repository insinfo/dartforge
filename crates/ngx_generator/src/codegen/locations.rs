//! Where the places of a template are in the file that holds it.

use crate::expr::{Position, units};
use crate::metadata::Literal;

/// The places of a template, counted in UTF-16 units as the official compiler
/// counts them.
#[derive(Debug)]
pub(super) struct Locations {
    /// Where each line of the file starts.
    lines: Vec<usize>,
    /// The length of the file.
    length: usize,
    /// The place in the file of each unit of an inline template, and of its end.
    /// `None` for a template that is a file.
    inline: Option<Vec<usize>>,
    /// For an inline template made of adjacent literals, the unit that starts
    /// each literal after the first and the end of the content before it.
    breaks: Vec<(usize, usize)>,
    /// Whether the units of the template are its bytes.
    is_ascii: bool,
}

/// A place in a file. All of them start at zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Location {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl Locations {
    /// The places of `template` in `file`, which holds it in `literal` unless it
    /// is the template.
    pub fn new(file: &str, template: &str, literal: Option<&Literal>) -> Self {
        let mut lines = vec![0];
        let mut length = 0;
        for c in file.chars() {
            length += c.len_utf16();
            if c == '\n' {
                lines.push(length);
            }
        }
        let (inline, breaks) = match literal.map(|l| inline_offsets(file, template, l)) {
            Some((offsets, breaks)) => (Some(offsets), breaks),
            None => (None, Vec::new()),
        };
        Locations {
            lines,
            length,
            inline,
            breaks,
            is_ascii: template.is_ascii(),
        }
    }

    /// The unit of `template` at `at`.
    fn place(&self, template: &str, at: Position) -> usize {
        let mut base = at.base.min(template.len());
        while !template.is_char_boundary(base) {
            base -= 1;
        }
        at.units
            + if self.is_ascii {
                base
            } else {
                units(&template[..base])
            }
    }

    /// The offset in the file, in UTF-16 units, of `at`, a place of `template`
    /// (`TemplateSourceMap.toFile`).
    pub fn start(&self, template: &str, at: Position) -> usize {
        let place = self.place(template, at);
        match &self.inline {
            Some(offsets) => offsets[place.min(offsets.len() - 1)],
            None => place,
        }
    }

    /// The offset in the file of the end of a range of `template` that ends at
    /// `at`: the end of the unit before it, so that the range never takes the
    /// escape or the literal boundary after it (`TemplateSourceMap.toFileEnd`).
    pub fn end(&self, template: &str, at: Position) -> usize {
        let place = self.place(template, at);
        let Some(offsets) = &self.inline else {
            return place;
        };
        if place == 0 {
            return offsets[0];
        }
        if let Some((_, end)) = self.breaks.iter().rev().find(|(unit, _)| *unit == place) {
            return *end;
        }
        offsets[place.min(offsets.len() - 1)]
    }

    /// Where `at`, a place of `template`, is in the file.
    pub fn of(&self, template: &str, at: Position) -> Location {
        let offset = self.start(template, at).min(self.length);
        let line = self.lines.partition_point(|start| *start <= offset) - 1;
        Location {
            offset,
            line,
            column: offset - self.lines[line],
        }
    }
}

/// The place in the file of each unit of `template` and of its end: exact when
/// the literal has the value of the template, else after the start of its
/// content.
fn inline_offsets(
    file: &str,
    template: &str,
    literal: &Literal,
) -> (Vec<usize>, Vec<(usize, usize)>) {
    let start = units(&file[..literal.offset]);
    let source: Vec<u16> = file[literal.offset..literal.end].encode_utf16().collect();
    let (value, offsets, breaks) = decode(&source);
    if value.iter().copied().eq(template.encode_utf16()) {
        let breaks = breaks.into_iter().map(|(u, end)| (u, start + end));
        (
            offsets.iter().map(|o| start + o).collect(),
            breaks.collect(),
        )
    } else {
        let content = start + content_start(&source);
        (
            (0..=units(template)).map(|i| content + i).collect(),
            Vec::new(),
        )
    }
}

/// Whether `source`, an expression of a Dart file, is a string literal with the
/// value `text`.
pub(super) fn is_literal_of(source: &str, text: &str) -> bool {
    source
        .strip_prefix('r')
        .unwrap_or(source)
        .starts_with(['\'', '"'])
        && decode(&source.encode_utf16().collect::<Vec<_>>())
            .0
            .into_iter()
            .eq(text.encode_utf16())
}

const QUOTE: u16 = b'\'' as u16;
const DOUBLE_QUOTE: u16 = b'"' as u16;
const BACKSLASH: u16 = b'\\' as u16;
const LF: u16 = b'\n' as u16;
const CR: u16 = b'\r' as u16;

fn is(c: u16, chars: &str) -> bool {
    u8::try_from(c).is_ok_and(|c| chars.as_bytes().contains(&c))
}

fn starts_with(source: &[u16], text: &str) -> bool {
    source.len() >= text.len()
        && source
            .iter()
            .zip(text.bytes())
            .all(|(a, b)| *a == u16::from(b))
}

/// Where the content of the literal at the start of `source` starts.
pub(super) fn content_offset(source: &str) -> usize {
    // A quote, its prefix and a line break are ASCII.
    let start: Vec<u16> = source.bytes().take(6).map(u16::from).collect();
    content_start(&start)
}

/// Where the content of the first literal starts.
fn content_start(source: &[u16]) -> usize {
    let raw = usize::from(source.first().is_some_and(|c| is(*c, "rR")));
    let rest = &source[raw.min(source.len())..];
    if !starts_with(rest, "'''") && !starts_with(rest, "\"\"\"") {
        return (raw + 1).min(source.len());
    }
    let line_end = if starts_with(&rest[3..], "\r\n") {
        2
    } else {
        usize::from(starts_with(&rest[3..], "\n"))
    };
    raw + 3 + line_end
}

/// The value of adjacent string literals, the place of each unit of it, then the
/// end of the last content, and for each literal after the first, the unit that
/// starts it and the end of the content before it.
type Decoded = (Vec<u16>, Vec<usize>, Vec<(usize, usize)>);

/// Decodes the adjacent string literals of `source`.
fn decode(source: &[u16]) -> Decoded {
    let (mut value, mut offsets, mut content_end) = (Vec::new(), Vec::new(), 0);
    let mut breaks = Vec::new();
    let mut first = true;
    let at = |i: usize| source.get(i).copied();
    let mut i = 0;
    while let Some(c) = at(i) {
        if is(c, " \t\n\r") {
            i += 1;
            continue;
        }
        if starts_with(&source[i..], "//") {
            i += source[i..]
                .iter()
                .position(|c| *c == LF)
                .unwrap_or(source.len() - i);
            continue;
        }
        if starts_with(&source[i..], "/*") {
            let body = i + 2;
            i = (body..source.len())
                .find(|i| starts_with(&source[*i..], "*/"))
                .map_or(source.len(), |i| i + 2);
            continue;
        }
        let raw = is(c, "rR");
        let open = i + usize::from(raw);
        let Some(quote @ (QUOTE | DOUBLE_QUOTE)) = at(open) else {
            break;
        };
        let triple = at(open + 1) == Some(quote) && at(open + 2) == Some(quote);
        let width = if triple { 3 } else { 1 };
        let mut start = open + width;
        let mut end = start;
        while let Some(c) = at(end) {
            if !raw && c == BACKSLASH {
                end += 2;
            } else if c == quote
                && (!triple || at(end + 1) == Some(quote) && at(end + 2) == Some(quote))
                || !triple && (c == LF || c == CR)
            {
                break;
            } else {
                end += 1;
            }
        }
        let closed = at(end) == Some(quote);
        end = end.min(source.len());
        if triple {
            start = skip_first_line(source, start, end);
        }
        if !first {
            breaks.push((offsets.len(), content_end));
        }
        first = false;
        while start < end {
            if source[start] == BACKSLASH && !raw {
                start = decode_escape(source, start, end, &mut value, &mut offsets);
            } else {
                value.push(source[start]);
                offsets.push(start);
                start += 1;
            }
        }
        content_end = end;
        i = if closed { end + width } else { end };
    }
    offsets.push(content_end);
    (value, offsets, breaks)
}

/// The content after the line end that can follow the quotes, and the white
/// space before it, which are not part of the value.
fn skip_first_line(source: &[u16], start: usize, end: usize) -> usize {
    let mut i = start;
    while i < end && is(source[i], " \t") {
        i += 1;
    }
    match source[i..end] {
        [CR, LF, ..] => i + 2,
        [CR | LF, ..] => i + 1,
        _ => start,
    }
}

/// Decodes the escape at `i` and returns the place after it.
fn decode_escape(
    source: &[u16],
    i: usize,
    end: usize,
    value: &mut Vec<u16>,
    offsets: &mut Vec<usize>,
) -> usize {
    let mut emit = |code: u32| {
        // A surrogate half is a unit of its own.
        let half = u16::try_from(code).ok();
        let mut buffer = [0; 2];
        let pair = char::from_u32(code)
            .or_else(|| half.is_none().then_some(char::REPLACEMENT_CHARACTER))
            .map(|c| &*c.encode_utf16(&mut buffer));
        for unit in pair.map_or_else(|| half.into_iter().collect(), <[u16]>::to_vec) {
            value.push(unit);
            offsets.push(i);
        }
    };
    if i + 1 >= end {
        emit(BACKSLASH.into());
        return end;
    }
    let hex = |from: usize, to: usize| {
        let digits = String::from_utf16(source.get(from..to).filter(|_| to <= end)?).ok()?;
        u32::from_str_radix(&digits, 16)
            .ok()
            .filter(|_| !digits.starts_with('+'))
    };
    let c = source[i + 1];
    let mut next = i + 2;
    let mut number = |from: usize, to: usize, after: usize| {
        let code = hex(from, to);
        if code.is_some() {
            next = after;
        }
        code.unwrap_or(c.into())
    };
    let code = match u8::try_from(c).unwrap_or(0) {
        b'n' => 0x0A,
        b'r' => 0x0D,
        b't' => 0x09,
        b'b' => 0x08,
        b'f' => 0x0C,
        b'v' => 0x0B,
        b'x' => number(i + 2, i + 4, i + 4),
        b'u' if source.get(i + 2) == Some(&b'{'.into()) => {
            match (i + 3..end).find(|k| source[*k] == u16::from(b'}')) {
                Some(close) => number(i + 3, close, close + 1),
                None => c.into(),
            }
        }
        b'u' => number(i + 2, i + 6, i + 6),
        b'\r' if i + 2 < end && source[i + 2] == LF => {
            emit(CR.into());
            emit(LF.into());
            return i + 3;
        }
        _ => c.into(),
    };
    emit(code);
    next
}

#[cfg(test)]
mod tests {
    use super::{Location, Locations, decode};
    use crate::metadata::Literal;

    fn decoded(source: &str) -> (String, Vec<usize>) {
        let units: Vec<u16> = source.encode_utf16().collect();
        let (value, offsets, _) = decode(&units);
        (String::from_utf16(&value).unwrap(), offsets)
    }

    #[test]
    fn decodes_literals() {
        assert_eq!(decoded("'ab'"), ("ab".into(), vec![1, 2, 3]));
        assert_eq!(decoded(r"r'a\n'"), (r"a\n".into(), vec![2, 3, 4, 5]));
        assert_eq!(
            decoded(r"'\n\x41\u0042\u{1F600}c'"),
            ("\nAB\u{1F600}c".into(), vec![1, 3, 7, 13, 13, 22, 23])
        );
        assert_eq!(
            decoded("'a' // '\n /* */ \"b\""),
            ("ab".into(), vec![1, 17, 18])
        );
        assert_eq!(decoded("'''  \r\na'b'''").0, "a'b");
        assert_eq!(decoded("'''  a'''").0, "  a");
    }

    #[test]
    fn finds_places_through_escapes() {
        let file = "é\nx = '\\'<b>\\'';";
        let literal = Literal {
            value: "'<b>'".to_string(),
            offset: file.find('\'').unwrap(),
            end: file.len() - 1,
        };
        let inline = Locations::new(file, &literal.value, Some(&literal));
        let expected = Location {
            offset: 9,
            line: 1,
            column: 7,
        };
        assert_eq!(inline.of(&literal.value, 1.into()), expected);
        let external = Locations::new("é\r\n<b>", "é\r\n<b>", None);
        let expected = Location {
            offset: 3,
            line: 1,
            column: 0,
        };
        assert_eq!(external.of("é\r\n<b>", 4.into()), expected);
        assert_eq!(external.of("é\r\n<b>", 400.into()).offset, 6);
    }
}
