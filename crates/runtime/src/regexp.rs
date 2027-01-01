// Native runtime: the regular expression engine of `RegExp` (the VM's irregexp,
// `runtime/vm/regexp*.cc`, plays this role there). ECMAScript semantics
// (ECMA-262 §22.2), which are those of Dart's `RegExp`, with Annex B in non-unicode
// mode, like irregexp: lone `]` and `{` are literals, an unknown escape is the
// character itself, `\0nn` is octal.
//
// The engine compiles the pattern to instructions and backtracks with a stack of
// its own, so that the length of the text is not limited by the thread's stack. It
// walks over the string's UTF-16 code units (the indices `dart:core` sees); in
// `unicode` mode a surrogate pair is read as one code point. What `\p{…}` and the
// comparison without case answer is measured on the VM (`regexp_tables.rs`).
//
// The counterpart for the browsers that refuse an expression is
// `crates/emit_js_production/src/regexp_engine.js`, with the same instructions.
//
// The overlay's `_RegExp` (`native_sdk/core/regexp_patch.dart`) compiles the
// pattern once (`DartForge_regexp_compile`) into a `_ProgramaDeRegExp` (cid 16,
// `RAW`+`ATTACHMENT`: the `Box<ProgramaRe>` released by the collector when the
// `_RegExp` dies, docs/NATIVO-ESPACO-UNIFICADO.md §4.3) and asks for each match
// (`DartForge_regexp_exec`); the positions of the last match are read through
// `DartForge_regexp_capture`.

/// A character class (`[...]`, `\d`, `.`).
#[derive(Clone, Debug)]
enum ReItem {
    Range(u32, u32),
    Digit(bool),
    Word(bool),
    Space(bool),
    /// The offset of the property in the data of the engine.
    Property(u32, bool),
}

#[derive(Clone, Debug)]
enum ReNode {
    Void,
    Char(u32),
    Any,
    Class(Vec<ReItem>, bool),
    Start,
    End,
    Boundary(bool),
    Group(Option<usize>, Box<ReNode>),
    Seq(Vec<ReNode>),
    Alt(Vec<ReNode>),
    Repeat {
        no: Box<ReNode>,
        min: u32,
        max: u32,
        greedy: bool,
        /// The captures inside the atom, `[of, until)`: cleared on each iteration.
        groups: (usize, usize),
    },
    Back(usize),
    NamedBack(String),
    /// `(?i-s:…)`: other modes inside.
    Modes(ReModes, Box<ReNode>),
    Peek {
        no: Box<ReNode>,
        positive: bool,
        behind: bool,
    },
}

/// The options that a part of a pattern may change.
#[derive(Clone, Copy, Debug)]
struct ReModes {
    multiline: bool,
    sensitive: bool,
    dot_all: bool,
}

/// What a single character has to be.
#[derive(Clone, Copy, Debug)]
enum ReTest {
    One(u32),
    /// Any but a line terminator.
    NotBreak,
    All,
    /// Index in `ReProgram::sets`.
    Set(usize),
}

/// A set of characters: sorted ranges, the end included, and a bit for each of
/// the first 128 characters.
#[derive(Debug)]
struct ReSet {
    ascii: u128,
    ranges: Vec<(u32, u32)>,
}

/// An instruction; addresses are indices in `ReProgram::ops`, `usize` operands
/// without a comment are registers.
#[derive(Clone, Debug)]
enum ReOp {
    /// One character, forward or backward.
    Read {
        test: ReTest,
        behind: bool,
    },
    /// The next instruction first, then the address.
    Split(usize),
    Jump(usize),
    /// The position in a register.
    Save(usize),
    /// −1 in the registers `[from, until)`.
    Clear(usize, usize),
    /// The counter of a repetition at zero.
    Zero(usize),
    /// Another iteration (the next instruction) or the exit.
    Loop {
        count: usize,
        min: u32,
        max: u32,
        greedy: bool,
        exit: usize,
    },
    /// The end of an iteration, which goes back to its `Loop`.
    Next {
        count: usize,
        begin: usize,
        min: u32,
        again: usize,
    },
    /// The start and the end of the text; with `lines`, those of a line too.
    Start {
        lines: bool,
    },
    End {
        lines: bool,
    },
    /// With `folded`, the two characters that fold into ASCII letters are of a word.
    Boundary {
        yes: bool,
        folded: bool,
    },
    /// The same characters as a group.
    Back {
        group: usize,
        behind: bool,
        sensitive: bool,
    },
    /// A positive assertion: the height of the stack and the position.
    Peek(usize, usize),
    PeekEnd(usize, usize),
    /// A negative assertion: the height, and where to go on if it does not match.
    Not(usize, usize),
    NotEnd(usize),
    /// A greedy repetition of one character.
    Star {
        test: ReTest,
        min: u32,
        max: u32,
        behind: bool,
    },
    Match,
}

/// The matcher over the units of a `_OneByteString` and of a `_TwoByteString`, and
/// the compiler that a copy to another isolate needs. A program carries them, so
/// that only `DartForge_regexp_compile` mentions them: an executable without
/// `RegExp` has neither the engine nor the Unicode data.
struct ReEngine {
    one_byte: fn(&ReProgram, &[u8], usize, bool, &mut ReScratch) -> bool,
    two_byte: fn(&ReProgram, &[u16], usize, bool, &mut ReScratch) -> bool,
    recompile: fn(&[u16], [bool; 4]) -> i64,
    unicode: &'static ReUnicode,
    /// The syntax of ES2025, which the VM has since Dart 3.14: modes for a part
    /// (`(?i:…)`), one name for groups that never match together, and any
    /// character in a name.
    es2025: bool,
}

/// The engine of the library of Dart 3.6.
static RE_ENGINE: ReEngine = ReEngine {
    one_byte: run_re,
    two_byte: run_re,
    recompile: re_from_pattern,
    unicode: &RE_UNICODE,
    es2025: false,
};

/// The engine of the library of Dart 3.14.
static RE_ENGINE_ES2025: ReEngine = ReEngine {
    one_byte: run_re,
    two_byte: run_re,
    recompile: re_from_pattern_es2025,
    unicode: &RE_UNICODE_ES2025,
    es2025: true,
};

/// A pattern without what needs a character that no `_OneByteString` has, as the
/// VM's `FilterOneByte`: a branch that ends in `\u0100` may take exponential time
/// before it fails.
enum ReNarrow {
    /// Nothing needs such a character.
    Same,
    Other(Box<ReProgram>),
    /// Every match needs one.
    Never,
}

/// A compiled pattern.
struct ReProgram {
    engine: &'static ReEngine,
    ops: Vec<ReOp>,
    sets: Vec<ReSet>,
    registers: usize,
    /// Every match starts at the start of the text (`^` without `multiLine`).
    anchored: bool,
    /// What to match in a `_OneByteString`, when it is not this same program.
    narrow: ReNarrow,
    /// What the first character of a match has to be, if it is known.
    first: Option<ReTest>,
    groups: usize,
    names: Vec<(String, usize)>,
    /// Those of the pattern; while it is compiled, those of the node.
    modes: ReModes,
    unicode: bool,
    /// The source pattern: copying between isolates recompiles at the destination (§2.12).
    source: Vec<u16>,
}

// ---------------------------------------------------------------------------
// Pattern parsing.

struct ReParser<'a> {
    s: &'a [u32],
    i: usize,
    unicode: bool,
    groups: usize,
    names: Vec<(String, usize)>,
    has_names: bool,
    /// The groups being read, with their names.
    open: Vec<(usize, Option<String>)>,
    engine: &'static ReEngine,
    modes: ReModes,
    /// The alternatives being read, `(disjunction, position in it)`, and those of
    /// each name of `names`.
    path: Vec<(usize, usize)>,
    paths: Vec<Vec<(usize, usize)>>,
    disjunctions: usize,
}

type ReResult<T> = Result<T, String>;

const RE_IDENTITY: &str = "Invalid identity escape in Unicode pattern";

impl<'a> ReParser<'a> {
    /// The message of an error: the VM of Dart 3.14 has other texts.
    fn error<T>(&self, old: &str, es2025: &str) -> ReResult<T> {
        Err(if self.engine.es2025 { es2025 } else { old }.into())
    }
    fn end(&self) -> bool {
        self.i >= self.s.len()
    }
    fn peek(&self) -> Option<u32> {
        self.s.get(self.i).copied()
    }
    fn peek_at(&self, k: usize) -> Option<u32> {
        self.s.get(self.i + k).copied()
    }
    fn e(&self, c: char) -> bool {
        self.peek() == Some(c as u32)
    }
    fn eat(&mut self, c: char) -> bool {
        if self.e(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn disjunction(&mut self) -> ReResult<ReNode> {
        self.path.push((self.disjunctions, 0));
        self.disjunctions += 1;
        let mut alts = vec![self.alternative()?];
        while self.eat('|') {
            if let Some(last) = self.path.last_mut() {
                last.1 += 1;
            }
            alts.push(self.alternative()?);
        }
        self.path.pop();
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            ReNode::Alt(alts)
        })
    }

    /// Whether `name` is already of a group that may match together with one here:
    /// two groups never do in different alternatives of one disjunction.
    fn duplicate(&self, name: &str) -> bool {
        self.names.iter().zip(&self.paths).any(|((n, _), path)| {
            let apart = path
                .iter()
                .zip(&self.path)
                .any(|(a, b)| a.0 == b.0 && a.1 != b.1);
            n == name && !(self.engine.es2025 && apart)
        })
    }

    /// The modes of `(?i-ms:`, from the first letter or the dash up to the `:`.
    fn group_modes(&mut self) -> ReResult<ReModes> {
        let mut modes = self.modes;
        let (mut on, mut seen) = (true, Vec::new());
        loop {
            let c = self.peek().and_then(char::from_u32);
            self.i += 1;
            match c {
                Some('-') if !on => return Err("Multiple dashes in flag group".into()),
                Some('-') => on = false,
                Some(c @ ('i' | 'm' | 's')) => {
                    if seen.contains(&c) {
                        return Err("Repeated flag in flag group".into());
                    }
                    seen.push(c);
                    match c {
                        'i' => modes.sensitive = !on,
                        'm' => modes.multiline = on,
                        _ => modes.dot_all = on,
                    }
                }
                Some(':') if !on && seen.is_empty() => return Err("Invalid flag group".into()),
                Some(':') => return Ok(modes),
                _ => return Err("Invalid group".into()),
            }
        }
    }

