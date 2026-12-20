//! Selectors (`internal/css_parser/css_parser_selector.go`). `:local` and
//! `:global` are like other pseudo-classes: Angular has no CSS modules.

use super::ast::*;
use super::equal::Urls;
use super::lexer::T;
use super::parser::Parser;

/// Whether the `&` at the start of a selector can go (`analyzeLeadingAmpersand`).
#[derive(Clone, Copy, PartialEq)]
enum Ampersand {
    Kept,
    Removed,
    /// When another selector of the list can come first.
    RemovedIfNotFirst,
}

fn leading_ampersand(sel: &ComplexSelector, is_declaration_context: bool) -> Ampersand {
    let [first, second, ..] = sel.0.as_slice() else {
        return Ampersand::Kept;
    };
    if !first.is_single_ampersand() {
        return Ampersand::Kept;
    }
    let rest = ComplexSelector(sel.0[1..].to_vec());
    if second.combinator.is_none() && rest.contains_nesting_combinator() {
        Ampersand::Kept
    } else if second.combinator.is_some()
        || second.type_selector.is_none()
        || !is_declaration_context
    {
        Ampersand::Removed
    } else {
        // `& div` stays for the browsers before the relaxed syntax of nesting.
        Ampersand::RemovedIfNotFirst
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct SelectorOptions {
    pub is_declaration_context: bool,
    pub stop_on_close_paren: bool,
    /// The pseudo-class that takes one selector.
    pub only_one: Option<PseudoClass>,
    pub is_forgiving: bool,
    pub no_leading_combinator: bool,
}

/// The integer without zeros at the start.
fn parse_integer(text: &str) -> Option<&str> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digits = text.trim_start_matches('0');
    Some(if digits.is_empty() { "0" } else { digits })
}

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    None,
    Negative,
    Positive,
}

