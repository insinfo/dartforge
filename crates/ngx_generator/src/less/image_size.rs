//! The size of an image for `image-size()`, as the `probe-image-size`
//! package (7.5.0) reads it: port of the `data/image_size.dart` of the
//! ngx_next port (MIT license, Copyright (c) 2015 Vitaly Puzrin). The
//! regular expressions of its SVG parser are scanned by hand here.

use super::R;
use super::js::{dart_trim, is_space, js_parse_float};

/// A read out of the data (Dart's `RangeError`): the file is incomplete.
struct OutOfRange;

type Size = Option<(f64, f64)>;

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn u8(&self, i: usize) -> Result<u8, OutOfRange> {
        self.0.get(i).copied().ok_or(OutOfRange)
    }

    fn take<const N: usize>(&self, i: usize) -> Result<[u8; N], OutOfRange> {
        let slice = self
            .0
            .get(i..i.checked_add(N).ok_or(OutOfRange)?)
            .ok_or(OutOfRange)?;
        let mut out = [0u8; N];
        out.copy_from_slice(slice);
        Ok(out)
    }

    fn u16be(&self, i: usize) -> Result<u32, OutOfRange> {
        Ok(u32::from(u16::from_be_bytes(self.take::<2>(i)?)))
    }

    fn u16le(&self, i: usize) -> Result<u32, OutOfRange> {
        Ok(u32::from(u16::from_le_bytes(self.take::<2>(i)?)))
    }

    fn u32be(&self, i: usize) -> Result<u32, OutOfRange> {
        Ok(u32::from_be_bytes(self.take::<4>(i)?))
    }

    fn u32le(&self, i: usize) -> Result<u32, OutOfRange> {
        Ok(u32::from_le_bytes(self.take::<4>(i)?))
    }

    fn has(&self, offset: usize, signature: &[u8]) -> bool {
        self.0.get(offset..offset + signature.len()) == Some(signature)
    }

    fn name(&self, offset: usize) -> Result<[u8; 4], OutOfRange> {
        self.take::<4>(offset)
    }
}

fn of(width: f64, height: f64) -> Size {
    Some((width, height))
}

/// The size of an image, `None` when its format is not known.
pub(crate) fn read_image_size(data: &[u8]) -> R<Option<(f64, f64)>> {
    let b = Bytes(data);
    type Parser = fn(&Bytes<'_>) -> Result<Size, OutOfRange>;
    let parsers: [(&str, Parser); 10] = [
        ("avif", avif),
        ("bmp", bmp),
        ("gif", gif),
        ("ico", ico),
        ("jpeg", jpeg),
        ("png", png),
        ("psd", psd),
        ("svg", svg),
        ("tiff", tiff),
        ("webp", webp),
    ];
    for (_, parse) in parsers {
        if let Ok(Some((w, h))) = parse(&b) {
            return Ok(if w > 0.0 && h > 0.0 {
                Some((w, h))
            } else {
                None
            });
        }
    }
    Ok(None)
}

/// `[\w:.-]`.
fn is_svg_name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b':' | b'.' | b'-')
}

fn is_svg_name_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b':'
}

fn is_xml_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n')
}

/// The end of `<?[^]*?\?>` or `<!--[^]*?-->` at `i`.
fn lazy_until(t: &[u8], i: usize, open: &[u8], close: &[u8]) -> Option<usize> {
    if !t[i..].starts_with(open) {
        return None;
    }
    let from = i + open.len();
    t[from..]
        .windows(close.len())
        .position(|w| w == close)
        .map(|p| from + p + close.len())
}

/// The end of a quoted string (`"[^"]*"` or `'[^']*'`) at `i`.
fn quoted_end(t: &[u8], i: usize) -> Option<usize> {
    let q = *t.get(i)?;
    if q != b'"' && q != b'\'' {
        return None;
    }
    t[i + 1..]
        .iter()
        .position(|c| *c == q)
        .map(|p| i + 1 + p + 1)
}

/// `<![A-Za-z](?:[^"'>]|"[^"]*"|'[^']*')*>` at `i` (a declaration of the
/// internal subset).
fn subset_declaration_end(t: &[u8], i: usize) -> Option<usize> {
    if !t[i..].starts_with(b"<!") || !t.get(i + 2)?.is_ascii_alphabetic() {
        return None;
    }
    let mut j = i + 3;
    loop {
        match *t.get(j)? {
            b'>' => return Some(j + 1),
            b'"' | b'\'' => j = quoted_end(t, j)?,
            _ => j += 1,
        }
    }
}