    fn alternative(&mut self) -> ReResult<ReNode> {
        let mut terms = Vec::new();
        while !self.end() && !self.e('|') && !self.e(')') {
            terms.push(self.term()?);
        }
        Ok(match terms.len() {
            0 => ReNode::Void,
            1 => terms.pop().unwrap(),
            _ => ReNode::Seq(terms),
        })
    }

    fn term(&mut self) -> ReResult<ReNode> {
        let groups_before = self.groups;
        let c = self.peek().unwrap();
        let atom = match char::from_u32(c).unwrap_or('\0') {
            '^' => {
                self.i += 1;
                return Ok(ReNode::Start);
            }
            '$' => {
                self.i += 1;
                return Ok(ReNode::End);
            }
            '\\' if self.peek_at(1) == Some('b' as u32) => {
                self.i += 2;
                return Ok(ReNode::Boundary(true));
            }
            '\\' if self.peek_at(1) == Some('B' as u32) => {
                self.i += 2;
                return Ok(ReNode::Boundary(false));
            }
            '(' if self.peek_at(1) == Some('?' as u32) => {
                let t = self.peek_at(2);
                let behind = t == Some('<' as u32)
                    && matches!(self.peek_at(3), Some(x) if x == '=' as u32 || x == '!' as u32);
                if t == Some('=' as u32) || t == Some('!' as u32) || behind {
                    let positive = if behind { self.peek_at(3) } else { t } == Some('=' as u32);
                    self.i += if behind { 4 } else { 3 };
                    let no = self.disjunction()?;
                    if !self.eat(')') {
                        return Err("Unterminated group".into());
                    }
                    let peeks = ReNode::Peek {
                        no: Box::new(no),
                        positive,
                        behind,
                    };
                    // Annex B: a lookahead may be quantified in non-unicode
                    // mode; a lookbehind may not.
                    if behind || self.unicode {
                        let quantified = self.quantifier(peeks, groups_before)?;
                        return if matches!(quantified, ReNode::Repeat { .. }) {
                            self.error("invalid quantifier.", "Invalid quantifier")
                        } else {
                            Ok(quantified)
                        };
                    }
                    peeks
                } else if t == Some(':' as u32) {
                    self.i += 3;
                    let no = self.disjunction()?;
                    if !self.eat(')') {
                        return Err("Unterminated group".into());
                    }
                    ReNode::Group(None, Box::new(no))
                } else if t == Some('<' as u32) {
                    self.i += 3;
                    let name = self.group_name()?;
                    if self.duplicate(&name) {
                        return Err("Duplicate capture group name".into());
                    }
                    self.groups += 1;
                    let idx = self.groups;
                    self.names.push((name.clone(), idx));
                    self.paths.push(self.path.clone());
                    self.open.push((idx, Some(name)));
                    let no = self.disjunction()?;
                    self.open.pop();
                    if !self.eat(')') {
                        return Err("Unterminated group".into());
                    }
                    ReNode::Group(Some(idx), Box::new(no))
                } else if self.engine.es2025
                    && t.and_then(char::from_u32)
                        .is_some_and(|c| "ims-".contains(c))
                {
                    self.i += 2;
                    let inside = self.group_modes()?;
                    let outside = std::mem::replace(&mut self.modes, inside);
                    let no = self.disjunction()?;
                    self.modes = outside;
                    if !self.eat(')') {
                        return Err("Unterminated group".into());
                    }
                    ReNode::Modes(inside, Box::new(no))
                } else {
                    return Err("Invalid group".into());
                }
            }
            '(' => {
                self.i += 1;
                self.groups += 1;
                let idx = self.groups;
                self.open.push((idx, None));
                let no = self.disjunction()?;
                self.open.pop();
                if !self.eat(')') {
                    return Err("Unterminated group".into());
                }
                ReNode::Group(Some(idx), Box::new(no))
            }
            '.' => {
                self.i += 1;
                ReNode::Any
            }
            '[' => {
                self.i += 1;
                self.class()?
            }
            '\\' => {
                self.i += 1;
                self.atom_escape()?
            }
            '*' | '+' | '?' => return Err("Nothing to repeat".into()),
            '{' => {
                if self.brace_quantifier_at(self.i).is_some() {
                    return Err("Nothing to repeat".into());
                }
                // Annex B: a `{` that does not start a quantifier is a literal.
                if self.unicode {
                    return Err("Lone quantifier brackets".into());
                }
                self.i += 1;
                ReNode::Char('{' as u32)
            }
            ')' => return Err("Unmatched ')'".into()),
            ']' | '}' if self.unicode => return Err("Lone quantifier brackets".into()),
            _ => {
                let cp = self.read_pattern_char();
                ReNode::Char(cp)
            }
        };
        self.quantifier(atom, groups_before)
    }

    /// A pattern character; in unicode mode, a surrogate pair.
    fn read_pattern_char(&mut self) -> u32 {
        self.read_char(self.unicode)
    }

    /// A unit; with `whole`, a surrogate pair is one character.
    fn read_char(&mut self, whole: bool) -> u32 {
        let c = self.s[self.i];
        self.i += 1;
        if whole
            && (0xD800..0xDC00).contains(&c)
            && let Some(b) = self.peek()
            && (0xDC00..0xE000).contains(&b)
        {
            self.i += 1;
            return 0x10000 + ((c - 0xD800) << 10) + (b - 0xDC00);
        }
        c
    }

    fn group_name(&mut self) -> ReResult<String> {
        const ERROR: &str = "Invalid capture group name";
        let mut name = String::new();
        loop {
            if self.end() {
                return Err(ERROR.into());
            }
            // In the VM 3.6.2, a pair and `\u{…}` are a character in unicode mode only.
            let whole = self.unicode || self.engine.es2025;
            let mut c = self.read_char(whole);
            if c == '>' as u32 {
                break;
            }
            if c == '\\' as u32 {
                if !self.eat('u') {
                    return Err(ERROR.into());
                }
                c = match self.unicode_escape(whole) {
                    Some(c) => c,
                    None => {
                        return self
                            .error("Invalid Unicode escape sequence", "Invalid Unicode escape");
                    }
                };
            }
            let ch = char::from_u32(c).ok_or(ERROR)?;
            let property = if name.is_empty() {
                "ID_Start"
            } else {
                "ID_Continue"
            };
            let ok = ch == '$'
                || ch == '_'
                || (!name.is_empty() && matches!(ch, '\u{200c}' | '\u{200d}'))
                || self
                    .engine
                    .unicode
                    .property(property)
                    .is_some_and(|p| self.engine.unicode.has(p, c));
            if !ok {
                return Err(ERROR.into());
            }
            name.push(ch);
        }
        if name.is_empty() {
            return Err(ERROR.into());
        }
        Ok(name)
    }

    /// `{n}`, `{n,}` or `{n,m}` from `i`: (min, max, index after).
    fn brace_quantifier_at(&self, mut i: usize) -> Option<(u32, u32, usize)> {
        if self.s.get(i) != Some(&('{' as u32)) {
            return None;
        }
        i += 1;
        let num = |i: &mut usize| -> Option<u32> {
            let begin = *i;
            let mut v: u64 = 0;
            while let Some(&c) = self.s.get(*i) {
                if !(('0' as u32)..=('9' as u32)).contains(&c) {
                    break;
                }
                v = (v * 10 + u64::from(c - '0' as u32)).min(u64::from(u32::MAX));
                *i += 1;
            }
            if *i == begin { None } else { Some(v as u32) }
        };
        let min = num(&mut i)?;
        let max = if self.s.get(i) == Some(&(',' as u32)) {
            i += 1;
            if self.s.get(i) == Some(&('}' as u32)) {
                u32::MAX
            } else {
                num(&mut i)?
            }
        } else {
            min
        };
        if self.s.get(i) != Some(&('}' as u32)) {
            return None;
        }
        Some((min, max, i + 1))
    }

    fn quantifier(&mut self, atom: ReNode, groups_before: usize) -> ReResult<ReNode> {
        let (min, max) = match self.peek().and_then(char::from_u32) {
            Some('*') => {
                self.i += 1;
                (0, u32::MAX)
            }
            Some('+') => {
                self.i += 1;
                (1, u32::MAX)
            }
            Some('?') => {
                self.i += 1;
                (0, 1)
            }
            Some('{') => match self.brace_quantifier_at(self.i) {
                Some((min, max, end)) => {
                    self.i = end;
                    if min > max {
                        return self.error(
                            "numbers out of order in {} quantifier.",
                            "numbers out of order in {} quantifier",
                        );
                    }
                    (min, max)
                }
                None if self.unicode => {
                    return self.error("Lone quantifier brackets", "Incomplete quantifier");
                }
                None => return Ok(atom),
            },
            _ => return Ok(atom),
        };
        if matches!(atom, ReNode::Start | ReNode::End | ReNode::Boundary(_)) {
            return Err("Nothing to repeat".into());
        }
        let greedy = !self.eat('?');
        Ok(ReNode::Repeat {
            no: Box::new(atom),
            min,
            max,
            greedy,
            groups: (groups_before + 1, self.groups + 1),
        })
    }

    /// The escape after `\` outside a class.
    fn atom_escape(&mut self) -> ReResult<ReNode> {
        let Some(c) = self.peek() else {
            return Err("\\ at end of pattern".into());
        };
        let ch = char::from_u32(c).unwrap_or('\0');
        if ('1'..='9').contains(&ch) {
            // Backreference: the whole number, if the pattern has that many
            // groups (checked at the end); otherwise, Annex B (octal or the
            // digit itself).
            let begin = self.i;
            let mut n: usize = 0;
            while let Some(d) = self
                .peek()
                .filter(|d| (('0' as u32)..=('9' as u32)).contains(d))
            {
                n = n
                    .saturating_mul(10)
                    .saturating_add((d - '0' as u32) as usize);
                self.i += 1;
            }
            if n <= self.total_groups() {
                // Inside its own group nothing has been captured yet.
                let inside = self.open.iter().any(|(i, _)| *i == n);
                return Ok(if inside {
                    ReNode::Void
                } else {
                    ReNode::Back(n)
                });
            }
            if self.unicode {
                return self.error(RE_IDENTITY, "Invalid escape");
            }
            self.i = begin;
            return Ok(ReNode::Char(self.octal_or_digit()));
        }
        if ch == 'k' && (self.unicode || self.has_names) {
            self.i += 1;
            if !self.eat('<') {
                return Err("Invalid named reference".into());
            }
            let name = self.group_name()?;
            let inside = self.open.iter().any(|(_, n)| n.as_deref() == Some(&name));
            return Ok(if inside {
                ReNode::Void
            } else {
                ReNode::NamedBack(name)
            });
        }
        if let Some(item) = self.common_class_escape()? {
            return Ok(ReNode::Class(vec![item], false));
        }
        let cp = self.char_escape(false)?;
        Ok(ReNode::Char(cp))
    }