impl Parser<'_> {
    /// `None` after a syntax error.
    pub fn selector_list(&mut self, options: SelectorOptions) -> Option<Vec<ComplexSelector>> {
        if options.is_forgiving && options.stop_on_close_paren && self.peek(T::CloseParen) {
            return Some(Vec::new());
        }
        let mut list = vec![self.complex_selector(options, true)?];
        if let Some(kind) = options.only_one {
            let t = self.current();
            if t.kind == T::Comma {
                self.previous_error = Some(t.start);
                let kind = format!(":{}(...)", kind.name());
                let text = format!(
                    "Unexpected \",\" inside \"{kind}\" (different CSS tools behave differently in this \
                     case, so esbuild doesn't allow it; either remove this comma or split this selector \
                     up into multiple comma-separated \"{kind}\" selectors instead)"
                );
                self.log.warning(t.start, text);
                return None;
            }
            return Some(list);
        }
        loop {
            self.eat(T::Whitespace);
            if !self.eat(T::Comma) {
                break;
            }
            self.eat(T::Whitespace);
            let sel = self.complex_selector(options, false)?;
            let urls = Urls {
                records: &[],
                between_files: false,
            };
            if self.minify_syntax && list.iter().any(|known| urls.selector(&sel, known)) {
                continue;
            }
            list.push(sel);
        }
        // `a { & b {} }` is `a { b {} }`, when the `&` can be implied.
        if self.minify_syntax && !options.stop_on_close_paren {
            let context = options.is_declaration_context;
            for sel in list.iter_mut().skip(1) {
                if leading_ampersand(sel, context) != Ampersand::Kept {
                    sel.0.remove(0);
                }
            }
            match leading_ampersand(&list[0], context) {
                Ampersand::Removed => {
                    list[0].0.remove(0);
                }
                Ampersand::RemovedIfNotFirst => {
                    let other = list.iter().skip(1).position(|sel| {
                        let first = &sel.0[0];
                        first.nesting_locs.is_empty()
                            && (first.combinator.is_some() || first.type_selector.is_none())
                    });
                    if let Some(other) = other {
                        list[0].0.remove(0);
                        list.swap(0, other + 1);
                    }
                }
                Ampersand::Kept => {}
            }
        }
        Some(list)
    }

    fn complex_selector(
        &mut self,
        options: SelectorOptions,
        is_first: bool,
    ) -> Option<ComplexSelector> {
        let mut combinator = (None, 0);
        if !options.no_leading_combinator {
            combinator = self.combinator();
            if combinator.0.is_some() {
                self.nesting_is_present = true;
                self.eat(T::Whitespace);
            }
        }
        let mut selectors = vec![CompoundSelector {
            combinator: combinator.0,
            combinator_loc: combinator.1,
            ..self.compound_selector(is_first)?
        }];
        let stop = if options.stop_on_close_paren {
            T::CloseParen
        } else {
            T::OpenBrace
        };
        loop {
            self.eat(T::Whitespace);
            if self.peek(T::EndOfFile) || self.peek(T::Comma) || self.peek(stop) {
                return Some(ComplexSelector(selectors));
            }
            let (combinator, combinator_loc) = self.combinator();
            if combinator.is_some() {
                self.eat(T::Whitespace);
            }
            selectors.push(CompoundSelector {
                combinator,
                combinator_loc,
                ..self.compound_selector(false)?
            });
        }
    }

    fn name_token(&self) -> NameToken {
        NameToken {
            text: self.decoded().into_owned(),
            kind: self.current().kind,
            start: self.current().start,
        }
    }

    fn compound_selector(&mut self, is_first: bool) -> Option<CompoundSelector> {
        let mut sel = CompoundSelector::default();
        let start = self.current().start;
        let has_leading_ampersand = self.peek(T::DelimAmpersand);
        if has_leading_ampersand {
            self.nesting_is_present = true;
            sel.nesting_locs.push(start);
            self.advance();
        }
        let type_start = self.current().start;
        if self.is_type_selector() {
            let mut name = NameToken {
                text: String::new(),
                kind: T::Ident,
                start: 0,
            };
            if !self.peek(T::DelimBar) {
                name = self.name_token();
                self.advance();
            }
            let mut prefix = None;
            if self.eat(T::DelimBar) {
                if !self.peek(T::Ident) && !self.peek(T::DelimAsterisk) {
                    self.expect(T::Ident);
                    return None;
                }
                prefix = Some(std::mem::replace(&mut name, self.name_token()));
                self.advance();
            }
            sel.type_selector = Some(NamespacedName { prefix, name });
        }
        loop {
            let t = self.current();
            let data = match t.kind {
                T::Hash if t.is_id => {
                    let name = self.decoded().into_owned();
                    self.advance();
                    SS::Hash(self.symbol(t.start + 1, &name))
                }
                T::DelimDot => {
                    self.advance();
                    let name_token = self.current();
                    let name = self.decoded().into_owned();
                    let symbol = self.symbol(name_token.start, &name);
                    if !self.expect(T::Ident) {
                        return None;
                    }
                    SS::Class(symbol)
                }
                T::OpenBracket => self.attribute_selector()?,
                T::Colon if self.next().kind == T::Colon => {
                    // The pseudo-elements are the last ones.
                    while self.peek(T::Colon) {
                        let start = self.current().start;
                        let is_element = self.next().kind == T::Colon;
                        if is_element {
                            self.advance();
                        }
                        let mut data = self.pseudo_class_selector(is_element);
                        // Four pseudo-elements can be written with one colon.
                        if self.minify_syntax
                            && let SS::Pseudo {
                                name,
                                args,
                                is_element: element @ true,
                            } = &mut data
                            && args.as_ref().is_none_or(Vec::is_empty)
                            && matches!(
                                name.as_str(),
                                "before" | "after" | "first-line" | "first-letter"
                            )
                        {
                            *element = false;
                        }
                        sel.subclasses.push(SubclassSelector { data, start });
                    }
                    break;
                }
                T::Colon => self.pseudo_class_selector(false),
                T::DelimAmpersand => {
                    self.nesting_is_present = true;
                    sel.nesting_locs.push(t.start);
                    self.advance();
                    continue;
                }
                _ => break,
            };
            let start = t.start;
            sel.subclasses.push(SubclassSelector { data, start });
        }
        if sel.nesting_locs.is_empty() && sel.type_selector.is_none() && sel.subclasses.is_empty() {
            self.unexpected();
            return None;
        }
        // `&div` means another thing in Sass.
        if let Some(name) = sel.type_selector.as_ref().filter(|_| has_leading_ampersand) {
            let end = self.at(self.index - 1).end;
            let mut text = name.name.text.clone();
            if let Some(prefix) = &name.prefix {
                text = format!("{}|{text}", prefix.text);
            }
            let source = &self.contents[type_start..end];
            let (at, suggestion, how) = if is_first {
                let how = "You can wrap this selector in \":is(...)\" as a workaround. ";
                (type_start, format!(":is({source})"), how)
            } else {
                let how = "You can move the \"&\" to the end of this selector as a workaround. ";
                (start, format!("{source}&"), how)
            };
            let message = format!(
                "Cannot use type selector \"{text}\" directly after nesting selector \"&\" (CSS nesting \
                 syntax does not allow the \"&\" selector to come before a type selector. {how}This \
                 restriction exists to avoid problems with SASS nesting, where the same syntax means \
                 something very different that has no equivalent in real CSS (appending a suffix to the \
                 parent selector). Suggestion: \"{suggestion}\")"
            );
            self.log.warning(at, message);
            return None;
        }
        // The type selector comes first.
        if self.is_type_selector() {
            self.unexpected();
            return None;
        }
        Some(sel)
    }

    fn is_type_selector(&self) -> bool {
        matches!(
            self.current().kind,
            T::DelimBar | T::Ident | T::DelimAsterisk
        )
    }

    fn attribute_selector(&mut self) -> Option<SS> {
        let matching = self.current().start;
        self.advance();
        let mut prefix = None;
        let mut name;
        if self.peek(T::DelimBar) || self.peek(T::DelimAsterisk) {
            // `[|x]` is like `[x]`.
            if self.peek(T::DelimAsterisk) {
                prefix = Some(self.name_token());
                self.advance();
            }
            if !self.expect(T::DelimBar) {
                return None;
            }
            name = self.name_token();
            if !self.expect(T::Ident) {
                return None;
            }
        } else {
            name = self.name_token();
            if !self.expect(T::Ident) {
                return None;
            }
            if self.next().kind != T::DelimEquals && self.eat(T::DelimBar) {
                prefix = Some(name);
                name = self.name_token();
                if !self.expect(T::Ident) {
                    return None;
                }
            }
        }
        self.eat(T::Whitespace);
        let mut op = "";
        if self.eat(T::DelimEquals) {
            op = "=";
        } else {
            op = match self.current().kind {
                T::DelimTilde => "~=",
                T::DelimBar => "|=",
                T::DelimCaret => "^=",
                T::DelimDollar => "$=",
                T::DelimAsterisk => "*=",
                _ => op,
            };
            if !op.is_empty() {
                self.advance();
                if !self.expect(T::DelimEquals) {
                    return None;
                }
            }
        }
        let mut value = String::new();
        let mut modifier = None;
        if !op.is_empty() {
            self.eat(T::Whitespace);
            if !self.peek(T::String) && !self.peek(T::Ident) {
                self.unexpected();
            }
            value = self.decoded().into_owned();
            self.advance();
            self.eat(T::Whitespace);
            if self.peek(T::Ident) {
                let word = self.decoded();
                let mut chars = word.chars();
                if let (Some(c @ ('i' | 'I' | 's' | 'S')), None) = (chars.next(), chars.next()) {
                    modifier = Some(c);
                    self.advance();
                }
            }
        }
        let close = self.current();
        let mut close_end = close.end;
        if !self.expect_matching(T::CloseBracket, Some(matching)) {
            close_end = close.start;
        }
        if close_end == matching {
            return None;
        }
        Some(SS::Attribute {
            name: NamespacedName { prefix, name },
            op,
            value,
            modifier,
        })
    }

    fn pseudo_class_selector(&mut self, is_element: bool) -> SS {
        self.advance();
        if !self.peek(T::Function) {
            let name = self.decoded().into_owned();
            let is_valid = self.expect(T::Ident);
            return SS::Pseudo {
                name: if is_valid { name } else { String::new() },
                args: None,
                is_element,
            };
        }
        let text = self.decoded().into_owned();
        let matching = Some(self.current().end - 1);
        self.advance();
        if let Some(kind) = PseudoClass::of(&text).filter(|_| !is_element) {
            let start = self.index;
            if let Some((selectors, index)) = self.pseudo_class_list(kind) {
                self.expect_matching(T::CloseParen, matching);
                return SS::PseudoList {
                    kind,
                    selectors,
                    index,
                };
            }
            self.index = start;
        }
        let (start, end) = self.any_value();
        let args = self.convert_any(start, end);
        self.expect_matching(T::CloseParen, matching);
        SS::Pseudo {
            name: text,
            args: Some(args),
            is_element,
        }
    }

    fn pseudo_class_list(&mut self, kind: PseudoClass) -> Option<(Vec<ComplexSelector>, NthIndex)> {
        self.eat(T::Whitespace);
        let options = SelectorOptions {
            stop_on_close_paren: true,
            ..SelectorOptions::default()
        };
        if !kind.has_nth_index() {
            let takes_one = matches!(kind, PseudoClass::Global | PseudoClass::Local);
            let options = SelectorOptions {
                only_one: takes_one.then_some(kind),
                is_forgiving: matches!(kind, PseudoClass::Is | PseudoClass::Where),
                ..options
            };
            return Some((self.selector_list(options)?, NthIndex::default()));
        }
        let mut index = self.nth_index()?;
        if self.minify_syntax {
            index.minify();
        }
        let takes_of = matches!(kind, PseudoClass::NthChild | PseudoClass::NthLastChild);
        if !takes_of || !self.peek_word("of") {
            return Some((Vec::new(), index));
        }
        self.advance();
        self.eat(T::Whitespace);
        let options = SelectorOptions {
            no_leading_combinator: true,
            ..options
        };
        Some((self.selector_list(options)?, index))
    }

    /// The tokens up to the end of the parentheses.
    fn any_value(&mut self) -> (usize, usize) {
        let mut stack = Vec::new();
        let start = self.index;
        loop {
            let kind = self.current().kind;
            match kind {
                T::CloseParen | T::CloseBracket | T::CloseBrace => {
                    if stack.last() != Some(&kind) {
                        break;
                    }
                    stack.pop();
                }
                T::Semicolon | T::DelimExclamation if stack.is_empty() => break,
                T::OpenParen | T::Function => stack.push(T::CloseParen),
                T::OpenBracket => stack.push(T::CloseBracket),
                T::OpenBrace => stack.push(T::CloseBrace),
                T::EndOfFile => break,
                _ => {}
            }
            self.advance();
        }
        if self.index == start {
            self.unexpected();
        }
        (start, self.index)
    }

    fn combinator(&mut self) -> (Option<char>, usize) {
        let t = self.current();
        let c = match t.kind {
            T::DelimGreaterThan => '>',
            T::DelimPlus => '+',
            T::DelimTilde => '~',
            _ => return (None, 0),
        };
        self.advance();
        (Some(c), t.start)
    }

    fn nth_index(&mut self) -> Option<NthIndex> {
        let index = |a: &str, b: &str| {
            Some(NthIndex {
                a: a.to_string(),
                b: b.to_string(),
            })
        };
        let unsigned = |text: &str| match text.strip_prefix('-') {
            Some(rest) => (true, rest.to_string()),
            None => (false, text.strip_prefix('+').unwrap_or(text).to_string()),
        };
        let with_sign = |is_negative: bool, digits: &str| {
            format!("{}{digits}", if is_negative { "-" } else { "" })
        };
        let mut t0 = self.current();
        let mut text = self.decoded().into_owned();
        if t0.kind == T::Ident && matches!(text.as_str(), "even" | "odd") {
            self.advance();
            self.eat(T::Whitespace);
            return index("", &text);
        }
        if t0.kind == T::Number {
            let (is_negative, digits) = unsigned(&text);
            let Some(b) = parse_integer(&digits) else {
                self.unexpected();
                return None;
            };
            self.advance();
            self.eat(T::Whitespace);
            return index("", &with_sign(is_negative, b));
        }
        let has_plus = self.eat(T::DelimPlus);
        if has_plus {
            t0 = self.current();
            text = self.decoded().into_owned();
        }
        if t0.kind != T::Ident && t0.kind != T::Dimension {
            self.unexpected();
            return None;
        }
        let mut is_negative = false;
        if !has_plus {
            (is_negative, text) = unsigned(&text);
        }
        let Some((digits, rest)) = text.split_once('n') else {
            self.unexpected();
            return None;
        };
        let digits = if digits.is_empty() {
            Some("1")
        } else {
            parse_integer(digits)
        };
        let Some(digits) = digits else {
            self.unexpected();
            return None;
        };
        let a = with_sign(is_negative, digits);

        let mut sign = Sign::None;
        let mut rest = rest;
        if let Some(digits) = rest.strip_prefix('-') {
            if let Some(b) = parse_integer(digits) {
                self.advance();
                self.eat(T::Whitespace);
                return index(&a, &with_sign(true, b));
            }
            rest = digits;
            sign = Sign::Negative;
        }
        if !rest.is_empty() {
            self.unexpected();
            return None;
        }
        self.advance();
        self.eat(T::Whitespace);
        if sign == Sign::None {
            if self.eat(T::DelimMinus) {
                sign = Sign::Negative;
                self.eat(T::Whitespace);
            } else if self.eat(T::DelimPlus) {
                sign = Sign::Positive;
                self.eat(T::Whitespace);
            }
        }
        if self.peek(T::Number) {
            let mut digits = self.decoded().into_owned();
            if sign == Sign::None {
                let (is_negative, text) = unsigned(&digits);
                digits = text;
                if is_negative {
                    sign = Sign::Negative;
                }
            }
            if let Some(b) = parse_integer(&digits) {
                self.advance();
                self.eat(T::Whitespace);
                return index(&a, &with_sign(sign == Sign::Negative, b));
            }
        }
        // A number has to follow a sign.
        if sign != Sign::None {
            self.expect(T::Number);
            return None;
        }
        index(&a, "")
    }
}