/// The DOCTYPE at `i`, with its internal subset.
fn doctype_end(t: &[u8], i: usize) -> Option<usize> {
    if !t[i..].starts_with(b"<!") || !t.get(i + 2)?.is_ascii_alphabetic() {
        return None;
    }
    let mut j = i + 3;
    loop {
        match *t.get(j)? {
            b'>' => return Some(j + 1),
            b'"' | b'\'' => j = quoted_end(t, j)?,
            b'[' => {
                j += 1;
                loop {
                    match *t.get(j)? {
                        b']' => {
                            j += 1;
                            break;
                        }
                        b'<' => {
                            j = lazy_until(t, j, b"<?", b"?>")
                                .or_else(|| lazy_until(t, j, b"<!--", b"-->"))
                                .or_else(|| subset_declaration_end(t, j))?;
                        }
                        _ => j += 1,
                    }
                }
            }
            _ => j += 1,
        }
    }
}

/// The end of the `<svg` tag that the text starts with (`_svgTag`).
fn svg_tag_end(t: &[u8]) -> Option<usize> {
    let mut i = if t.starts_with(&[0xEF, 0xBB, 0xBF]) {
        3
    } else {
        0
    };
    // What may be before the element.
    loop {
        if i < t.len() && is_xml_space(t[i]) {
            i += 1;
            continue;
        }
        if t.get(i) == Some(&b'<') {
            let next = lazy_until(t, i, b"<?", b"?>")
                .or_else(|| lazy_until(t, i, b"<!--", b"-->"))
                .or_else(|| doctype_end(t, i));
            if let Some(next) = next {
                i = next;
                continue;
            }
        }
        break;
    }
    if t.get(i) != Some(&b'<') {
        return None;
    }
    let is_svg_at = |p: usize| {
        t[p..].starts_with(b"svg") && !t.get(p + 3).is_some_and(|c| is_svg_name_char(*c))
    };
    let start = i + 1;
    if t.get(start).is_some_and(|c| is_svg_name_start(*c)) {
        let mut run = start + 1;
        while run < t.len() && is_svg_name_char(t[run]) {
            run += 1;
        }
        // The longest prefix first.
        for p in (start..run).rev() {
            if t[p] == b':' && is_svg_at(p + 1) {
                return Some(p + 4);
            }
        }
    }
    if is_svg_at(start) {
        Some(start + 3)
    } else {
        None
    }
}

enum Attribute {
    End,
    Pair(String, String),
}