    /// The total number of capture groups of the whole pattern (to decide whether
    /// `\n` is a reference).
    fn total_groups(&self) -> usize {
        let mut n = 0;
        let mut i = 0;
        let mut in_class = false;
        while i < self.s.len() {
            let c = self.s[i];
            if c == '\\' as u32 {
                i += 2;
                continue;
            }
            if in_class {
                if c == ']' as u32 {
                    in_class = false;
                }
            } else if c == '[' as u32 {
                in_class = true;
            } else if c == '(' as u32 {
                let next_ix = self.s.get(i + 1).copied();
                let after = self.s.get(i + 2).copied();
                let third = self.s.get(i + 3).copied();
                if next_ix != Some('?' as u32)
                    || (after == Some('<' as u32)
                        && third != Some('=' as u32)
                        && third != Some('!' as u32))
                {
                    n += 1;
                }
            }
            i += 1;
        }
        n
    }

    /// Annex B: `\0`–`\377` octal, or `\8`/`\9` as the digit.
    fn octal_or_digit(&mut self) -> u32 {
        let c = self.s[self.i];
        if c >= '8' as u32 {
            self.i += 1;
            return c;
        }
        let mut v = 0u32;
        let mut n = 0;
        while n < 3 {
            let Some(d) = self
                .peek()
                .filter(|d| (('0' as u32)..=('7' as u32)).contains(d))
            else {
                break;
            };
            let new = v * 8 + (d - '0' as u32);
            if new > 0o377 {
                break;
            }
            v = new;
            self.i += 1;
            n += 1;
        }
        v
    }

    /// `\d \D \w \W \s \S \p{..} \P{..}`, or `None` (consumes nothing).
    fn common_class_escape(&mut self) -> ReResult<Option<ReItem>> {
        let Some(c) = self.peek().and_then(char::from_u32) else {
            return Ok(None);
        };
        let item = match c {
            'd' => ReItem::Digit(true),
            'D' => ReItem::Digit(false),
            'w' => ReItem::Word(true),
            'W' => ReItem::Word(false),
            's' => ReItem::Space(true),
            'S' => ReItem::Space(false),
            'p' | 'P' if self.unicode => {
                self.i += 1;
                if !self.eat('{') {
                    return Err("Invalid property name".into());
                }
                let mut name = String::new();
                loop {
                    let Some(x) = self.peek().and_then(char::from_u32) else {
                        return Err("Invalid property name".into());
                    };
                    self.i += 1;
                    if x == '}' {
                        break;
                    }
                    name.push(x);
                }
                let prop = self
                    .engine
                    .unicode
                    .property(&name)
                    .ok_or("Invalid property name")?;
                return Ok(Some(ReItem::Property(prop, c == 'p')));
            }
            _ => return Ok(None),
        };
        self.i += 1;
        Ok(Some(item))
    }

    /// The character of an escape (`\n`, `\x41`, `\u{1F600}`, `\cA`, identity).
    fn char_escape(&mut self, in_class: bool) -> ReResult<u32> {
        let c = self.s[self.i];
        self.i += 1;
        let ch = char::from_u32(c).unwrap_or('\0');
        Ok(match ch {
            'n' => 0x0A,
            'r' => 0x0D,
            't' => 0x09,
            'v' => 0x0B,
            'f' => 0x0C,
            'b' if in_class => 0x08,
            '-' if in_class => '-' as u32,
            '0' if !self
                .peek()
                .is_some_and(|d| (('0' as u32)..=('9' as u32)).contains(&d)) =>
            {
                0
            }
            '8' | '9' if self.unicode => return self.error(RE_IDENTITY, "Invalid escape"),
            '0'..='7' if self.unicode => {
                return self.error(
                    if in_class {
                        "Invalid class escape"
                    } else {
                        "Invalid decimal escape"
                    },
                    "Invalid decimal escape",
                );
            }
            '0'..='7' => {
                self.i -= 1;
                self.octal_or_digit()
            }
            'c' => match self.peek() {
                Some(l)
                    if (('a' as u32)..=('z' as u32)).contains(&l)
                        || (('A' as u32)..=('Z' as u32)).contains(&l) =>
                {
                    self.i += 1;
                    l % 32
                }
                Some(l)
                    if in_class
                        && !self.unicode
                        && ((('0' as u32)..=('9' as u32)).contains(&l) || l == '_' as u32) =>
                {
                    self.i += 1;
                    l % 32
                }
                _ if self.unicode => {
                    return self.error(
                        if in_class {
                            "Invalid class escape"
                        } else {
                            RE_IDENTITY
                        },
                        "Invalid Unicode escape",
                    );
                }
                _ => {
                    // Annex B: `\c` without a letter is the backslash and the `c`.
                    self.i -= 1;
                    '\\' as u32
                }
            },
            'x' => match (
                self.peek().and_then(hex_re),
                self.peek_at(1).and_then(hex_re),
            ) {
                (Some(a), Some(b)) => {
                    self.i += 2;
                    a * 16 + b
                }
                _ if self.unicode => return self.error(RE_IDENTITY, "Invalid escape"),
                _ => 'x' as u32,
            },
            'u' => match self.unicode_escape(self.unicode) {
                Some(c) => c,
                None if self.unicode => return self.error(RE_IDENTITY, "Invalid Unicode escape"),
                None => 'u' as u32,
            },
            _ => {
                if self.unicode && !"^$\\.*+?()[]{}|/".contains(ch) {
                    return self.error(RE_IDENTITY, "Invalid escape");
                }
                // With a named group, `\k` is only a reference.
                if in_class && ch == 'k' && self.engine.es2025 && self.has_names {
                    return Err("Invalid escape".into());
                }
                self.i -= 1;
                self.read_pattern_char()
            }
        })
    }

    /// What follows `\u`: four digits, and with `full` also `{…}` and the two
    /// halves of a pair. `None` consumes nothing.
    fn unicode_escape(&mut self, full: bool) -> Option<u32> {
        let begin = self.i;
        if full && self.eat('{') {
            let mut v: u32 = 0;
            while let Some(h) = self.peek().and_then(hex_re) {
                v = v.saturating_mul(16).saturating_add(h);
                self.i += 1;
            }
            if self.i == begin + 1 || !self.eat('}') || v > 0x10FFFF {
                self.i = begin;
                return None;
            }
            return Some(v);
        }
        let four =
            |i: usize| (i..i + 4).try_fold(0, |v, k| Some(v * 16 + hex_re(*self.s.get(k)?)?));
        let v = four(begin)?;
        let mut end = begin + 4;
        let mut result = v;
        // In unicode mode, `\ud83d\ude00` is one code point.
        if full
            && (0xD800..0xDC00).contains(&v)
            && self.s.get(end) == Some(&('\\' as u32))
            && self.s.get(end + 1) == Some(&('u' as u32))
            && let Some(b) = four(end + 2).filter(|b| (0xDC00..0xE000).contains(b))
        {
            end += 6;
            result = 0x10000 + ((v - 0xD800) << 10) + (b - 0xDC00);
        }
        self.i = end;
        Some(result)
    }

    /// `[...]` (the `[` already consumed).
    fn class(&mut self) -> ReResult<ReNode> {
        let negated = self.eat('^');
        let mut items = Vec::new();
        loop {
            let Some(c) = self.peek() else {
                return Err("Unterminated character class".into());
            };
            if c == ']' as u32 {
                self.i += 1;
                break;
            }
            let a = self.class_atom()?;
            if self.e('-') && self.peek_at(1).is_some_and(|x| x != ']' as u32) {
                self.i += 1;
                let b = self.class_atom()?;
                match (a, b) {
                    (Ok(x), Ok(y)) => {
                        if x > y {
                            return Err("Range out of order in character class".into());
                        }
                        items.push(ReItem::Range(x, y));
                    }
                    (a, b) => {
                        if self.unicode {
                            return Err("Invalid character class".into());
                        }
                        // Annex B: `[\d-z]` is `\d`, `-` and `z`.
                        for x in [a, Ok('-' as u32), b] {
                            match x {
                                Ok(c) => items.push(ReItem::Range(c, c)),
                                Err(item) => items.push(item),
                            }
                        }
                    }
                }
            } else {
                match a {
                    Ok(c) => items.push(ReItem::Range(c, c)),
                    Err(item) => items.push(item),
                }
            }
        }
        Ok(ReNode::Class(items, negated))
    }

    /// A class atom: a character (`Ok`) or a class (`Err`).
    fn class_atom(&mut self) -> ReResult<Result<u32, ReItem>> {
        if self.eat('\\') {
            if self.end() {
                return Err("\\ at end of pattern".into());
            }
            let item = self
                .common_class_escape()
                .map_err(|_| "Invalid property name in character class")?;
            if let Some(item) = item {
                return Ok(Err(item));
            }
            return Ok(Ok(self.char_escape(true)?));
        }
        Ok(Ok(self.read_pattern_char()))
    }
}

fn hex_re(c: u32) -> Option<u32> {
    char::from_u32(c)?.to_digit(16)
}

