//! A JSON reader that keeps what `jsonDecode` of Dart keeps and `serde_json`
//! loses: the order of the keys of an object (a repeated key stays where it
//! first was, with the last value), numbers out of the range of a double
//! (infinity) and whether a number was written as an integer.

/// A JSON value, with only what the statistics of browserslist read.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Json {
    Null,
    Number(Number),
    Object(Vec<(Key, Json)>),
    /// A string, a boolean or an array.
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Number {
    pub value: f64,
    /// Written without a fraction or an exponent: an `int` of Dart.
    pub integer: bool,
    /// An integer beyond 2^53, which the double does not hold exactly.
    pub huge: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Key {
    pub text: String,
    /// Has a `\u` escape of half a surrogate pair, which `text` cannot hold
    /// (it has U+FFFD instead).
    pub lone_surrogate: bool,
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(entries) => entries.iter().find(|(k, _)| k.text == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// The value of `text`, or `None` where `jsonDecode` throws.
pub(super) fn parse(text: &str) -> Option<Json> {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    let value = reader.value()?;
    reader.space();
    (reader.at == reader.bytes.len()).then_some(value)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        self.at += usize::from(found);
        found
    }

    fn word(&mut self, word: &[u8]) -> Option<()> {
        let found = self.bytes[self.at..].starts_with(word);
        self.at += word.len();
        found.then_some(())
    }

    fn value(&mut self) -> Option<Json> {
        self.space();
        match self.peek()? {
            b'{' => self.object(),
            b'[' => {
                self.at += 1;
                self.space();
                if !self.eat(b']') {
                    loop {
                        self.value()?;
                        self.space();
                        if self.eat(b']') {
                            break;
                        }
                        self.eat(b',').then_some(())?;
                    }
                }
                Some(Json::Other)
            }
            b'"' => self.string().map(|_| Json::Other),
            b't' => self.word(b"true").map(|()| Json::Other),
            b'f' => self.word(b"false").map(|()| Json::Other),
            b'n' => self.word(b"null").map(|()| Json::Null),
            _ => self.number().map(Json::Number),
        }
    }

    fn object(&mut self) -> Option<Json> {
        self.at += 1;
        let mut entries: Vec<(Key, Json)> = Vec::new();
        self.space();
        if self.eat(b'}') {
            return Some(Json::Object(entries));
        }
        loop {
            self.space();
            if self.peek() != Some(b'"') {
                return None;
            }
            let key = self.string()?;
            self.space();
            self.eat(b':').then_some(())?;
            let value = self.value()?;
            // A map of Dart: the key keeps its place and takes the last value.
            match entries.iter_mut().find(|(k, _)| k.text == key.text) {
                Some((k, v)) => {
                    k.lone_surrogate |= key.lone_surrogate;
                    *v = value;
                }
                None => entries.push((key, value)),
            }
            self.space();
            if self.eat(b'}') {
                return Some(Json::Object(entries));
            }
            self.eat(b',').then_some(())?;
        }
    }

    fn string(&mut self) -> Option<Key> {
        self.at += 1;
        let mut text = String::new();
        let mut lone_surrogate = false;
        loop {
            let start = self.at;
            while let Some(byte) = self.peek() {
                if byte == b'"' || byte == b'\\' || byte < 0x20 {
                    break;
                }
                self.at += 1;
            }
            // The input is a `str` and the stops are ASCII: always on a boundary.
            text.push_str(std::str::from_utf8(&self.bytes[start..self.at]).ok()?);
            match self.peek()? {
                b'"' => {
                    self.at += 1;
                    return Some(Key {
                        text,
                        lone_surrogate,
                    });
                }
                b'\\' => {
                    self.at += 1;
                    let escaped = self.peek()?;
                    self.at += 1;
                    match escaped {
                        b'"' => text.push('"'),
                        b'\\' => text.push('\\'),
                        b'/' => text.push('/'),
                        b'b' => text.push('\u{8}'),
                        b'f' => text.push('\u{c}'),
                        b'n' => text.push('\n'),
                        b'r' => text.push('\r'),
                        b't' => text.push('\t'),
                        b'u' => {
                            let unit = self.hex()?;
                            if (0xD800..0xDC00).contains(&unit)
                                && self.bytes[self.at..].starts_with(b"\\u")
                            {
                                let back = self.at;
                                self.at += 2;
                                let low = self.hex()?;
                                if (0xDC00..0xE000).contains(&low) {
                                    let c = 0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00);
                                    text.push(char::from_u32(c)?);
                                    continue;
                                }
                                self.at = back;
                            }
                            match char::from_u32(unit) {
                                Some(c) => text.push(c),
                                None => {
                                    lone_surrogate = true;
                                    text.push('\u{FFFD}');
                                }
                            }
                        }
                        _ => return None,
                    }
                }
                // A control character.
                _ => return None,
            }
        }
    }

    fn hex(&mut self) -> Option<u32> {
        let digits = self.bytes.get(self.at..self.at + 4)?;
        let mut unit = 0;
        for &d in digits {
            unit = unit * 16 + char::from(d).to_digit(16)?;
        }
        self.at += 4;
        Some(unit)
    }

    fn number(&mut self) -> Option<Number> {
        let start = self.at;
        self.eat(b'-');
        let digits = |r: &mut Self| {
            let from = r.at;
            while r.peek().is_some_and(|b| b.is_ascii_digit()) {
                r.at += 1;
            }
            r.at - from
        };
        match digits(self) {
            0 => return None,
            n if n > 1 && self.bytes[self.at - n] == b'0' => return None,
            _ => {}
        }
        let mut integer = true;
        if self.eat(b'.') {
            integer = false;
            (digits(self) > 0).then_some(())?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            integer = false;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            (digits(self) > 0).then_some(())?;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
        // Correctly rounded, and infinity out of range, like `double.parse`.
        // An `int` has no negative zero.
        let value: f64 = text.parse().ok()?;
        let value = if integer && value == 0.0 { 0.0 } else { value };
        let digits = text.trim_start_matches('-');
        let huge = integer && digits.parse::<u128>().map_or(true, |d| d > 1 << 53);
        Some(Number {
            value,
            integer,
            huge,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(value: f64, integer: bool) -> Json {
        Json::Number(Number {
            value,
            integer,
            huge: false,
        })
    }

    fn keys(json: &Json) -> Vec<&str> {
        match json {
            Json::Object(entries) => entries.iter().map(|(k, _)| k.text.as_str()).collect(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn keys_keep_the_order_of_the_file() {
        let json = parse(r#"{"b": 1, "10": 2, "a": 3, "2": 4, "b": 5}"#).unwrap();
        assert_eq!(keys(&json), ["b", "10", "a", "2"]);
        assert_eq!(json.get("b"), Some(&number(5.0, true)));
    }

    #[test]
    fn numbers_are_read_like_dart() {
        assert_eq!(parse("1e400"), Some(number(f64::INFINITY, false)));
        assert_eq!(parse("-0"), Some(number(0.0, true)));
        assert_eq!(parse(" 2.5E-1 "), Some(number(0.25, false)));
        assert_eq!(parse("0.1"), Some(number(0.1, false)));
        assert_eq!(
            parse("9007199254740992"),
            Some(number(9007199254740992.0, true))
        );
        let huge = Number {
            value: 9007199254740992.0,
            integer: true,
            huge: true,
        };
        assert_eq!(
            parse("-9007199254740993"),
            Some(Json::Number(Number {
                value: -huge.value,
                ..huge
            }))
        );
        for bad in ["01", "1.", ".5", "+1", "-", "1e", "NaN", "1 2", ""] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn strings_and_the_other_values() {
        let json = parse(r#"{"a\u00e9\ud83d\ude00\n": [1, {"x": true}], "\ud800": null}"#).unwrap();
        let Json::Object(entries) = &json else {
            panic!()
        };
        assert_eq!(entries[0].0.text, "a\u{e9}\u{1F600}\n");
        assert_eq!(entries[0].1, Json::Other);
        assert!(entries[1].0.lone_surrogate);
        assert_eq!(entries[1].1, Json::Null);
        for bad in [
            "\"a\u{1}\"",
            r#""\x""#,
            "[1,]",
            "{\"a\" 1}",
            "{1: 2}",
            "tru",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