/// `_svgAttribute` at `i`: the attribute and the position after it.
fn svg_attribute(t: &[u8], mut i: usize) -> Option<(Attribute, usize)> {
    while i < t.len() && is_xml_space(t[i]) {
        i += 1;
    }
    if t.get(i) == Some(&b'>') {
        return Some((Attribute::End, i + 1));
    }
    if t.get(i) == Some(&b'/') && t.get(i + 1) == Some(&b'>') {
        return Some((Attribute::End, i + 2));
    }
    if !t.get(i).is_some_and(|c| is_svg_name_start(*c)) {
        return None;
    }
    let name_start = i;
    i += 1;
    while i < t.len() && is_svg_name_char(t[i]) {
        i += 1;
    }
    let name = latin1(&t[name_start..i]);
    let value = (|| -> Option<(String, usize)> {
        let mut j = i;
        while j < t.len() && is_xml_space(t[j]) {
            j += 1;
        }
        if t.get(j) != Some(&b'=') {
            return None;
        }
        j += 1;
        while j < t.len() && is_xml_space(t[j]) {
            j += 1;
        }
        let followed = |p: usize| {
            t.get(p)
                .is_some_and(|c| is_space(u32::from(*c)) || *c == b'>' || *c == b'/')
        };
        match *t.get(j)? {
            q @ (b'"' | b'\'') => {
                let end = quoted_end(t, j)?;
                if q == b'"' && !followed(end) {
                    return None;
                }
                if q == b'\'' && !followed(end) {
                    return None;
                }
                Some((latin1(&t[j + 1..end - 1]), end))
            }
            _ => {
                let start = j;
                while j < t.len()
                    && !(t[j] <= 0x20 || matches!(t[j], b'"' | b'\'' | b'=' | b'<' | b'>' | b'`'))
                {
                    j += 1;
                }
                if j > start {
                    Some((latin1(&t[start..j]), j))
                } else {
                    None
                }
            }
        }
    })();
    Some(match value {
        Some((value, end)) => (Attribute::Pair(name, value), end),
        None => (Attribute::Pair(name, String::new()), i),
    })
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// `(?:in|mm|cm|pt|pc|px|em|ex)$`, or `px`.
fn svg_unit(value: &str) -> &str {
    for unit in ["in", "mm", "cm", "pt", "pc", "px", "em", "ex"] {
        if value.ends_with(unit) {
            return unit;
        }
    }
    "px"
}

/// `text.split(RegExp(r'[\s,]+'))`.
fn split_svg_list(text: &str) -> Vec<&str> {
    let is_separator = |c: char| c == ',' || is_space(c as u32);
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((p, c)) = chars.next() {
        if is_separator(c) {
            out.push(&text[start..p]);
            let mut end = p + c.len_utf8();
            while let Some(&(q, d)) = chars.peek() {
                if !is_separator(d) {
                    break;
                }
                end = q + d.len_utf8();
                chars.next();
            }
            start = end;
        }
    }
    out.push(&text[start..]);
    out
}

fn svg(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    // As upstream, the tag has to be in the first 10 KB.
    let t = &b.0[..b.0.len().min(10 * 1024)];
    let Some(mut position) = svg_tag_end(t) else {
        return Ok(None);
    };
    let mut attributes: Vec<(String, String)> = Vec::new();
    loop {
        let Some((attribute, end)) = svg_attribute(t, position) else {
            return Ok(None);
        };
        match attribute {
            Attribute::End => break,
            Attribute::Pair(name, value) => match attributes.iter_mut().find(|(n, _)| *n == name) {
                Some(entry) => entry.1 = value,
                None => attributes.push((name, value)),
            },
        }
        position = end;
    }
    let get = |name: &str| {
        attributes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    };
    // percentages are relative to the viewport, we can't resolve those
    let attribute = |name: &str| get(name).filter(|v| !v.is_empty() && !v.contains('%'));
    let is_positive = |v: f64| v.is_finite() && v > 0.0;
    let width_text = attribute("width");
    let height_text = attribute("height");
    let width = js_parse_float(width_text.as_deref().unwrap_or(""));
    let height = js_parse_float(height_text.as_deref().unwrap_or(""));
    // Extract from direct values
    if width_text.is_some() && height_text.is_some() {
        return Ok(if is_positive(width) && is_positive(height) {
            of(width, height)
        } else {
            None
        });
    }
    // Extract from viewbox
    let view_box = get("viewBox")
        .or_else(|| get("viewbox"))
        .unwrap_or_default();
    let parts = split_svg_list(dart_trim(&view_box));
    if parts.len() < 4 {
        return Ok(None);
    }
    let box_width = js_parse_float(parts[2]);
    let box_height = js_parse_float(parts[3]);
    if !is_positive(box_width)
        || !is_positive(box_height)
        || svg_unit(parts[2]) != svg_unit(parts[3])
    {
        return Ok(None);
    }
    let ratio = box_width / box_height;
    if width_text.is_some() {
        return Ok(if is_positive(width) {
            of(width, width / ratio)
        } else {
            None
        });
    }
    if height_text.is_some() {
        return Ok(if is_positive(height) {
            of(height * ratio, height)
        } else {
            None
        });
    }
    Ok(of(box_width, box_height))
}

fn avif(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    // Only ordinary 32-bit box sizes and metadata preceding mdat are supported.
    let mut has_type = false;
    let mut position = 0usize;
    while position + 8 <= b.0.len() {
        let size = b.u32be(position)? as usize;
        let kind = b.name(position + 4)?;
        if size < 8 || &kind == b"mdat" {
            return Ok(None);
        }
        let (start, end) = (position + 8, position + size);
        if !has_type {
            if &kind != b"ftyp" || size < 16 || !size.is_multiple_of(4) {
                return Ok(None);
            }
            let mut brands = Vec::new();
            let mut i = start;
            while i < end {
                if i != start + 4 {
                    // The second is the version.
                    brands.push(b.name(i)?);
                }
                i += 4;
            }
            if !brands
                .iter()
                .any(|n| n == b"mif1" || n == b"msf1" || n == b"miaf")
            {
                return Ok(None);
            }
            has_type = true;
        } else if &kind == b"meta" && size > 8 {
            if size < 12 {
                return Ok(None);
            }
            let mut variants = Vec::new();
            return Ok(
                if meta(b, start + 4, end, "meta", &mut variants)? && !variants.is_empty() {
                    Some(largest(&variants))
                } else {
                    None
                },
            );
        }
        position = end;
    }
    Ok(None)
}

fn meta(
    b: &Bytes<'_>,
    start: usize,
    end: usize,
    parent: &str,
    variants: &mut Vec<(f64, f64)>,
) -> Result<bool, OutOfRange> {
    let mut position = start;
    while position < end {
        if position + 8 > end {
            return Ok(false);
        }
        let size = b.u32be(position)? as usize;
        if size < 8 || position + size > end {
            return Ok(false);
        }
        let name = b.name(position + 4)?;
        let box_name = format!("{parent}/{}", String::from_utf8_lossy(&name));
        let (box_start, box_end) = (position + 8, position + size);
        if box_name == "meta/iprp" || box_name == "iprp/ipco" {
            if !meta(b, box_start, box_end, &box_name[5..], variants)? {
                return Ok(false);
            }
        } else if box_name == "ipco/ispe" {
            if variants.len() >= 100 || box_start + 12 > box_end {
                return Ok(false);
            }
            variants.push((
                f64::from(b.u32be(box_start + 4)?),
                f64::from(b.u32be(box_start + 8)?),
            ));
        }
        position = box_end;
    }
    Ok(true)
}

/// Choose the image with the largest single dimension.
fn largest(variants: &[(f64, f64)]) -> (f64, f64) {
    let widest = variants
        .iter()
        .copied()
        .reduce(|a, b| {
            if a.0 > b.0 || (a.0 == b.0 && a.1 > b.1) {
                a
            } else {
                b
            }
        })
        .unwrap_or((0.0, 0.0));
    let highest = variants
        .iter()
        .copied()
        .reduce(|a, b| {
            if a.1 > b.1 || (a.1 == b.1 && a.0 > b.0) {
                a
            } else {
                b
            }
        })
        .unwrap_or((0.0, 0.0));
    if widest.0 > highest.1 || (widest.0 == highest.1 && widest.1 > highest.0) {
        widest
    } else {
        highest
    }
}

fn bmp(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    if b.0.len() < 26 || !b.has(0, b"BM") {
        return Ok(None);
    }
    let header_size = b.u32le(14)?;
    if header_size < 12 {
        return Ok(None);
    }
    Ok(if header_size == 12 {
        let w = i16::from_le_bytes(b.take::<2>(18)?);
        let h = i16::from_le_bytes(b.take::<2>(20)?);
        of(f64::from(w), f64::from(h).abs())
    } else {
        // Height can be negative to indicate a top-down bitmap
        let w = i32::from_le_bytes(b.take::<4>(18)?);
        let h = i32::from_le_bytes(b.take::<4>(22)?);
        of(f64::from(w), f64::from(h).abs())
    })
}

fn gif(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    if b.has(0, b"GIF87a") || b.has(0, b"GIF89a") {
        return Ok(of(f64::from(b.u16le(6)?), f64::from(b.u16le(8)?)));
    }
    Ok(None)
}

fn ico(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    if b.0.len() < 6 || b.u16be(0)? != 0 || b.u16le(2)? != 1 {
        return Ok(None);
    }
    let entries = b.u16le(4)? as usize;
    if entries == 0 {
        return Ok(None);
    }
    let (mut width, mut height) = (0u32, 0u32);
    for i in 0..entries {
        let offset = 6 + i * 16;
        if offset + 16 > b.0.len() {
            return Err(OutOfRange);
        }
        let w = if b.u8(offset)? == 0 {
            256
        } else {
            u32::from(b.u8(offset)?)
        };
        let h = if b.u8(offset + 1)? == 0 {
            256
        } else {
            u32::from(b.u8(offset + 1)?)
        };
        if w > width || h > height {
            (width, height) = (w, h);
        }
    }
    Ok(of(f64::from(width), f64::from(height)))
}

fn jpeg(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    let d = b.0;
    if d.len() < 3 || d[0] != 0xFF || d[1] != 0xD8 || d[2] != 0xFF {
        return Ok(None);
    }
    let mut position = 3usize;
    loop {
        while b.u8(position)? == 0xFF {
            position += 1; // Marker padding.
        }
        let code = b.u8(position)?;
        position += 1;
        if code == 0xD9 || code == 0xDA {
            return Ok(None);
        }
        // Standalone markers have no length or payload.
        if !(0xD0..=0xD8).contains(&code) && code != 0x01 {
            if !(0xC0..=0xFE).contains(&code) {
                return Ok(None);
            }
            let length = i64::from(b.u16be(position)?) - 2;
            position += 2;
            if length < 0 {
                return Ok(None);
            }
            if length >= 5 && code <= 0xCF && code != 0xC4 && code != 0xC8 && code != 0xCC {
                return Ok(of(
                    f64::from(b.u16be(position + 3)?),
                    f64::from(b.u16be(position + 1)?),
                ));
            }
            position += length as usize;
        }
        // Tolerate extra bytes between segments.
        loop {
            let c = b.u8(position)?;
            position += 1;
            if c == 0xFF {
                break;
            }
        }
    }
}

fn png(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    if b.has(0, b"\x89PNG\r\n\x1a\n") && b.has(12, b"IHDR") {
        return Ok(of(f64::from(b.u32be(16)?), f64::from(b.u32be(20)?)));
    }
    Ok(None)
}

fn psd(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    if b.has(0, b"8BPS\x00\x01") {
        return Ok(of(f64::from(b.u32be(18)?), f64::from(b.u32be(14)?)));
    }
    Ok(None)
}

fn tiff(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    let is_little = b.has(0, b"II*\x00");
    if !is_little && !b.has(0, b"MM\x00*") {
        return Ok(None);
    }
    let u16_at = |i: usize| if is_little { b.u16le(i) } else { b.u16be(i) };
    let u32_at = |i: usize| if is_little { b.u32le(i) } else { b.u32be(i) };
    let offset = u32_at(4)? as usize;
    if offset < 8 {
        return Ok(None);
    }
    let value = |entry: usize| -> Result<u32, OutOfRange> {
        let kind = u16_at(entry + 2)?;
        if u32_at(entry + 4)? != 1 || (kind != 3 && kind != 4) {
            return Ok(0);
        }
        if kind == 3 {
            u16_at(entry + 8)
        } else {
            u32_at(entry + 8)
        }
    };
    let (mut width, mut height) = (0u32, 0u32);
    let entries = u16_at(offset)? as usize;
    for i in 0..entries {
        let entry = offset + 2 + i * 12;
        if entry + 12 > b.0.len() {
            return Err(OutOfRange);
        }
        match u16_at(entry)? {
            256 => width = value(entry)?,
            257 => height = value(entry)?,
            _ => {}
        }
    }
    Ok(if width == 0 || height == 0 {
        None
    } else {
        of(f64::from(width), f64::from(height))
    })
}

fn webp(b: &Bytes<'_>) -> Result<Size, OutOfRange> {
    if !b.has(0, b"RIFF") || !b.has(8, b"WEBP") {
        return Ok(None);
    }
    let end = b.u32le(4)? as usize + 8;
    let mut position = 12usize;
    loop {
        // Skip zero padding between RIFF chunks.
        while position + 8 < end && b.u8(position)? == 0 {
            position += 1;
        }
        if position + 8 >= end {
            return Ok(None);
        }
        let kind = b.name(position)?;
        let length = b.u32le(position + 4)? as usize;
        position += 8;
        if &kind == b"VP8 " && length >= 10 {
            if b.u8(position + 3)? == 0x9D
                && b.u8(position + 4)? == 0x01
                && b.u8(position + 5)? == 0x2A
            {
                return Ok(of(
                    f64::from(b.u16le(position + 6)? & 0x3FFF),
                    f64::from(b.u16le(position + 8)? & 0x3FFF),
                ));
            }
        } else if &kind == b"VP8L" && length >= 5 {
            if b.u8(position)? == 0x2F {
                let bits = b.u32le(position + 1)?;
                return Ok(of(
                    f64::from((bits & 0x3FFF) + 1),
                    f64::from(((bits >> 14) & 0x3FFF) + 1),
                ));
            }
        } else if &kind == b"VP8X" && length >= 10 {
            let uint24 = |o: usize| -> Result<u32, OutOfRange> {
                Ok(u32::from(b.u8(o)?)
                    | u32::from(b.u8(o + 1)?) << 8
                    | u32::from(b.u8(o + 2)?) << 16)
            };
            return Ok(of(
                f64::from(uint24(position + 4)? + 1),
                f64::from(uint24(position + 7)? + 1),
            ));
        }
        position += length;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_formats_are_read() {
        let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
        png.extend_from_slice(&[0, 0, 0, 10, 0, 0, 0, 20]);
        assert_eq!(read_image_size(&png).ok().flatten(), Some((10.0, 20.0)));
        let gif = b"GIF89a\x05\x00\x07\x00";
        assert_eq!(read_image_size(gif).ok().flatten(), Some((5.0, 7.0)));
        assert_eq!(
            read_image_size(b"  <svg width='1' height=\"2\">")
                .ok()
                .flatten(),
            Some((1.0, 2.0))
        );
        assert_eq!(
            read_image_size(b"<?xml version='1.0'?><!DOCTYPE svg [<!ENTITY a 'b'>]><x:svg viewBox='0 0 10 5' width='20'/>")
                .ok()
                .flatten(),
            Some((20.0, 10.0))
        );
        assert_eq!(read_image_size(b"nothing").ok().flatten(), None);
    }
}