/// Resolves `\k<name>` and checks the references.
fn resolve_re_names(no: &mut ReNode, names: &[(String, usize)]) -> ReResult<()> {
    match no {
        ReNode::NamedBack(n) => {
            let mut groups: Vec<ReNode> = names
                .iter()
                .filter(|(x, _)| x == n)
                .map(|(_, i)| ReNode::Back(*i))
                .collect();
            // Groups of one name never match together, and the reference to one
            // that did not match is empty: one after the other.
            *no = match groups.len() {
                0 => return Err("Invalid named capture referenced".into()),
                1 => groups.remove(0),
                _ => ReNode::Group(None, Box::new(ReNode::Seq(groups))),
            };
        }
        ReNode::Modes(_, f)
        | ReNode::Group(_, f)
        | ReNode::Repeat { no: f, .. }
        | ReNode::Peek { no: f, .. } => resolve_re_names(f, names)?,
        ReNode::Seq(v) | ReNode::Alt(v) => {
            for f in v {
                resolve_re_names(f, names)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn compile_re(
    pattern: &[u16],
    modes: ReModes,
    unicode: bool,
    engine: &'static ReEngine,
) -> ReResult<ReProgram> {
    let s: Vec<u32> = pattern.iter().map(|&u| u32::from(u)).collect();
    let has_names = {
        let mut i = 0;
        let mut found = false;
        // In a character class, `(?<` is three characters.
        let mut in_class = false;
        while i + 2 < s.len() {
            if s[i] == '\\' as u32 {
                i += 2;
                continue;
            }
            if in_class {
                in_class = s[i] != ']' as u32;
                i += 1;
                continue;
            }
            in_class = s[i] == '[' as u32;
            if s[i] == '(' as u32
                && s[i + 1] == '?' as u32
                && s[i + 2] == '<' as u32
                && s.get(i + 3)
                    .is_some_and(|&c| c != '=' as u32 && c != '!' as u32)
            {
                found = true;
                break;
            }
            i += 1;
        }
        found
    };
    let mut a = ReParser {
        s: &s,
        i: 0,
        unicode,
        groups: 0,
        names: Vec::new(),
        has_names,
        open: Vec::new(),
        engine,
        modes,
        path: Vec::new(),
        paths: Vec::new(),
        disjunctions: 0,
    };
    let mut root = a.disjunction()?;
    if !a.end() {
        return Err(if a.e(')') {
            "Unmatched ')'".into()
        } else {
            "Unexpected character".into()
        });
    }
    let names = std::mem::take(&mut a.names);
    resolve_re_names(&mut root, &names)?;
    let program = |names, source| ReProgram {
        engine,
        ops: Vec::new(),
        sets: Vec::new(),
        registers: 2 * (a.groups + 1),
        anchored: false,
        narrow: ReNarrow::Same,
        first: None,
        groups: a.groups,
        names,
        modes,
        unicode,
        source,
    };
    let mut p = program(names, pattern.to_vec());
    if p.has_wide(&root) {
        p.narrow = match p.narrowed(&root) {
            None => ReNarrow::Never,
            Some(root) => {
                let mut q = program(Vec::new(), Vec::new());
                q.assemble(&root);
                ReNarrow::Other(Box::new(q))
            }
        };
    }
    p.assemble(&root);
    Ok(p)
}

// ---------------------------------------------------------------------------
// Unicode data.

/// The Unicode data of an engine (`regexp_tables.rs`): that of the ICU of its VM.
struct ReUnicode {
    categories: &'static [(&'static str, u32)],
    binary: &'static [(&'static str, u32)],
    scripts: &'static [(&'static str, u32)],
    script_extensions: &'static [(&'static str, u32)],
    data: &'static [u8],
    /// Where the classes of characters equal without case are in `data`: without
    /// and with `unicode`.
    case: [usize; 2],
    cases: [std::sync::OnceLock<ReCase>; 2],
}

static RE_UNICODE: ReUnicode = ReUnicode {
    categories: REGEXP_CATEGORIES,
    binary: REGEXP_BINARY,
    scripts: REGEXP_SCRIPTS,
    script_extensions: REGEXP_SCRIPT_EXTENSIONS,
    data: REGEXP_DATA,
    case: [REGEXP_CASE_UTF16, REGEXP_CASE_UNICODE],
    cases: [const { std::sync::OnceLock::new() }; 2],
};

static RE_UNICODE_ES2025: ReUnicode = ReUnicode {
    categories: REGEXP_CATEGORIES_ES2025,
    binary: REGEXP_BINARY_ES2025,
    scripts: REGEXP_SCRIPTS_ES2025,
    script_extensions: REGEXP_SCRIPT_EXTENSIONS_ES2025,
    data: REGEXP_DATA_ES2025,
    case: [REGEXP_CASE_UTF16_ES2025, REGEXP_CASE_UNICODE_ES2025],
    cases: [const { std::sync::OnceLock::new() }; 2],
};

impl ReUnicode {
    /// The offset in `data` of the property that `\p{name}` names.
    fn property(&self, name: &str) -> Option<u32> {
        let find = |table: &[(&str, u32)], n: &str| {
            table
                .binary_search_by(|x| x.0.cmp(n))
                .ok()
                .map(|i| table[i].1)
        };
        match name.split_once('=') {
            Some(("General_Category" | "gc", v)) => find(self.categories, v),
            Some(("Script" | "sc", v)) => find(self.scripts, v),
            Some(("Script_Extensions" | "scx", v)) => find(self.script_extensions, v),
            Some(_) => None,
            None => find(self.categories, name).or_else(|| find(self.binary, name)),
        }
    }

    /// The numbers of `data` from `at`.
    fn numbers(&self, mut at: usize) -> impl FnMut() -> u32 {
        let data = self.data;
        move || {
            let (mut v, mut shift) = (0, 0);
            loop {
                let b = data[at];
                at += 1;
                v |= u32::from(b & 127) << shift;
                shift += 7;
                if b < 128 {
                    return v;
                }
            }
        }
    }

    /// The ranges of a property, the end included.
    fn ranges(&self, offset: u32) -> Vec<(u32, u32)> {
        let mut next = self.numbers(offset as usize);
        let n = next();
        let mut at = 0;
        (0..n)
            .map(|_| {
                let from = at + next();
                at = from + next();
                (from, at - 1)
            })
            .collect()
    }

    fn has(&self, offset: u32, c: u32) -> bool {
        self.ranges(offset)
            .iter()
            .any(|&(a, b)| (a..=b).contains(&c))
    }

    /// The classes of characters equal without case.
    fn case(&self, unicode: bool) -> &ReCase {
        self.cases[usize::from(unicode)].get_or_init(|| {
            let mut next = self.numbers(self.case[usize::from(unicode)]);
            let mut all = std::collections::BTreeMap::new();
            loop {
                let n = next();
                if n == 0 {
                    return ReCase(all);
                }
                let mut c = 0;
                let class: std::sync::Arc<[u32]> = (0..n)
                    .map(|_| {
                        c += next();
                        c
                    })
                    .collect();
                for x in class.iter() {
                    all.insert(*x, class.clone());
                }
            }
        })
    }
}

/// The classes of characters equal without case, by character.
struct ReCase(std::collections::BTreeMap<u32, std::sync::Arc<[u32]>>);

impl ReCase {
    fn equal(&self, a: u32, b: u32) -> bool {
        a == b || self.0.get(&a).is_some_and(|k| k.contains(&b))
    }
}

fn is_line_terminator(c: u32) -> bool {
    matches!(c, 0x0A | 0x0D | 0x2028 | 0x2029)
}

fn is_re_word(c: u32) -> bool {
    matches!(c, 0x30..=0x39 | 0x41..=0x5A | 0x61..=0x7A | 0x5F)
}

const RE_DIGIT: &[(u32, u32)] = &[(0x30, 0x39)];
const RE_WORD: &[(u32, u32)] = &[(0x30, 0x39), (0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)];
/// The two characters that fold into ASCII letters, with `unicode` and without
/// case.
const RE_WORD_FOLDED: &[(u32, u32)] = &[
    (0x30, 0x39),
    (0x41, 0x5A),
    (0x5F, 0x5F),
    (0x61, 0x7A),
    (0x17F, 0x17F),
    (0x212A, 0x212A),
];
const RE_SPACE: &[(u32, u32)] = &[
    (0x09, 0x0D),
    (0x20, 0x20),
    (0xA0, 0xA0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x2028, 0x2029),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    (0x3000, 0x3000),
    (0xFEFF, 0xFEFF),
];

/// The characters outside of sorted ranges.
fn re_complement(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut from = 0;
    for &(a, b) in ranges {
        if a > from {
            out.push((from, a - 1));
        }
        from = b + 1;
    }
    if from <= 0x10FFFF {
        out.push((from, 0x10FFFF));
    }
    out
}

impl ReSet {
    fn new(mut ranges: Vec<(u32, u32)>) -> ReSet {
        ranges.sort_unstable();
        let mut merged: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
        for (a, b) in ranges {
            match merged.last_mut() {
                Some(l) if a <= l.1 + 1 => l.1 = l.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        let ascii = (0..128)
            .filter(|c| merged.iter().any(|&(a, b)| a <= *c && *c <= b))
            .fold(0, |m, c| m | 1u128 << c);
        ReSet {
            ascii,
            ranges: merged,
        }
    }

    fn has(&self, c: u32) -> bool {
        if c < 128 {
            return self.ascii >> c & 1 == 1;
        }
        let i = self.ranges.partition_point(|r| r.1 < c);
        self.ranges.get(i).is_some_and(|r| r.0 <= c)
    }
}

// ---------------------------------------------------------------------------
// Compilation.

/// Whether every match of the node starts at the start of the text.
fn re_anchored(no: &ReNode, multiline: bool) -> bool {
    match no {
        ReNode::Start => !multiline,
        ReNode::Seq(v) => v.first().is_some_and(|f| re_anchored(f, multiline)),
        ReNode::Alt(v) => v.iter().all(|f| re_anchored(f, multiline)),
        ReNode::Modes(modes, f) => re_anchored(f, modes.multiline),
        ReNode::Group(_, f)
        | ReNode::Peek {
            no: f,
            positive: true,
            behind: false,
        } => re_anchored(f, multiline),
        ReNode::Repeat {
            no: f, min: 1.., ..
        } => re_anchored(f, multiline),
        _ => false,
    }
}

impl ReProgram {
    /// `f` with the modes of a part of the pattern.
    fn within<T>(&mut self, modes: ReModes, f: impl FnOnce(&mut Self) -> T) -> T {
        let outside = std::mem::replace(&mut self.modes, modes);
        let r = f(self);
        self.modes = outside;
        r
    }

    /// The set of a class: with `sensitive` off, also what is equal to one of its
    /// characters without case; the negation is of the result.
    fn set(&mut self, items: &[ReItem], negated: bool) -> ReTest {
        let word = if self.unicode && !self.modes.sensitive {
            RE_WORD_FOLDED
        } else {
            RE_WORD
        };
        let mut ranges = Vec::new();
        for item in items {
            let (set, yes) = match *item {
                ReItem::Range(a, b) => (vec![(a, b)], true),
                ReItem::Digit(p) => (RE_DIGIT.to_vec(), p),
                ReItem::Word(p) => (word.to_vec(), p),
                ReItem::Space(p) => (RE_SPACE.to_vec(), p),
                ReItem::Property(offset, p) => (self.engine.unicode.ranges(offset), p),
            };
            ranges.extend(if yes { set } else { re_complement(&set) });
        }
        let mut set = ReSet::new(ranges);
        if !self.modes.sensitive {
            let case = self.engine.unicode.case(self.unicode);
            let more: Vec<(u32, u32)> = set
                .ranges
                .iter()
                .flat_map(|&(a, b)| case.0.range(a..=b))
                .flat_map(|(_, class)| class.iter().map(|&x| (x, x)))
                .collect();
            set = ReSet::new(set.ranges.into_iter().chain(more).collect());
        }
        if negated {
            set = ReSet::new(re_complement(&set.ranges));
        }
        self.sets.push(set);
        ReTest::Set(self.sets.len() - 1)
    }

    /// The test of a node that is one character.
    fn test(&mut self, no: &ReNode) -> Option<ReTest> {
        Some(match no {
            ReNode::Char(c)
                if self.modes.sensitive
                    || !self.engine.unicode.case(self.unicode).0.contains_key(c) =>
            {
                ReTest::One(*c)
            }
            ReNode::Char(c) => self.set(&[ReItem::Range(*c, *c)], false),
            ReNode::Any if self.modes.dot_all => ReTest::All,
            ReNode::Any => ReTest::NotBreak,
            ReNode::Class(items, negated) => self.set(items, *negated),
            ReNode::Modes(modes, f) => return self.within(*modes, |p| p.test(f)),
            _ => return None,
        })
    }

    /// Whether the node is one character that no `_OneByteString` has.
    fn is_wide(&mut self, no: &ReNode) -> bool {
        match no {
            ReNode::Char(c) if self.modes.sensitive => return *c > 0xFF,
            ReNode::Char(_) => {}
            ReNode::Class(items, negated) => {
                // Most classes are decided without their set.
                let mut below = 0;
                for i in items {
                    match *i {
                        ReItem::Range(a, b) if a <= 0xFF => below += b.min(0xFF) - a + 1,
                        ReItem::Range(..) => {}
                        ReItem::Property(..) => below += 0x100,
                        _ if *negated => below += 0x100,
                        _ => return false,
                    }
                }
                if !*negated
                    && items
                        .iter()
                        .any(|i| matches!(i, ReItem::Range(a, _) if *a <= 0xFF))
                {
                    return false;
                }
                if *negated && self.modes.sensitive && below <= 0xFF {
                    return false;
                }
            }
            _ => return false,
        }
        let sets = self.sets.len();
        let wide = match self.test(no) {
            Some(ReTest::One(c)) => c > 0xFF,
            Some(ReTest::Set(i)) => self.sets[i].ranges.first().is_none_or(|r| r.0 > 0xFF),
            _ => false,
        };
        self.sets.truncate(sets);
        wide
    }

    fn has_wide(&mut self, no: &ReNode) -> bool {
        match no {
            ReNode::Seq(v) | ReNode::Alt(v) => v.iter().any(|f| self.has_wide(f)),
            ReNode::Group(_, f) | ReNode::Peek { no: f, .. } | ReNode::Repeat { no: f, .. } => {
                self.has_wide(f)
            }
            ReNode::Modes(modes, f) => self.within(*modes, |p| p.has_wide(f)),
            _ => self.is_wide(no),
        }
    }

    /// The node without the paths that need a character that no `_OneByteString`
    /// has; `None` when all of them do.
    fn narrowed(&mut self, no: &ReNode) -> Option<ReNode> {
        Some(match no {
            ReNode::Seq(v) => {
                ReNode::Seq(v.iter().map(|f| self.narrowed(f)).collect::<Option<_>>()?)
            }
            ReNode::Alt(v) => {
                let v: Vec<ReNode> = v.iter().filter_map(|f| self.narrowed(f)).collect();
                if v.is_empty() {
                    return None;
                }
                ReNode::Alt(v)
            }
            ReNode::Group(i, f) => ReNode::Group(*i, Box::new(self.narrowed(f)?)),
            ReNode::Modes(modes, f) => {
                ReNode::Modes(*modes, Box::new(self.within(*modes, |p| p.narrowed(f))?))
            }
            ReNode::Peek {
                no,
                positive,
                behind,
            } => match self.narrowed(no) {
                Some(f) => ReNode::Peek {
                    no: Box::new(f),
                    positive: *positive,
                    behind: *behind,
                },
                None if *positive => return None,
                None => ReNode::Void,
            },
            ReNode::Repeat {
                no,
                min,
                max,
                greedy,
                groups,
            } => match self.narrowed(no) {
                Some(f) => ReNode::Repeat {
                    no: Box::new(f),
                    min: *min,
                    max: *max,
                    greedy: *greedy,
                    groups: *groups,
                },
                None if *min > 0 => return None,
                None => ReNode::Void,
            },
            _ if self.is_wide(no) => return None,
            _ => no.clone(),
        })
    }

    /// The instructions of the whole pattern.
    fn assemble(&mut self, root: &ReNode) {
        self.anchored = re_anchored(root, self.modes.multiline);
        self.emit(root, false);
        self.ops.push(ReOp::Match);
        self.first = self.first_test();
    }

    /// What the first character of a match has to be, after the assertions at its
    /// start: without it a lookbehind would read the text back at each position.
    fn first_test(&self) -> Option<ReTest> {
        let mut at = 0;
        loop {
            at = match self.ops[at] {
                ReOp::Save(_) | ReOp::Start { .. } | ReOp::End { .. } | ReOp::Boundary { .. } => {
                    at + 1
                }
                ReOp::Peek(height, _) => {
                    at + 1
                        + self.ops[at..]
                            .iter()
                            .position(|o| matches!(o, ReOp::PeekEnd(h, _) if *h == height))?
                }
                ReOp::Not(_, after) => after,
                ReOp::Read { test, .. } | ReOp::Star { test, min: 1.., .. } => return Some(test),
                _ => return None,
            }
        }
    }

    /// A sequence. Side by side, assertions hold in any order: the ones that look
    /// at one place go before a lookaround, which may read the whole text.
    fn sequence<'n>(&mut self, nodes: impl Iterator<Item = &'n ReNode>, behind: bool) {
        let mut later: Vec<&ReNode> = Vec::new();
        for f in nodes {
            match f {
                ReNode::Peek { .. } => later.push(f),
                ReNode::Start | ReNode::End | ReNode::Boundary(_) => self.emit(f, behind),
                _ => {
                    later.drain(..).for_each(|f| self.emit(f, behind));
                    self.emit(f, behind);
                }
            }
        }
        later.into_iter().for_each(|f| self.emit(f, behind));
    }

    fn register(&mut self) -> usize {
        self.registers += 1;
        self.registers - 1
    }

    fn emit(&mut self, no: &ReNode, behind: bool) {
        match no {
            ReNode::Void | ReNode::NamedBack(_) => {}
            ReNode::Char(_) | ReNode::Any | ReNode::Class(..) => {
                if let Some(test) = self.test(no) {
                    self.ops.push(ReOp::Read { test, behind });
                }
            }
            ReNode::Start => self.ops.push(ReOp::Start {
                lines: self.modes.multiline,
            }),
            ReNode::End => self.ops.push(ReOp::End {
                lines: self.modes.multiline,
            }),
            ReNode::Boundary(yes) => {
                self.ops.push(ReOp::Boundary {
                    yes: *yes,
                    folded: self.unicode && !self.modes.sensitive,
                });
            }
            ReNode::Modes(modes, f) => self.within(*modes, |p| p.emit(f, behind)),
            ReNode::Group(None, f) => self.emit(f, behind),
            ReNode::Group(Some(i), f) => {
                self.ops.push(ReOp::Save(2 * i + usize::from(behind)));
                self.emit(f, behind);
                self.ops.push(ReOp::Save(2 * i + usize::from(!behind)));
            }
            // Backward (lookbehind), the sequence is matched from right to left.
            ReNode::Seq(v) if behind => self.sequence(v.iter().rev(), behind),
            ReNode::Seq(v) => self.sequence(v.iter(), behind),
            ReNode::Alt(v) => {
                let mut exits = Vec::new();
                for (k, f) in v.iter().enumerate() {
                    let split = self.ops.len();
                    let last = k + 1 == v.len();
                    if !last {
                        self.ops.push(ReOp::Split(0));
                    }
                    self.emit(f, behind);
                    if !last {
                        exits.push(self.ops.len());
                        self.ops.push(ReOp::Jump(0));
                        self.ops[split] = ReOp::Split(self.ops.len());
                    }
                }
                let end = self.ops.len();
                for e in exits {
                    self.ops[e] = ReOp::Jump(end);
                }
            }
            ReNode::Back(group) => {
                self.ops.push(ReOp::Back {
                    group: *group,
                    behind,
                    sensitive: self.modes.sensitive,
                });
            }
            ReNode::Peek {
                no,
                positive: true,
                behind,
            } => {
                let (height, pos) = (self.register(), self.register());
                self.ops.push(ReOp::Peek(height, pos));
                self.emit(no, *behind);
                self.ops.push(ReOp::PeekEnd(height, pos));
            }
            ReNode::Peek {
                no,
                positive: false,
                behind,
            } => {
                let height = self.register();
                let at = self.ops.len();
                self.ops.push(ReOp::Not(height, 0));
                self.emit(no, *behind);
                self.ops.push(ReOp::NotEnd(height));
                self.ops[at] = ReOp::Not(height, self.ops.len());
            }
            ReNode::Repeat { max: 0, .. } => {}
            ReNode::Repeat {
                no,
                min,
                max,
                greedy,
                groups,
            } => {
                if *greedy && let Some(test) = self.test(no) {
                    self.ops.push(ReOp::Star {
                        test,
                        min: *min,
                        max: *max,
                        behind,
                    });
                    return;
                }
                let (count, begin) = (self.register(), self.register());
                self.ops.push(ReOp::Zero(count));
                let again = self.ops.len();
                self.ops.push(ReOp::Match);
                self.ops.push(ReOp::Save(begin));
                if groups.0 < groups.1 {
                    self.ops.push(ReOp::Clear(2 * groups.0, 2 * groups.1));
                }
                self.emit(no, behind);
                self.ops.push(ReOp::Next {
                    count,
                    begin,
                    min: *min,
                    again,
                });
                self.ops[again] = ReOp::Loop {
                    count,
                    min: *min,
                    max: *max,
                    greedy: *greedy,
                    exit: self.ops.len(),
                };
            }
        }
    }

    fn accepts(&self, test: ReTest, c: u32) -> bool {
        match test {
            ReTest::One(x) => x == c,
            ReTest::NotBreak => !is_line_terminator(c),
            ReTest::All => true,
            ReTest::Set(i) => self.sets[i].has(c),
        }
    }
}

// ---------------------------------------------------------------------------
// Matching.

/// What to undo and where to go on.
enum ReBack {
    /// The old value of a register.
    Register(usize, i64),
    /// An address and a position; with a limit, one character less, up to it, is
    /// another choice.
    Choice {
        address: usize,
        pos: usize,
        limit: Option<usize>,
    },
}

struct ReMachine<'a, U> {
    s: &'a [U],
    p: &'a ReProgram,
    registers: Vec<i64>,
    stack: Vec<ReBack>,
}

impl<U: Copy + Into<u32>> ReMachine<'_, U> {
    fn unit(&self, pos: usize) -> u32 {
        self.s[pos].into()
    }

    /// Whether `pos` is in the middle of a surrogate pair that `unicode` reads
    /// whole. An assertion may hold there, as in the VM, but no character is read.
    fn inside_pair(&self, pos: usize) -> bool {
        self.p.unicode
            && pos > 0
            && pos < self.s.len()
            && (0xDC00..0xE000).contains(&self.unit(pos))
            && (0xD800..0xDC00).contains(&self.unit(pos - 1))
    }

    /// The character that starts at `pos` and where it ends.
    fn read(&self, pos: usize) -> Option<(u32, usize)> {
        let a: u32 = (*self.s.get(pos)?).into();
        if self.p.unicode && (0xD800..0xE000).contains(&a) {
            if self.inside_pair(pos) {
                return None;
            }
            if self.inside_pair(pos + 1) {
                let b = self.unit(pos + 1);
                return Some((0x10000 + ((a - 0xD800) << 10) + (b - 0xDC00), pos + 2));
            }
        }
        Some((a, pos + 1))
    }

    /// The character that ends at `pos` and where it starts.
    fn read_back(&self, pos: usize) -> Option<(u32, usize)> {
        if pos == 0 || self.inside_pair(pos) {
            return None;
        }
        let begin = self.previous(pos);
        self.read(begin).map(|(c, _)| (c, begin))
    }

    /// Where the character that ends at `pos` starts.
    fn previous(&self, pos: usize) -> usize {
        if self.inside_pair(pos - 1) {
            pos - 2
        } else {
            pos - 1
        }
    }

    /// The end of a repetition with one character less, from `pos` towards `limit`.
    fn shorter(&self, pos: usize, limit: usize) -> usize {
        if pos > limit {
            self.previous(pos)
        } else {
            self.read(pos).map_or(limit, |(_, end)| end)
        }
    }

    fn write(&mut self, register: usize, value: i64) {
        self.stack
            .push(ReBack::Register(register, self.registers[register]));
        self.registers[register] = value;
    }

    /// Goes back to the last choice: its address and position.
    fn back(&mut self) -> Option<(usize, usize)> {
        loop {
            match self.stack.pop()? {
                ReBack::Register(r, value) => self.registers[r] = value,
                ReBack::Choice {
                    address,
                    pos,
                    limit,
                } => {
                    if let Some(l) = limit
                        && pos != l
                    {
                        let pos = self.shorter(pos, l);
                        self.stack.push(ReBack::Choice {
                            address,
                            pos,
                            limit,
                        });
                    }
                    return Some((address, pos));
                }
            }
        }
    }

    fn in_word(&self, pos: usize, folded: bool) -> bool {
        self.s.get(pos).is_some_and(|&c| {
            let c = c.into();
            is_re_word(c) || (folded && matches!(c, 0x17F | 0x212A))
        })
    }

    /// The end of the reference to `group` from `pos`.
    fn reference(&self, group: usize, pos: usize, behind: bool, sensitive: bool) -> Option<usize> {
        if self.inside_pair(pos) {
            return None;
        }
        let (a, b) = (self.registers[2 * group], self.registers[2 * group + 1]);
        if a < 0 || b < 0 {
            return Some(pos);
        }
        let (mut a, b) = (a as usize, b as usize);
        let begin = if behind { pos.checked_sub(b - a)? } else { pos };
        let end = begin + (b - a);
        if end > self.s.len() || self.inside_pair(begin) {
            return None;
        }
        let mut i = begin;
        while a < b {
            let (x, next_a) = self.read(a)?;
            let (y, next_i) = self.read(i)?;
            if x != y && (sensitive || !self.p.engine.unicode.case(self.p.unicode).equal(x, y)) {
                return None;
            }
            (a, i) = (next_a, next_i);
        }
        (i == end).then_some(if behind { begin } else { end })
    }

    /// Leaves in the registers the positions of the match that `run` found.
    fn finish(&mut self, start: usize, end: usize) {
        self.registers.truncate(2 * (self.p.groups + 1));
        self.registers[0] = start as i64;
        self.registers[1] = end as i64;
        for g in self.registers.chunks_exact_mut(2) {
            if g[0] < 0 || g[1] < 0 {
                g.fill(-1);
            }
        }
    }

    /// Matches from `start`: the end, with the groups in the registers.
    fn run(&mut self, start: usize) -> Option<usize> {
        self.registers.fill(-1);
        self.stack.clear();
        let p = self.p;
        let (mut pc, mut pos) = (0, start);
        loop {
            let op = &p.ops[pc];
            pc += 1;
            let ok = match *op {
                ReOp::Read {
                    test,
                    behind: false,
                } => match self.read(pos) {
                    Some((c, end)) if p.accepts(test, c) => {
                        pos = end;
                        true
                    }
                    _ => false,
                },
                ReOp::Read { test, behind: true } => match self.read_back(pos) {
                    Some((c, begin)) if p.accepts(test, c) => {
                        pos = begin;
                        true
                    }
                    _ => false,
                },
                ReOp::Split(address) => {
                    self.stack.push(ReBack::Choice {
                        address,
                        pos,
                        limit: None,
                    });
                    true
                }
                ReOp::Jump(address) => {
                    pc = address;
                    true
                }
                ReOp::Save(r) => {
                    self.write(r, pos as i64);
                    true
                }
                ReOp::Clear(from, until) => {
                    for r in from..until {
                        if self.registers[r] >= 0 {
                            self.write(r, -1);
                        }
                    }
                    true
                }
                ReOp::Zero(r) => {
                    self.write(r, 0);
                    true
                }
                ReOp::Loop {
                    count,
                    min,
                    max,
                    greedy,
                    exit,
                } => {
                    let n = self.registers[count];
                    if n >= i64::from(max) && max != u32::MAX {
                        pc = exit;
                    } else if n >= i64::from(min) {
                        let (now, later) = if greedy { (pc, exit) } else { (exit, pc) };
                        self.stack.push(ReBack::Choice {
                            address: later,
                            pos,
                            limit: None,
                        });
                        pc = now;
                    }
                    true
                }
                ReOp::Next {
                    count,
                    begin,
                    min,
                    again,
                } => {
                    let (n, min) = (self.registers[count], i64::from(min));
                    let empty = self.registers[begin] == pos as i64;
                    // An empty iteration counts only towards the minimum, and a
                    // huge minimum is not worth counting.
                    self.write(
                        count,
                        if empty && min - n > 1000 {
                            min - 1000
                        } else {
                            n + 1
                        },
                    );
                    pc = again;
                    !empty || n < min
                }
                ReOp::Start { lines } => {
                    pos == 0 || (lines && is_line_terminator(self.unit(pos - 1)))
                }
                ReOp::End { lines } => {
                    pos == self.s.len() || (lines && is_line_terminator(self.unit(pos)))
                }
                ReOp::Boundary { yes, folded } => {
                    ((pos > 0 && self.in_word(pos - 1, folded)) != self.in_word(pos, folded)) == yes
                }
                ReOp::Back {
                    group,
                    behind,
                    sensitive,
                } => match self.reference(group, pos, behind, sensitive) {
                    Some(end) => {
                        pos = end;
                        true
                    }
                    None => false,
                },
                ReOp::Peek(height, at) => {
                    self.write(at, pos as i64);
                    self.write(height, 0);
                    self.registers[height] = self.stack.len() as i64;
                    true
                }
                ReOp::PeekEnd(height, at) => {
                    // The choices inside are gone; what they wrote is still undone.
                    let h = self.registers[height] as usize;
                    let mut keep = h;
                    for i in h..self.stack.len() {
                        if matches!(self.stack[i], ReBack::Register(..)) {
                            self.stack.swap(keep, i);
                            keep += 1;
                        }
                    }
                    self.stack.truncate(keep);
                    pos = self.registers[at] as usize;
                    true
                }
                ReOp::Not(height, address) => {
                    self.write(height, 0);
                    self.registers[height] = self.stack.len() as i64;
                    self.stack.push(ReBack::Choice {
                        address,
                        pos,
                        limit: None,
                    });
                    true
                }
                ReOp::NotEnd(height) => {
                    let h = self.registers[height] as usize;
                    while self.stack.len() > h {
                        if let Some(ReBack::Register(r, value)) = self.stack.pop() {
                            self.registers[r] = value;
                        }
                    }
                    false
                }
                ReOp::Star {
                    test,
                    min,
                    max,
                    behind,
                } => {
                    let mut limit = (min == 0).then_some(pos);
                    let mut n = 0;
                    while n < max || max == u32::MAX {
                        match if behind {
                            self.read_back(pos)
                        } else {
                            self.read(pos)
                        } {
                            Some((c, next)) if p.accepts(test, c) => pos = next,
                            _ => break,
                        }
                        n = n.saturating_add(1);
                        if n == min {
                            limit = Some(pos);
                        }
                    }
                    if let Some(l) = limit
                        && pos != l
                    {
                        self.stack.push(ReBack::Choice {
                            address: pc,
                            pos: self.shorter(pos, l),
                            limit,
                        });
                    }
                    limit.is_some()
                }
                ReOp::Match => return Some(pos),
            };
            if !ok {
                (pc, pos) = self.back()?;
            }
        }
    }
}

/// What a search writes on, kept from one to the next: a short search costs less
/// than the allocation of these two.
#[derive(Default)]
struct ReScratch {
    /// After a match, the positions `[start, end]` of each group (−1 when it did
    /// not participate).
    registers: Vec<i64>,
    stack: Vec<ReBack>,
}

/// Matches `p` in `s` from `start` (only there, if `sticky`). The positions stay
/// in the registers of `scratch`.
fn run_re<U: Copy + Into<u32>>(
    p: &ReProgram,
    s: &[U],
    start: usize,
    sticky: bool,
    scratch: &mut ReScratch,
) -> bool {
    let mut registers = std::mem::take(&mut scratch.registers);
    registers.resize(p.registers, -1);
    let mut m = ReMachine {
        s,
        p,
        registers,
        stack: std::mem::take(&mut scratch.stack),
    };
    let found = search(&mut m, start, sticky);
    if let Some((start, end)) = found {
        m.finish(start, end);
    }
    scratch.registers = m.registers;
    // The stack of a long text is not kept.
    if m.stack.capacity() <= 1 << 12 {
        scratch.stack = m.stack;
    }
    found.is_some()
}

fn search<U: Copy + Into<u32>>(
    m: &mut ReMachine<'_, U>,
    start: usize,
    sticky: bool,
) -> Option<(usize, usize)> {
    let p = m.p;
    // From the middle of a pair, first the pair is what comes next.
    if sticky && m.inside_pair(start) {
        // Then, as in the VM, the position itself: an assertion may hold there.
        if let Some(end) = m.run(start - 1) {
            return Some((start - 1, end));
        }
    }
    // A search from the middle of a pair begins at the pair, as in the VM.
    let start = start - usize::from(!sticky && m.inside_pair(start));
    for i in start..=m.s.len() {
        let possible = p
            .first
            .is_none_or(|t| m.read(i).is_some_and(|(c, _)| p.accepts(t, c)));
        if possible && let Some(end) = m.run(i) {
            return Some((i, end));
        }
        if sticky || p.anchored {
            break;
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Natives of the overlay's `_RegExp`.

thread_local! {
    /// The positions of the last match (read right after by Dart, on the same
    /// thread).
    static LAST_RE: std::cell::RefCell<ReScratch> =
        const { std::cell::RefCell::new(ReScratch { registers: Vec::new(), stack: Vec::new() }) };
    /// The message of the last failed compilation, read in the same way.
    static LAST_RE_ERROR: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Releases the program of a dead `_ProgramaDeRegExp` (called by the collector).
///
/// # Safety
/// `p` came from `Box::into_raw` of a `Box<ProgramaRe>` in [`new_re_program`]
/// and is released only once.
unsafe fn release_re_program(p: *mut u8) {
    // SAFETY: contract above.
    drop(unsafe { Box::from_raw(p.cast::<ReProgram>()) });
}

/// A `_ProgramaDeRegExp` with the program `p`.
fn new_re_program(p: ReProgram) -> i64 {
    HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        let h = heap.allocate(
            crate::layout::cid::REGEXP_PROGRAM,
            1,
            crate::layout::flags::RAW | crate::layout::flags::ATTACHMENT,
        );
        let bytes = std::mem::size_of::<ReProgram>() + 16 * p.source.len();
        let ptr = Box::into_raw(Box::new(p)).cast::<u8>();
        // SAFETY: `release_re_program` is the only release of `ptr`.
        unsafe { heap.attach(h, release_re_program, ptr, bytes) };
        h
    })
}

/// The program of the `_ProgramaDeRegExp` `h`, borrowed while `h` lives.
///
/// # Panics
/// If `h` is not a program (compiler bug).
fn re_program(heap: &Heap, h: i64) -> &ReProgram {
    assert!(
        crate::layout::is_object(h) && heap.class(h) == crate::layout::cid::REGEXP_PROGRAM,
        "compiler bug: RegExp program expected
handle {h}"
    );
    // SAFETY: the attachment of a live program is a `ReProgram`, released only
    // when the block dies (and the heap borrow prevents collection).
    unsafe { &*heap.attachment(h).cast::<ReProgram>() }
}

/// The pattern and the options `(multiline, case-sensitive, unicode, dot_all)` of
/// program `h`, and what recompiles them: copying between isolates recompiles at the
/// destination (§2.12).
fn re_program_pattern(heap: &Heap, h: i64) -> (Vec<u16>, [bool; 4], fn(&[u16], [bool; 4]) -> i64) {
    let p = re_program(heap, h);
    (
        p.source.clone(),
        [
            p.modes.multiline,
            p.modes.sensitive,
            p.unicode,
            p.modes.dot_all,
        ],
        p.engine.recompile,
    )
}

/// Recompiles on the current isolate a program copied from another (§2.12); the
/// pattern has already compiled once, so it does not fail.
fn re_from_pattern_with(source: &[u16], options: [bool; 4], engine: &'static ReEngine) -> i64 {
    let [multiline, sensitive, unicode, dot_all] = options;
    let p = compile_re(
        source,
        ReModes {
            multiline,
            sensitive,
            dot_all,
        },
        unicode,
        engine,
    );
    new_re_program(p.expect("RegExp pattern already compiled"))
}

fn re_from_pattern(source: &[u16], options: [bool; 4]) -> i64 {
    re_from_pattern_with(source, options, &RE_ENGINE)
}

fn re_from_pattern_es2025(source: &[u16], options: [bool; 4]) -> i64 {
    re_from_pattern_with(source, options, &RE_ENGINE_ES2025)
}

/// Matches `p` in `t` from `start` (only there, if `sticky`). The positions stay
/// in `LAST_RE`.
fn re_match(p: &ReProgram, t: crate::text::TextRef<'_>, start: usize, sticky: bool) -> bool {
    LAST_RE.with(|u| {
        let scratch = &mut *u.borrow_mut();
        match t {
            crate::text::TextRef::OneByte(s) => {
                let p = match &p.narrow {
                    ReNarrow::Never => return false,
                    ReNarrow::Other(q) => q,
                    ReNarrow::Same => p,
                };
                (p.engine.one_byte)(p, s, start, sticky, scratch)
            }
            crate::text::TextRef::TwoByte(s) => (p.engine.two_byte)(p, s, start, sticky, scratch),
        }
    })
}

/// The start and the end of the next match of program `h` in `t` from `start`.
fn regexp_match_at(h: i64, t: crate::text::TextRef<'_>, start: usize) -> Option<(usize, usize)> {
    let found = HEAP.with(|heap| re_match(re_program(&heap.borrow(), h), t, start, false));
    found.then(|| {
        LAST_RE.with(|u| {
            (
                u.borrow().registers[0] as usize,
                u.borrow().registers[1] as usize,
            )
        })
    })
}

/// Compiles the pattern and returns the `_ProgramaDeRegExp`, or null with the
/// message in `DartForge_regexp_error`.
fn compile_re_object(
    pattern: i64,
    modes: ReModes,
    unicode: bool,
    engine: &'static ReEngine,
) -> i64 {
    let r = with_string(pattern, |t| {
        let u: Vec<u16> = t.units().collect();
        compile_re(&u, modes, unicode, engine)
    });
    match r {
        Ok(p) => new_re_program(p),
        Err(e) => {
            LAST_RE_ERROR.with(|u| *u.borrow_mut() = e);
            0
        }
    }
}

/// `DartForge_regexp_compile`: `compile_re_object` for the library of Dart 3.6.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_compile(
    pattern: i64,
    multiline: u8,
    sensitive: u8,
    unicode: u8,
    dot_all: u8,
) -> i64 {
    let modes = ReModes {
        multiline: multiline != 0,
        sensitive: sensitive != 0,
        dot_all: dot_all != 0,
    };
    compile_re_object(pattern, modes, unicode != 0, &RE_ENGINE)
}

/// `DartForge_regexp_compile_es2025`: `compile_re_object` for the library of Dart
/// 3.14.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_compile_es2025(
    pattern: i64,
    multiline: u8,
    sensitive: u8,
    unicode: u8,
    dot_all: u8,
) -> i64 {
    let modes = ReModes {
        multiline: multiline != 0,
        sensitive: sensitive != 0,
        dot_all: dot_all != 0,
    };
    compile_re_object(pattern, modes, unicode != 0, &RE_ENGINE_ES2025)
}

/// `DartForge_regexp_error`: the message of the last failed compilation.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_error() -> i64 {
    let m = LAST_RE_ERROR.with(|u| u.borrow().clone());
    allocate_str(&m)
}

/// `DartForge_regexp_groups`: how many capture groups.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_groups(program: i64) -> i64 {
    HEAP.with(|heap| re_program(&heap.borrow(), program).groups as i64)
}

/// `DartForge_regexp_n_names`: how many named groups.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_n_names(program: i64) -> i64 {
    HEAP.with(|heap| re_program(&heap.borrow(), program).names.len() as i64)
}

/// `DartForge_regexp_name`: the name of the `i`-th named group.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_name(program: i64, i: i64) -> i64 {
    let n = HEAP.with(|heap| {
        re_program(&heap.borrow(), program)
            .names
            .get(i as usize)
            .map(|x| x.0.clone())
    });
    allocate_str(&n.unwrap_or_default())
}

/// `DartForge_regexp_name_index`: the index of the `i`-th named group.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_name_index(program: i64, i: i64) -> i64 {
    HEAP.with(|heap| {
        re_program(&heap.borrow(), program)
            .names
            .get(i as usize)
            .map_or(-1, |x| x.1 as i64)
    })
}

/// `DartForge_regexp_exec`: matches from `start`; the positions stay for
/// `DartForge_regexp_capture`. The units are read directly from the block.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_exec(
    program: i64,
    target: i64,
    start: i64,
    sticky: u8,
) -> u8 {
    HEAP.with(|heap| {
        let heap = heap.borrow();
        let p = re_program(&heap, program);
        let t = heap.text(target).expect("compiler bug: string expected");
        (start >= 0 && start as usize <= t.len() && re_match(p, t, start as usize, sticky != 0))
            .into()
    })
}

/// `DartForge_regexp_capture`: position `i` of the last match.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_regexp_capture(i: i64) -> i64 {
    LAST_RE.with(|u| u.borrow().registers.get(i as usize).copied().unwrap_or(-1))
}

#[cfg(test)]
mod regexp_tests {
    use super::*;

    fn compile_with(p: &str, flags: &str, engine: &'static ReEngine) -> ReResult<ReProgram> {
        let p: Vec<u16> = p.encode_utf16().collect();
        let has = |c| flags.contains(c);
        let modes = ReModes {
            multiline: has('m'),
            sensitive: !has('i'),
            dot_all: has('s'),
        };
        compile_re(&p, modes, has('u'), engine)
    }

    fn compile(p: &str, flags: &str) -> ReResult<ReProgram> {
        compile_with(p, flags, &RE_ENGINE)
    }

    /// Modes for a part of a pattern and names of more than one group, in texts of
    /// one and of two bytes. The VM of Dart 3.14.5 ignores `(?i:` in all the
    /// alternatives but the last; the results are those of Node.
    #[test]
    fn es2025_syntax_has_the_results_of_node() {
        let cases: &[(&str, &str, &str, &[(usize, usize)])] = &[
            (r"(?i:a|b)", "", "A B a", &[(0, 1), (2, 3), (4, 5)]),
            (r"(?i:(a)|(b)|(c))", "", "A B C", &[(0, 1), (2, 3), (4, 5)]),
            (r"(?i:ab|cd)x", "", "ABx cdx ABX", &[(0, 3), (4, 7)]),
            (r"(?i:x(?:a|b))", "", "XA xb", &[(0, 2), (3, 5)]),
            (r"z|(?i:a|b)", "", "A Z z", &[(0, 1), (4, 5)]),
            // The group does not reach the optional character after it (the VM's does).
            (r"(?i:[a-c]+)x?", "", "abCX abcx", &[(0, 3), (5, 9)]),
            (r"(?-i:a|b)", "i", "A b", &[(2, 3)]),
            (r"(?i-m:^a|b)", "m", "A\na B", &[(0, 1), (4, 5)]),
            (r"(?s:.|b)x", "", "\nx", &[(0, 2)]),
            (
                r"(?i:(?<n>a)|(?<n>b))\k<n>",
                "",
                "AA BB Aa",
                &[(0, 2), (3, 5)],
            ),
            (r"(?i:(a)\1)", "", "aA Aa", &[(0, 2), (3, 5)]),
            (r"(?i:[^a])", "", "Ab", &[(1, 2)]),
            (r"(?i:\u0100|x)", "", "\u{101}X", &[(0, 1), (1, 2)]),
            (r"(?m-i:^b$)|C", "i", "a\nb\nB c", &[(2, 3), (6, 7)]),
            (
                r"(?<x>a)(?:(?<y>b)|(?<y>c))\k<y>",
                "",
                "abb acb acc",
                &[(0, 3), (8, 11)],
            ),
        ];
        for (pattern, flags, text, expected) in cases {
            assert!(compile(pattern, flags).is_err(), "{pattern}");
            let p = compile_with(pattern, flags, &RE_ENGINE_ES2025)
                .ok()
                .expect(pattern);
            let units: Vec<u16> = text.encode_utf16().collect();
            let bytes: Option<Vec<u8>> = units.iter().map(|&u| u8::try_from(u).ok()).collect();
            let all = |t: &dyn Fn(usize) -> bool| {
                let (mut found, mut at) = (Vec::new(), 0);
                while t(at) {
                    let m = LAST_RE.with(|u| {
                        (
                            u.borrow().registers[0] as usize,
                            u.borrow().registers[1] as usize,
                        )
                    });
                    found.push(m);
                    at = m.1;
                }
                found
            };
            let two = |at| re_match(&p, crate::text::TextRef::TwoByte(&units), at, false);
            assert_eq!(all(&two), *expected, "{pattern}");
            if let Some(b) = bytes {
                let one = |at| re_match(&p, crate::text::TextRef::OneByte(&b), at, false);
                assert_eq!(all(&one), *expected, "{pattern}");
            }
        }
    }

    /// The messages of the VM 3.6.2, whose text goes to `FormatException`. The
    /// corpus does not print them: they are not the same in the newer VMs.
    #[test]
    fn invalid_expressions_have_the_messages_of_the_vm() {
        for (pattern, flags, message) in [
            ("(?<n>a)|(?<n>b)", "", "Duplicate capture group name"),
            ("(?i:a)b", "", "Invalid group"),
            ("(?<𐒤>x)", "", "Invalid capture group name"),
            ("(?<x𐒤>x)", "", "Invalid capture group name"),
            (r"(?<x\ud801\udca4>x)", "", "Invalid capture group name"),
            (r"(?<x\u{104a4}>x)", "", "Invalid Unicode escape sequence"),
            ("(?<x\u{2764}>x)", "u", "Invalid capture group name"),
            (r"(?<x\ud835>x)", "u", "Invalid capture group name"),
            (r"\p{}", "u", "Invalid property name"),
            (r"\p{L", "u", "Invalid property name"),
            ("(?<=a)*b", "", "invalid quantifier."),
            ("(?=a)*b", "u", "invalid quantifier."),
            (r"(?<a>.)\k", "", "Invalid named reference"),
            (
                r"\u{110000}",
                "u",
                "Invalid identity escape in Unicode pattern",
            ),
            (r"\-", "u", "Invalid identity escape in Unicode pattern"),
            ("a{2,1}", "", "numbers out of order in {} quantifier."),
            (r"\01", "u", "Invalid decimal escape"),
            (r"[\01]", "u", "Invalid class escape"),
            (r"[\8]", "u", "Invalid identity escape in Unicode pattern"),
            ("(a", "", "Unterminated group"),
            ("a)", "", "Unmatched ')'"),
            ("[a", "", "Unterminated character class"),
            ("[b-a]", "", "Range out of order in character class"),
            ("\\", "", r"\ at end of pattern"),
            ("*", "", "Nothing to repeat"),
            ("^*", "", "Nothing to repeat"),
            (r"\b+", "", "Nothing to repeat"),
        ] {
            assert_eq!(
                compile(pattern, flags).err().as_deref(),
                Some(message),
                "{pattern}"
            );
        }
    }

    /// The texts of one byte are not even read when the pattern needs another
    /// character: some of these would take exponential time.
    #[test]
    fn wide_expressions_do_not_read_texts_of_one_byte() {
        for (pattern, flags, wide) in [
            ("(((.*)*)*x)\u{100}", "", true),
            ("a|\u{100}", "", false),
            ("b\u{100}|\u{3b1}", "i", true),
            ("\u{178}", "i", false),
            ("\u{212a}", "i", true),
            ("\u{212a}", "iu", false),
            ("[\u{100}-\u{200}]+", "", true),
            ("[^a]", "", false),
            ("(?:\u{100})?", "", false),
            ("(?!\u{100})a", "", false),
            ("(?<=\u{100})a", "", true),
        ] {
            let p = compile(pattern, flags).ok().expect(pattern);
            assert_eq!(matches!(p.narrow, ReNarrow::Never), wide, "{pattern}");
        }
    }

    /// The branches that need another character are not tried in a text of one
    /// byte: every one of these would take exponential time.
    #[test]
    fn a_text_of_one_byte_leaves_the_wide_branches_out() {
        let text = b"This is a text of one byte that could take forever, foo";
        for (pattern, flags, start) in [
            ("(?!(((.*)*)*x)\u{100})foo", "", Some(52)),
            ("(?=(((.*)*)*x)\u{100})foo", "", None),
            ("(((.*)*)*x)[^\\x00-\\xff]|foo", "", Some(52)),
            ("(((.*)*)*x)[^\\x00-\\xff]|foo", "i", Some(52)),
            ("(b|(((.*)*)*x)\u{103}|(((.*)*)*x)\u{100})", "", Some(22)),
            ("(?:(((.*)*)*x)\u{100})?foo", "", Some(52)),
            (
                "(?:(((.*)*)*x)\u{100}){2,}|(?<=(((.*)*)*x)\u{100})f|foo",
                "",
                Some(52),
            ),
            ("(((.*)*)*x)\\p{Script=Greek}|foo", "u", Some(52)),
        ] {
            let p = compile(pattern, flags).ok().expect(pattern);
            let mut scratch = ReScratch::default();
            let found = match &p.narrow {
                ReNarrow::Same => panic!("{pattern}"),
                ReNarrow::Other(q) => run_re(q, text, 0, false, &mut scratch),
                ReNarrow::Never => false,
            };
            assert_eq!(found.then(|| scratch.registers[0]), start, "{pattern}");
        }
    }

    #[test]
    fn a_name_in_unicode_mode_may_have_characters_of_two_units() {
        for (pattern, flags) in [("(?<𝒜𐒤>x)", "u"), (r"(?<\u{1d49c}\ud801\udca4>x)", "u")] {
            let p = compile(pattern, flags).ok().expect(pattern);
            assert_eq!(p.names, [("𝒜𐒤".to_string(), 1)], "{pattern}");
        }
    }

    /// The stack of the thread does not limit the length of the text, in any
    /// direction.
    #[test]
    fn long_texts_do_not_use_the_stack_of_the_thread() {
        let text: Vec<u16> = "ab".repeat(1 << 20).encode_utf16().collect();
        let n = text.len() as i64;
        for (pattern, start, end) in [
            ("^(?:ab)*$", 0, n),
            ("^(?:a|b)*?$", 0, n),
            ("(?<=^(?:ab)*)$", n, n),
        ] {
            let p = compile(pattern, "").ok().expect(pattern);
            let mut scratch = ReScratch::default();
            assert!(
                run_re(&p, &text, start as usize, true, &mut scratch),
                "{pattern}"
            );
            assert_eq!(scratch.registers[..2], [start, end], "{pattern}");
        }
    }
}
