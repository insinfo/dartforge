//! The parser (port of `parser/parser.dart`).
//!
//! The rules have the names and the order of upstream's. Each scans the input
//! from its position and returns `None` when it does not match (restoring the
//! position it saved), or an error.

use rustc_hash::{FxHashMap, FxHashSet};

use super::context::ParseContext;
use super::error::{LessError, get_location};
use super::js::{
    dart_trim, is_digit, is_hex_digit, is_letter, is_name_char, is_space, is_word_char,
};
use super::parser_input::{Group, ParserInput, RawText};
use super::tree::{
    AtRuleBlock, DebugInfo, DeclName, Id, ImportOptions, Info, Kind, MixinArg, NestFeatures,
    Nestable, NodeType, Unit, Val,
};
use super::{Fail, R, Session, js_type_error, js_undefined};

/// The first of the alternatives that matches.
macro_rules! first {
    ($($e:expr),+ $(,)?) => {{
        let mut found: Option<Id> = None;
        $( if found.is_none() { found = $e; } )+
        found
    }};
}

/// How many times a deprecation is reported.
const MAX_REPETITIONS: usize = 5;

pub(crate) struct Parser<'a, 'f> {
    s: &'a mut Session<'f>,
    cx: ParseContext,
    file_info: Info,
    current_index: usize,
    /// Whether the parser has an import manager (not that of `Parser.node`).
    has_imports: bool,
    input: ParserInput,
    deprecation_counts: FxHashMap<&'static str, usize>,
    warned: FxHashSet<(&'static str, usize)>,
    has_warnings: bool,
}

/// The result of `parseValue`.
pub(crate) struct ParsedValue {
    pub value: Option<Id>,
    pub important: Option<String>,
}

impl<'a, 'f> Parser<'a, 'f> {
    pub(crate) fn new(s: &'a mut Session<'f>, cx: ParseContext, file_info: Info) -> Parser<'a, 'f> {
        let has_warnings = cx.has_logger && !cx.quiet;
        Parser {
            s,
            cx,
            file_info,
            current_index: 0,
            has_imports: true,
            input: ParserInput::new(String::new()),
            deprecation_counts: FxHashMap::default(),
            warned: FxHashSet::default(),
            has_warnings,
        }
    }

    /// `Parser.node`: the parser of a text of a node at `index`.
    pub(crate) fn node(s: &'a mut Session<'f>, file_info: Info, index: usize) -> Parser<'a, 'f> {
        Parser {
            s,
            cx: ParseContext::bare(),
            file_info,
            current_index: index,
            has_imports: false,
            input: ParserInput::new(String::new()),
            deprecation_counts: FxHashMap::default(),
            warned: FxHashSet::default(),
            has_warnings: false,
        }
    }

    fn error_at<T>(&self, message: impl Into<String>, type_: &str, index: Option<usize>) -> R<T> {
        Err(LessError::typed(type_, message)
            .at(
                Some(index.unwrap_or(self.input.i)),
                self.file_info.filename.clone(),
            )
            .into())
    }

    fn error<T>(&self, message: impl Into<String>) -> R<T> {
        self.error_at(message, "Syntax", None)
    }

    fn info(&self) -> Option<Info> {
        Some(self.file_info.clone())
    }

    fn at_index(&self, index: usize) -> Option<usize> {
        Some(index + self.current_index)
    }

    // Warnings.

    fn warn(&mut self, message: &str, index: usize) {
        if !self.has_warnings {
            return;
        }
        self.log(message, index, "WARNING");
    }

    fn deprecated(&mut self, id: &'static str, message: &str, index: usize) {
        if !self.has_warnings || self.cx.quiet_deprecations {
            return;
        }
        if !self.warned.insert((id, index)) {
            return;
        }
        let count = self.deprecation_counts.entry(id).or_insert(0);
        *count += 1;
        if *count > MAX_REPETITIONS {
            return;
        }
        self.log(message, index, "DEPRECATED WARNING");
    }

    fn log(&mut self, message: &str, index: usize, type_: &str) {
        let error =
            LessError::typed(type_, message).at(Some(index), self.file_info.filename.clone());
        let contents = if self.has_imports {
            Some(&self.s.imports.contents)
        } else {
            None
        };
        let text = LessError::wrap(&error, contents, None).to_string();
        self.s.warn(text);
    }

    fn warn_bare_at_rule_variable(&mut self, index: usize) {
        self.deprecated(
            "variable-in-at-rule-prelude",
            "A bare @variable in an at-rule prelude is deprecated. Use @{variable} interpolation instead.",
            index,
        );
    }

    fn is_bare_variable_reference(&self, e: Option<Id>) -> bool {
        e.is_some_and(|e| {
            matches!(
                self.s.t.node_type(e),
                NodeType::Variable | NodeType::VariableCall | NodeType::NamespaceValue
            )
        })
    }

    fn warn_variable_name(&mut self, name: &str, index: usize) {
        if !self.has_warnings {
            return;
        }
        let b = name.as_bytes();
        let mut start = 0;
        while start < 2 && start < b.len() && b[start] == b'@' {
            start += 1;
        }
        if start < b.len() && b[start].is_ascii_digit() {
            self.deprecated(
                "numeric-variable-name",
                "Variable names beginning with a number are deprecated and will be removed in Less 5.x. \
                 Rename the variable to start with a valid identifier character.",
                index,
            );
        }
        if name.len() == start + 1 && name.ends_with('-') {
            self.deprecated(
                "dash-only-variable-name",
                "The dash-only variable names @- and @{-} are deprecated and will be removed in Less 5.x. \
                 Rename the variable to use a valid identifier.",
                index,
            );
        }
    }

    fn warn_dash_only_mixin_name(&mut self, name: &Val, index: usize) {
        if !matches!(name.str(), Some(".-") | Some("#-")) {
            return;
        }
        self.deprecated(
            "dash-only-mixin-name",
            "The dash-only mixin names .-() and #-() are deprecated and will be removed in Less 5.x. \
             Rename the mixin to use a valid CSS identifier.",
            index,
        );
    }

    fn warn_dynamic_charset(&mut self, value: Id, index: usize) {
        let t = &self.s.t;
        let dynamic = match &t.n(value).kind {
            Kind::Variable { .. } => true,
            Kind::Quoted { loose, .. } => {
                let text = t.text_of(value);
                interpolation::contains_variables(text, *loose)
                    || interpolation::contains_properties(text, *loose)
            }
            _ => false,
        };
        if dynamic {
            self.deprecated(
                "dynamic-charset",
                "Dynamic @charset interpolation is deprecated and will be removed in Less 5.x. \
                 Use a static quoted encoding declaration instead.",
                index,
            );
        }
    }

    // Helpers.

    fn expect_char(&mut self, c: u8) -> R<()> {
        if !self.input.char(c) {
            let got = self.input.current_char();
            return self.error(format!("expected '{}' got '{got}'", c as char));
        }
        Ok(())
    }

    fn debug_info(&self, index: usize) -> DebugInfo {
        DebugInfo {
            line_number: get_location(Some(index), &self.input.text).0.unwrap_or(0) + 1,
            file_name: self.file_info.filename.clone(),
        }
    }

    fn name_end(&self, mut start: usize) -> usize {
        while is_name_char(self.input.at(start)) {
            start += 1;
        }
        start
    }

    fn digits_end(&self, mut start: usize) -> usize {
        while is_digit(self.input.at(start)) {
            start += 1;
        }
        start
    }

    fn spaces_end(&self, mut start: usize) -> usize {
        while self.input.at(start) >= 0 && is_space(self.input.at(start) as u32) {
            start = self.input.step(start);
        }
        start
    }

    fn escape_end(&self, start: usize) -> Option<usize> {
        let input = &self.input;
        if input.at(start) != 0x5C || input.at(start + 1) == -1 {
            return None;
        }
        let mut end = start + 1;
        while end < start + 7 && is_hex_digit(input.at(end)) {
            end += 1;
        }
        if end == start + 1 {
            return Some(input.step(end));
        }
        Some(if input.at(end) == 0x20 { end + 1 } else { end })
    }

    fn escaped_name_end(&self, mut start: usize, allow_non_ascii: bool) -> usize {
        loop {
            let c = self.input.at(start);
            if is_name_char(c) || (allow_non_ascii && c > 0x9F) {
                start = self.input.step(start);
            } else if c == 0x5C {
                match self.escape_end(start) {
                    None => return start,
                    Some(end) => start = end,
                }
            } else {
                return start;
            }
        }
    }

    fn variable_end(&self, start: usize) -> Option<usize> {
        if self.input.at(start) != 0x40 {
            return None;
        }
        let name = if self.input.at(start + 1) == 0x40 {
            start + 2
        } else {
            start + 1
        };
        let end = self.name_end(name);
        if end == name { None } else { Some(end) }
    }

    fn slice(&self, start: usize, end: usize) -> String {
        self.input.text.get(start..end).unwrap_or("").to_string()
    }

    // The entry points.

    /// `parse`: the root ruleset of `text`, with its imports.
    pub(crate) fn parse(
        &mut self,
        text: &str,
        global_vars: Option<&[(String, String)]>,
        modify_vars: Option<&[(String, String)]>,
        banner: Option<&str>,
    ) -> R<Id> {
        let filename = self.file_info.filename.clone().unwrap_or_default();
        let globals = global_vars.map_or(String::new(), |g| format!("{}\n", serialize_vars(g)));
        let pre_text = format!("{}{globals}", banner.unwrap_or(""));
        if !pre_text.is_empty() {
            *self
                .s
                .imports
                .contents_ignored_chars
                .entry(filename.clone())
                .or_insert(0) += pre_text.len();
        }
        let mut text = if text.contains('\r') {
            text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            text.to_string()
        };
        // Remove potential UTF Byte Order Mark
        if let Some(rest) = text.strip_prefix('\u{FEFF}') {
            text = rest.to_string();
        }
        if let Some(m) = modify_vars {
            text = format!("{text}\n{}", serialize_vars(m));
        }
        if !pre_text.is_empty() {
            text = pre_text + &text;
        }
        self.s
            .imports
            .contents
            .insert(filename.clone(), text.clone());
        self.input = ParserInput::new(text);
        let root = match self.primary() {
            Ok(rules) => {
                let root = self.s.t.ruleset_new(None, Some(rules), false);
                let r = self.s.t.ruleset_mut(root);
                r.root = Some(true);
                r.first_root = true;
                r.registry = true;
                root
            }
            Err(Fail::Less(e)) => {
                return Err(
                    LessError::wrap(&e, Some(&self.s.imports.contents), Some(&filename)).into(),
                );
            }
            Err(other) => return Err(other),
        };
        // If `i` is smaller than the `input.length - 1`, it means the parser
        // wasn't able to parse the whole string, so we've got a parsing error.
        let end = self.input.end();
        if !end.is_finished {
            let message = end.possible_error_message.unwrap_or_else(|| {
                match end.furthest_char.as_str() {
                    "}" => "Unrecognised input. Possibly missing opening '{'",
                    ")" => "Unrecognised input. Possibly missing opening '('",
                    _ if end.furthest_reached_end => {
                        "Unrecognised input. Possibly missing something"
                    }
                    _ => "Unrecognised input",
                }
                .to_string()
            });
            let e =
                LessError::typed("Parse", message).at(Some(end.furthest), Some(filename.clone()));
            return Err(LessError::wrap(&e, Some(&self.s.imports.contents), None).into());
        }
        if self.cx.process_imports {
            let mut error = match super::visitors::import::run(self.s, root, &self.cx) {
                Ok(()) => None,
                Err(Fail::Less(e)) => Some(*e),
                Err(other) => return Err(other),
            };
            if error.is_none() {
                error = self.s.imports.error.clone().map(|e| *e);
            }
            if let Some(error) = error {
                return Err(if error.has_location {
                    error.into()
                } else {
                    LessError::wrap(&error, Some(&self.s.imports.contents), Some(&filename)).into()
                });
            }
        }
        Ok(root)
    }

    fn parse_node<T>(&mut self, text: &str, rule: impl FnOnce(&mut Self) -> R<T>) -> R<Option<T>> {
        self.input = ParserInput::new(text.to_string());
        match rule(self) {
            Ok(result) => Ok(if self.input.end().is_finished {
                Some(result)
            } else {
                None
            }),
            Err(Fail::Less(e)) => {
                let mut out = LessError::new(e.message.clone());
                out.index = e.index.map(|i| i + self.current_index);
                Err(out.into())
            }
            Err(other) => Err(other),
        }
    }

    pub(crate) fn parse_selectors(&mut self, text: &str) -> R<Option<Vec<Id>>> {
        Ok(self.parse_node(text, |p| p.selectors())?.flatten())
    }

    pub(crate) fn parse_value(&mut self, text: &str) -> R<Option<ParsedValue>> {
        self.parse_node(text, |p| {
            let value = p.value()?;
            let important = p.important();
            Ok(ParsedValue { value, important })
        })
    }

    // The rules.

    fn primary(&mut self) -> R<Vec<Id>> {
        let mut root = Vec::new();
        loop {
            while let Some(comment) = self.comment() {
                root.push(comment);
            }
            // always process comments before deciding if finished
            if self.input.finished || self.input.peek_char(b'}') {
                break;
            }
            if let Some(extend) = self.extend(true)? {
                root.extend(extend);
                continue;
            }
            let node = first!(
                self.mixin_definition()?,
                self.declaration()?,
                self.mixin_call(false, Some(false))?,
                self.ruleset()?,
                self.variable_call(None)?,
                self.call()?,
                self.atrule()?,
            );
            if let Some(node) = node {
                root.push(node);
            } else {
                let mut found_semi_colon = false;
                while self.input.char(b';') {
                    found_semi_colon = true;
                }
                if !found_semi_colon {
                    break;
                }
            }
        }
        Ok(root)
    }

    fn comment(&mut self) -> Option<Id> {
        if self.input.comment_store.is_empty() {
            return None;
        }
        let comment = self.input.comment_store.remove(0);
        let index = self.at_index(comment.index);
        Some(
            self.s
                .t
                .comment(&comment.text, comment.is_line_comment, index, self.info()),
        )
    }

    fn mixin_lookup(&mut self) -> R<Option<Id>> {
        self.mixin_call(true, Some(true))
    }

    fn quoted(&mut self, force_escaped: bool) -> R<Option<Id>> {
        let index = self.input.i;
        let mut is_escaped = false;
        self.input.save();
        if self.input.char(b'~') {
            is_escaped = true;
        } else if force_escaped {
            self.input.restore(None)?;
            return Ok(None);
        }
        let Some(text) = self.input.quoted() else {
            self.input.restore(None)?;
            return Ok(None);
        };
        self.input.forget();
        let quote = &text[..1];
        let body = &text[1..text.len() - 1];
        Ok(Some(self.s.t.quoted(
            quote,
            body,
            is_escaped,
            self.at_index(index),
            self.info(),
        )))
    }

    fn keyword(&mut self) -> R<Option<Id>> {
        if self.input.char(b'%') {
            return Ok(Some(self.s.t.keyword("%")));
        }
        let i = self.input.i;
        let start = if self.input.at(i) == 0x5B { i + 1 } else { i };
        let mut end = self.escaped_name_end(start, false);
        if end == start {
            return Ok(None);
        }
        if self.input.at(end) == 0x5D {
            end += 1;
        }
        let keyword = self.input.take(end);
        Ok(Some(match self.s.t.color_from_keyword(&keyword) {
            Some(color) => color,
            None => self.s.t.keyword(&keyword),
        }))
    }

    fn function_name_end(&self) -> Option<usize> {
        let input = &self.input;
        let start = input.i;
        let c = input.at(start);
        if c == 0x25 || c == 0x7E {
            return if input.at(start + 1) == 0x28 {
                Some(start + 1)
            } else {
                None
            };
        }
        let mut end = self.name_end(start);
        if end == start {
            return None;
        }
        if input.at(end) == 0x28 {
            return Some(end);
        }
        if input.at(end) != 0x3A || !input.peek("progid:") {
            return None;
        }
        end = start + 7;
        let name = end;
        while is_word_char(input.at(end)) || input.at(end) == 0x2E {
            end += 1;
        }
        if end > name && input.at(end) == 0x28 {
            Some(end)
        } else {
            None
        }
    }

    fn call(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let Some(name_end) = self.function_name_end() else {
            return Ok(None);
        };
        let name = self.slice(index, name_end);
        let lower_case_name = name.to_lowercase();
        if lower_case_name == "url" {
            return Ok(None);
        }
        self.input.save();
        self.input.advance(name_end + 1 - index);
        let mut args: Option<Vec<Id>> = None;
        match lower_case_name.as_str() {
            "alpha" => {
                if let Some(alpha) = self.ie_alpha()? {
                    self.input.forget();
                    return Ok(Some(alpha));
                }
            }
            "boolean" | "if" => {
                let condition = match self.condition(false, true)? {
                    Some(c) => c,
                    None => return self.error("expected condition"),
                };
                args = Some(vec![condition]);
            }
            _ => {}
        }
        let args = self.arguments(args)?;
        if !self.input.char(b')') {
            self.input
                .restore(Some("Could not parse call arguments or missing ')'"))?;
            return Ok(None);
        }
        self.input.forget();
        Ok(Some(self.s.t.call(
            &name,
            Some(args),
            self.at_index(index),
            self.info(),
        )))
    }

    fn declaration_call(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let mut name_end = index;
        while is_word_char(self.input.at(name_end)) {
            name_end += 1;
        }
        if name_end == index || self.input.at(name_end) != 0x28 {
            return Ok(None);
        }
        self.input.save();
        let name = self.slice(index, name_end);
        self.input.advance(name_end + 1 - index);
        // CSS at-rule keywords should never be parsed as declaration calls
        if matches!(
            name.to_lowercase().as_str(),
            "and" | "or" | "not" | "only" | "layer"
        ) {
            self.input.restore(None)?;
            return Ok(None);
        }
        let rule = self.rule_property()?;
        let value = if rule.is_some() { self.value()? } else { None };
        let mut args = None;
        if let (Some(rule), Some(value)) = (rule, value) {
            let at = self.at_index(self.input.i);
            let info = self.info();
            args = Some(vec![self.s.t.declaration(
                DeclName::Nodes(rule),
                value,
                None,
                None,
                at,
                info,
                true,
                None,
            )]);
        }
        if !self.input.char(b')') {
            self.input
                .restore(Some("Could not parse call arguments or missing ')'"))?;
            return Ok(None);
        }
        self.input.forget();
        Ok(Some(self.s.t.call(
            &name,
            args,
            self.at_index(index),
            self.info(),
        )))
    }

    fn arguments(&mut self, previous: Option<Vec<Id>>) -> R<Vec<Id>> {
        let mut has_previous = previous.is_some();
        let mut args_comma = previous.unwrap_or_default();
        let mut args_semi_colon = Vec::new();
        let mut is_semi_colon_separated = false;
        self.input.save();
        loop {
            if has_previous {
                has_previous = false;
            } else {
                let Some(mut value) = first!(
                    self.detached_ruleset()?,
                    self.assignment()?,
                    self.expression()?
                ) else {
                    break;
                };
                if self.s.t.is_expression(value) {
                    let nodes = self.s.t.list_of(value);
                    if nodes.len() == 1 {
                        value = nodes[0];
                    }
                }
                args_comma.push(value);
            }
            if self.input.char(b',') {
                continue;
            }
            if self.input.char(b';') || is_semi_colon_separated {
                is_semi_colon_separated = true;
                let value = self.s.t.value(std::mem::take(&mut args_comma));
                args_semi_colon.push(value);
            }
        }
        self.input.forget();
        Ok(if is_semi_colon_separated {
            args_semi_colon
        } else {
            args_comma
        })
    }

    fn literal(&mut self) -> R<Option<Id>> {
        Ok(first!(
            self.dimension()?,
            self.color()?,
            self.quoted(false)?,
            self.unicode_descriptor()
        ))
    }

    fn assignment(&mut self) -> R<Option<Id>> {
        self.input.save();
        // \w+(?=\s?=)
        let mut end = self.input.i;
        while is_word_char(self.input.at(end)) {
            end += 1;
        }
        let at = self.input.at(end);
        if end == self.input.i
            || !(at == 0x3D
                || (at >= 0 && is_space(at as u32) && self.input.at(self.input.step(end)) == 0x3D))
        {
            self.input.restore(None)?;
            return Ok(None);
        }
        let key = self.input.take(end);
        if !self.input.char(b'=') {
            self.input.restore(None)?;
            return Ok(None);
        }
        let Some(value) = self.entity()? else {
            self.input.restore(None)?;
            return Ok(None);
        };
        self.input.forget();
        Ok(Some(self.s.t.assignment(&key, value)))
    }

    fn url(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        self.input.auto_comment_absorb = false;
        if !self.input.str("url(") {
            self.input.auto_comment_absorb = true;
            return Ok(None);
        }
        let mut value = first!(self.quoted(false)?, self.variable()?, self.property());
        if value.is_none() {
            // (?:(?:\\[()'"])|[^()'"])+
            let is_delimiter = |c: i32| c == 0x28 || c == 0x29 || c == 0x27 || c == 0x22;
            let mut end = self.input.i;
            while end < self.input.len() {
                let c = self.input.at(end);
                if c == 0x5C && is_delimiter(self.input.at(end + 1)) {
                    end += 2;
                } else if is_delimiter(c) {
                    break;
                } else {
                    end += 1;
                }
            }
            let text = if end > self.input.i {
                self.input.take(end)
            } else {
                String::new()
            };
            // Text with interpolation is an escaped Quoted (without a quote),
            // so both spellings resolve identically.
            value = Some(if interpolation::has_interpolation(&text) {
                self.s
                    .t
                    .quoted("", &text, true, self.at_index(index), self.info())
            } else {
                self.s.t.anonymous(Val::Str(text), Some(index), None)
            });
        }
        self.input.auto_comment_absorb = true;
        self.expect_char(b')')?;
        let value = value.unwrap_or_default();
        Ok(Some(self.s.t.url(
            value,
            self.at_index(index),
            self.info(),
            false,
        )))
    }

    fn variable(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        self.input.save();
        let Some(end) = self.variable_end(index) else {
            self.input.restore(None)?;
            return Ok(None);
        };
        let name = self.input.take(end);
        self.warn_variable_name(&name, index);
        let before = self.input.char_before(self.input.i);
        if (self.input.peek_char(b'(') || self.input.peek_char(b'['))
            && !(before >= 0 && is_space(before as u32))
        {
            // this may be a VariableCall lookup
            if let Some(result) = self.variable_call(Some(name.clone()))? {
                self.input.forget();
                return Ok(Some(result));
            }
        }
        self.input.forget();
        Ok(Some(self.s.t.variable(
            &name,
            self.at_index(index),
            self.info(),
        )))
    }

    fn variable_curly(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        if !self.input.peek_char(b'@') {
            return Ok(None);
        }
        self.input.save();
        let end = if self.input.at(index + 1) == 0x7B {
            self.name_end(index + 2)
        } else {
            index + 2
        };
        if end == index + 2 {
            self.input.restore(None)?;
            return Ok(None);
        }
        let name = self.slice(index + 2, end);
        self.input.advance(end - index);
        let lookups = self.rule_lookups()?;
        if !self.input.char(b'}') {
            self.input.restore(None)?;
            return Ok(None);
        }
        self.input.forget();
        self.warn_variable_name(&name, index);
        let at = self.at_index(index);
        let info = self.info();
        let Some(lookups) = lookups else {
            return Ok(Some(self.s.t.variable(&format!("@{name}"), at, info)));
        };
        let call = self
            .s
            .t
            .variable_call(&format!("@{name}"), at, info.clone());
        Ok(Some(self.s.t.namespace_value(call, lookups, at, info)))
    }

    fn property(&mut self) -> Option<Id> {
        let index = self.input.i;
        if !self.input.peek_char(b'$') {
            return None;
        }
        let end = self.name_end(index + 1);
        if end == index + 1 {
            return None;
        }
        let name = self.input.take(end);
        Some(self.s.t.property(&name, self.at_index(index), self.info()))
    }

    fn color(&mut self) -> R<Option<Id>> {
        self.input.save();
        if self.input.peek_char(b'#') {
            let start = self.input.i + 1;
            let mut count = 0;
            while count < 8 && is_hex_digit(self.input.at(start + count)) {
                count += 1;
            }
            if count >= 3 {
                if count < 8 {
                    count = if count >= 6 {
                        6
                    } else if count > 4 {
                        4
                    } else {
                        count
                    };
                }
                let next = self.input.at(start + count);
                if !is_word_char(next) && next != 0x2E && next != 0x23 && next != 0x5B {
                    let text = self.input.take(start + count);
                    self.input.forget();
                    return Ok(Some(self.s.t.color_hex(&text[1..], Some(text.clone()))));
                }
                self.input.advance(count + 2);
            }
        }
        self.input.restore(None)?;
        Ok(None)
    }

    fn color_keyword(&mut self) -> R<Option<Id>> {
        let start = self.input.i;
        if !is_name_char(self.input.at(start)) || is_digit(self.input.at(start)) {
            return Ok(None);
        }
        let end = self.name_end(start + 1);
        if end == start + 1 {
            return Ok(None);
        }
        self.input.save();
        let auto_comment_absorb = self.input.auto_comment_absorb;
        self.input.auto_comment_absorb = false;
        let keyword = self.input.take(end);
        self.input.auto_comment_absorb = auto_comment_absorb;
        self.input.restore(None)?;
        let color = self.s.t.color_from_keyword(&keyword);
        if color.is_some() {
            self.input.str(&keyword);
        }
        Ok(color)
    }

    fn dimension(&mut self) -> R<Option<Id>> {
        if self.input.peek_not_numeric() {
            return Ok(None);
        }
        let start = self.input.i;
        let sign = self.input.at(start);
        let digits = if sign == 0x2B || sign == 0x2D {
            start + 1
        } else {
            start
        };
        let mut end = self.digits_end(digits);
        let is_integer = !(self.input.at(end) == 0x2E && is_digit(self.input.at(end + 1)));
        if !is_integer {
            end = self.digits_end(end + 1);
        } else if end == digits {
            return Ok(None);
        }
        let value = if is_integer && end - digits <= 15 {
            let mut number: i64 = 0;
            for i in digits..end {
                number = number * 10 + (self.input.at(i) - 0x30) as i64;
            }
            if sign == 0x2D {
                -(number as f64)
            } else {
                number as f64
            }
        } else {
            self.slice(start, end).parse::<f64>().unwrap_or(f64::NAN)
        };
        let mut unit_end = end;
        if self.input.at(end) == 0x25 {
            unit_end += 1;
        } else {
            while is_letter(self.input.at(unit_end)) || self.input.at(unit_end) == 0x5F {
                unit_end += 1;
            }
        }
        let unit = if unit_end == end {
            Unit::default()
        } else {
            Unit::new(Some(vec![self.slice(end, unit_end)]), None, None)
        };
        self.input.advance(unit_end - start);
        Ok(Some(self.s.t.dimension(value, unit)?))
    }

    fn unicode_descriptor(&mut self) -> Option<Id> {
        if !self.input.peek_char(b'U') {
            return None;
        }
        // U\+[0-9a-fA-F?]+(-[0-9a-fA-F?]+)?
        let i = self.input.i;
        let is_range_char = |c: i32| is_hex_digit(c) || c == 0x3F;
        if self.input.at(i + 1) != 0x2B {
            return None;
        }
        let mut end = i + 2;
        while is_range_char(self.input.at(end)) {
            end += 1;
        }
        if end == i + 2 {
            return None;
        }
        if self.input.at(end) == 0x2D && is_range_char(self.input.at(end + 1)) {
            end += 1;
            while is_range_char(self.input.at(end)) {
                end += 1;
            }
        }
        let text = self.input.take(end);
        Some(self.s.t.unicode_descriptor(&text))
    }

    fn javascript(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        self.input.save();
        let escape = self.input.char(b'~');
        if !self.input.char(b'`') {
            self.input.restore(None)?;
            return Ok(None);
        }
        let i = self.input.i;
        let end = if i <= self.input.len() {
            self.input.text[i..].find('`').map(|p| p + i)
        } else {
            None
        };
        if let Some(end) = end {
            self.deprecated(
                "js-eval",
                "Inline JavaScript evaluation (backtick expressions) is deprecated and will be removed in Less 5.x. \
                 Use Less functions or custom plugins instead.",
                index,
            );
            let code = self.slice(i, end);
            self.input.advance(end + 1 - i);
            self.input.forget();
            return Ok(Some(self.s.t.javascript(
                &code,
                escape,
                self.at_index(index),
                self.info(),
            )));
        }
        self.input.restore(Some("invalid javascript definition"))?;
        Ok(None)
    }

    fn variable_definition(&mut self) -> Option<String> {
        let start = self.input.i;
        if !self.input.peek_char(b'@') {
            return None;
        }
        let end = self.name_end(start + 1);
        if end == start + 1 {
            return None;
        }
        let colon = self.spaces_end(end);
        if self.input.at(colon) != 0x3A {
            return None;
        }
        let name = self.slice(start, end);
        let length = colon + 1 - start;
        self.input.advance(length);
        self.warn_variable_name(&name, self.input.i - length);
        Some(name)
    }

    fn variable_call(&mut self, parsed_name: Option<String>) -> R<Option<Id>> {
        let index = self.input.i;
        let in_value = parsed_name.is_some();
        let mut name = parsed_name;
        let mut is_call = false;
        self.input.save();
        if name.is_none() && self.input.peek_char(b'@') {
            // (@[\w-]+)(\(\s*\))?
            let mut end = self.name_end(index + 1);
            if end > index + 1 {
                name = Some(self.slice(index, end));
                if self.input.at(end) == 0x28 {
                    let close = self.spaces_end(end + 1);
                    if self.input.at(close) == 0x29 {
                        is_call = close == end + 1;
                        end = close + 1;
                    }
                }
                self.input.advance(end - index);
            }
        }
        let Some(name) = name else {
            self.input.restore(None)?;
            return Ok(None);
        };
        let lookups = self.rule_lookups()?;
        if lookups.is_none() && !is_call {
            if in_value {
                self.input.str("()");
            }
            self.input
                .restore(Some("Missing '[...]' lookup in variable call"))?;
            return Ok(None);
        }
        if !in_value {
            self.warn_variable_name(&name, index);
        }
        let call = self.s.t.variable_call(&name, Some(index), self.info());
        let is_statement = !in_value && self.end();
        self.input.forget();
        if is_statement {
            return Ok(Some(call));
        }
        let info = self.info();
        Ok(Some(self.s.t.namespace_value(
            call,
            lookups.unwrap_or_default(),
            Some(index),
            info,
        )))
    }

    /// `(!?all)(?=\s*(\)|,))`: the option of an extend.
    fn extend_all(&mut self) -> Option<String> {
        let i = self.input.i;
        let start = if self.input.at(i) == 0x21 { i + 1 } else { i };
        if !self
            .input
            .text
            .get(start..)
            .is_some_and(|t| t.starts_with("all"))
        {
            return None;
        }
        let end = start + 3;
        let next = self.spaces_end(end);
        let c = self.input.at(next);
        if c != 0x29 && c != 0x2C {
            return None;
        }
        Some(self.input.take(end))
    }

    fn extend(&mut self, is_rule: bool) -> R<Option<Vec<Id>>> {
        let index = self.input.i;
        if !self
            .input
            .str(if is_rule { "&:extend(" } else { ":extend(" })
        {
            return Ok(None);
        }
        let mut extend_list = Vec::new();
        loop {
            let mut option;
            let mut elements = Vec::new();
            loop {
                option = self.extend_all();
                if option.is_some() {
                    break;
                }
                let Some(e) = self.element()? else {
                    break;
                };
                if !elements.is_empty() {
                    let combinator = self.s.t.element_combinator(e).unwrap_or(e);
                    if !self.s.t.text_of(combinator).is_empty() {
                        self.warn(
                            "Targeting complex selectors can have unexpected behavior, and this behavior may change in the future.",
                            index,
                        );
                    }
                }
                elements.push(e);
            }
            if elements.is_empty() {
                return self.error("Missing target selector for :extend().");
            }
            let selector = self.s.t.selector_of(elements);
            let at = self.at_index(index);
            let info = self.info();
            extend_list.push(self.s.t.extend_new(selector, option, at, info));
            if !self.input.char(b',') {
                break;
            }
        }
        if !self.input.char(b')') {
            return self.error("unexpected token");
        }
        if is_rule && !self.input.char(b';') {
            return self.error("unexpected token");
        }
        Ok(Some(extend_list))
    }

    // Mixins

    /// `_mixinCall(inValue:, getLookup:)`; `get_lookup` is upstream's
    /// nullable flag.
    fn mixin_call(&mut self, in_value: bool, get_lookup: Option<bool>) -> R<Option<Id>> {
        let index = self.input.i;
        if !self.input.peek_char(b'.') && !self.input.peek_char(b'#') {
            return Ok(None);
        }
        self.input.save(); // stop us absorbing part of an invalid selector
        if let Some(elements) = self.mixin_elements() {
            let mut args = None;
            let mut lookups = None;
            let mut important = false;
            let mut has_parens = false;
            let parens_index = self.input.i;
            let parens_whitespace = self.input.is_whitespace_back(1);
            if self.input.char(b'(') {
                args = Some(self.mixin_args(true)?.0);
                self.expect_char(b')')?;
                has_parens = true;
                if parens_whitespace {
                    self.deprecated(
                        "mixin-call-whitespace",
                        "Whitespace between a mixin name and parentheses for a mixin call is deprecated",
                        parens_index,
                    );
                }
            }
            if get_lookup != Some(false) {
                lookups = self.rule_lookups()?;
            }
            // Without them it isn't a valid in-value mixin call
            if lookups.is_none() && (get_lookup == Some(true) || (in_value && !has_parens)) {
                self.input.restore(None)?;
                return Ok(None);
            }
            if !in_value && self.important().is_some() {
                important = true;
            }
            if in_value || self.end() {
                self.input.forget();
                let at = self.at_index(index);
                let info = self.info();
                let mixin = self.s.t.mixin_call(
                    Some(elements.clone()),
                    args,
                    at,
                    info,
                    lookups.is_none() && important,
                );
                for element in &elements {
                    let value = self.s.t.n(*element).value.clone();
                    let own = self.s.t.n(*element).own_index.unwrap_or(0);
                    self.warn_dash_only_mixin_name(&value, own - self.current_index);
                }
                if let Some(lookups) = lookups {
                    return Ok(Some(self.s.t.namespace_value(mixin, lookups, None, None)));
                }
                if !has_parens {
                    self.deprecated(
                        "mixin-call-no-parens",
                        "Calling a mixin without parentheses is deprecated",
                        parens_index,
                    );
                }
                return Ok(Some(mixin));
            }
        }
        self.input.restore(None)?;
        Ok(None)
    }

    fn mixin_name_end(&self) -> Option<usize> {
        if !self.input.peek_char(b'.') && !self.input.peek_char(b'#') {
            return None;
        }
        let end = self.escaped_name_end(self.input.i + 1, false);
        if end == self.input.i + 1 {
            None
        } else {
            Some(end)
        }
    }

    fn mixin_elements(&mut self) -> Option<Vec<Id>> {
        let mut elements: Option<Vec<Id>> = None;
        let mut combinator: Option<&str> = None;
        loop {
            let index = self.input.i;
            let Some(end) = self.mixin_name_end() else {
                return elements;
            };
            let name = self.input.take(end);
            let c = self.s.t.combinator(combinator);
            let at = self.at_index(index);
            let info = self.info();
            let element = self.s.t.element(c, Val::Str(name), false, at, info);
            elements.get_or_insert_with(Vec::new).push(element);
            combinator = if self.input.char(b'>') {
                Some(">")
            } else {
                None
            };
        }
    }

    fn mixin_args(&mut self, is_call: bool) -> R<(Vec<MixinArg>, bool)> {
        let mut variadic = false;
        let mut expressions: Vec<Id> = Vec::new();
        let mut args_semi_colon: Vec<MixinArg> = Vec::new();
        let mut args_comma: Vec<MixinArg> = Vec::new();
        let mut is_semi_colon_separated = false;
        let mut expression_contains_named = false;
        let mut name: Option<String> = None;
        let mut expand = false;
        let mut has_separator = true;
        self.input.save();
        loop {
            let arg = if is_call {
                first!(self.detached_ruleset()?, self.expression()?)
            } else {
                self.input.comment_store.clear();
                if self.input.str("...") {
                    variadic = true;
                    if self.input.char(b';') {
                        is_semi_colon_separated = true;
                    }
                    let list = if is_semi_colon_separated {
                        &mut args_semi_colon
                    } else {
                        &mut args_comma
                    };
                    list.push(MixinArg {
                        variadic: true,
                        ..MixinArg::default()
                    });
                    break;
                }
                first!(
                    self.variable()?,
                    self.property(),
                    self.literal()?,
                    self.keyword()?,
                    self.mixin_call(true, None)?,
                )
            };
            let Some(arg) = arg else {
                break;
            };
            if !has_separator {
                break;
            }
            let mut own_name: Option<String> = None;
            if self.s.t.is_expression(arg) {
                // throwAwayComments
                let nodes: Vec<Id> = self
                    .s
                    .t
                    .list_of(arg)
                    .into_iter()
                    .filter(|n| !self.s.t.is_comment(*n))
                    .collect();
                self.s.t.m(arg).value = Val::List(nodes);
            }
            let mut value = Some(arg);
            let mut single = None;
            if !is_call {
                single = Some(arg);
            } else if self.s.t.is_expression(arg) {
                let nodes = self.s.t.list_of(arg);
                if nodes.len() == 1 {
                    single = Some(nodes[0]);
                }
            }
            let single_name = single.and_then(|single| match &self.s.t.n(single).kind {
                Kind::Variable { name, .. } | Kind::Property { name, .. } => Some(name.clone()),
                _ => None,
            });
            if let Some(own_variable) = single_name {
                if self.input.char(b':') {
                    if !expressions.is_empty() {
                        if is_semi_colon_separated {
                            return self.error("Cannot mix ; and , as delimiter types");
                        }
                        expression_contains_named = true;
                    }
                    value = first!(self.detached_ruleset()?, self.expression()?);
                    if value.is_none() {
                        if is_call {
                            return self.error("could not understand value for named argument");
                        }
                        self.input.restore(None)?;
                        return Ok((Vec::new(), variadic));
                    }
                    own_name = Some(own_variable.clone());
                    name = Some(own_variable);
                } else if self.input.str("...") {
                    if !is_call {
                        variadic = true;
                        if self.input.char(b';') {
                            is_semi_colon_separated = true;
                        }
                        let list = if is_semi_colon_separated {
                            &mut args_semi_colon
                        } else {
                            &mut args_comma
                        };
                        list.push(MixinArg {
                            name: Some(own_variable),
                            variadic: true,
                            ..MixinArg::default()
                        });
                        break;
                    }
                    expand = true;
                } else if !is_call {
                    own_name = Some(own_variable.clone());
                    name = Some(own_variable);
                    value = None;
                }
            }
            if let Some(value) = value {
                expressions.push(value);
            }
            args_comma.push(MixinArg {
                name: own_name,
                value,
                expand,
                variadic: false,
            });
            if self.input.char(b',') {
                has_separator = true;
                continue;
            }
            has_separator = self.input.char(b';');
            if has_separator || is_semi_colon_separated {
                if expression_contains_named {
                    return self.error("Cannot mix ; and , as delimiter types");
                }
                is_semi_colon_separated = true;
                if expressions.len() > 1 {
                    value = Some(self.s.t.value(expressions.clone()));
                }
                args_semi_colon.push(MixinArg {
                    name: name.take(),
                    value,
                    expand,
                    variadic: false,
                });
                expressions.clear();
                expression_contains_named = false;
            }
        }
        self.input.forget();
        Ok((
            if is_semi_colon_separated {
                args_semi_colon
            } else {
                args_comma
            },
            variadic,
        ))
    }

    fn closes_before_block(&self) -> bool {
        for &c in self
            .input
            .text
            .as_bytes()
            .get(self.input.i..)
            .unwrap_or(&[])
        {
            if c == b'{' {
                return false;
            }
            if c == b'}' {
                return true;
            }
        }
        false
    }

    fn mixin_definition(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let Some(name_end) = self.mixin_name_end() else {
            return Ok(None);
        };
        let parens = self.spaces_end(name_end);
        if self.input.at(parens) != 0x28 || self.closes_before_block() {
            return Ok(None);
        }
        self.input.save();
        let name = self.slice(index, name_end);
        self.input.advance(parens + 1 - index);
        let (params, variadic) = self.mixin_args(false)?;
        // .mixincall("@{a}"); looks a bit like a mixin definition.., so we
        // have to be nice and restore
        if !self.input.char(b')') {
            self.input.restore(Some("Missing closing ')'"))?;
            return Ok(None);
        }
        self.input.comment_store.clear();
        let mut condition = None;
        if self.input.str("when") {
            // Guard
            condition = match self.conditions()? {
                Some(c) => Some(c),
                None => return self.error("expected condition"),
            };
        }
        let Some(rules) = self.block()? else {
            self.input.restore(None)?;
            return Ok(None);
        };
        self.input.forget();
        self.warn_dash_only_mixin_name(&Val::Str(name.clone()), index);
        Ok(Some(self.s.t.mixin_definition(
            Some(&name),
            params,
            Some(rules),
            condition,
            variadic,
            None,
            None,
        )))
    }

    fn rule_lookups(&mut self) -> R<Option<Vec<String>>> {
        if !self.input.peek_char(b'[') {
            return Ok(None);
        }
        let mut lookups = Vec::new();
        loop {
            self.input.save();
            let Some(rule) = self.lookup_value()? else {
                self.input.restore(None)?;
                break;
            };
            lookups.push(rule);
            self.input.forget();
        }
        Ok(if lookups.is_empty() {
            None
        } else {
            Some(lookups)
        })
    }

    fn lookup_value(&mut self) -> R<Option<String>> {
        self.input.save();
        if !self.input.char(b'[') {
            self.input.restore(None)?;
            return Ok(None);
        }
        let i = self.input.i;
        let mut end = i;
        while end < i + 2 && (self.input.at(end) == 0x40 || self.input.at(end) == 0x24) {
            end += 1;
        }
        end = self.name_end(end);
        let name = if end > i {
            self.input.take(end)
        } else {
            String::new()
        };
        if !self.input.char(b']') {
            self.input.restore(None)?;
            return Ok(None);
        }
        self.input.forget();
        Ok(Some(name))
    }

    fn entity(&mut self) -> R<Option<Id>> {
        Ok(first!(
            self.comment(),
            self.literal()?,
            self.variable()?,
            self.url()?,
            self.property(),
            self.call()?,
            self.keyword()?,
            self.mixin_call(true, None)?,
            self.javascript()?,
        ))
    }

    fn end(&mut self) -> bool {
        self.input.char(b';') || self.input.peek_char(b'}')
    }

    fn ie_alpha(&mut self) -> R<Option<Id>> {
        // `opacity=`, case-insensitively.
        let i = self.input.i;
        if !self
            .input
            .text
            .get(i..i + 8)
            .is_some_and(|t| t.eq_ignore_ascii_case("opacity="))
        {
            return Ok(None);
        }
        self.input.advance(8);
        let end = self.digits_end(self.input.i);
        let value = if end > self.input.i {
            self.input.take(end)
        } else {
            let Some(variable) = self.variable()? else {
                return self.error("Could not parse alpha");
            };
            match &self.s.t.n(variable).kind {
                Kind::Variable { name, .. } => format!("@{{{}}}", &name[1..]),
                _ => return js_undefined("slice"),
            }
        };
        self.expect_char(b')')?;
        Ok(Some(self.s.t.quoted(
            "",
            &format!("alpha(opacity={value})"),
            true,
            None,
            None,
        )))
    }

    fn percentage_end(&self) -> Option<usize> {
        let i = self.input.i;
        let mut end = self.digits_end(i);
        if end == i {
            return None;
        }
        if self.input.at(end) == 0x2E && is_digit(self.input.at(end + 1)) {
            end = self.digits_end(end + 1);
        }
        if self.input.at(end) == 0x25 {
            Some(end + 1)
        } else {
            None
        }
    }

    fn simple_selector_end(&self) -> Option<usize> {
        let mut start = self.input.i;
        let c = self.input.at(start);
        if c == 0x2E || c == 0x23 {
            start += 1;
        } else {
            while self.input.at(start) == 0x3A {
                start += 1;
            }
        }
        let end = self.escaped_name_end(start, true);
        if end == start { None } else { Some(end) }
    }

    fn plain_parens_end(&self) -> Option<usize> {
        if !self.input.peek_char(b'(') {
            return None;
        }
        let mut end = self.input.i + 1;
        loop {
            let c = self.input.at(end);
            if c == 0x29 {
                return if end == self.input.i + 1 {
                    None
                } else {
                    Some(end + 1)
                };
            }
            if c == -1 || c == 0x26 || c == 0x28 || c == 0x40 {
                return None;
            }
            end += 1;
        }
    }

    fn element_value(&mut self) -> R<Option<Val>> {
        let end = self.percentage_end().or_else(|| self.simple_selector_end());
        if let Some(end) = end {
            return Ok(Some(Val::Str(self.input.take(end))));
        }
        if self.input.char(b'*') {
            return Ok(Some(Val::Str("*".into())));
        }
        if self.input.char(b'&') {
            return Ok(Some(Val::Str("&".into())));
        }
        if let Some(attribute) = self.attribute()? {
            return Ok(Some(Val::Node(attribute)));
        }
        if let Some(end) = self.plain_parens_end() {
            return Ok(Some(Val::Str(self.input.take(end))));
        }
        let i = self.input.i;
        let c = self.input.at(i);
        if (c == 0x2E || c == 0x23 || c == 0x3A) && self.input.at(i + 1) == 0x40 {
            return Ok(Some(Val::Str(self.input.take(i + 1))));
        }
        Ok(self.variable_curly()?.map(Val::Node))
    }

    fn element(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let combinator = self.combinator();
        let mut e = self.element_value()?;
        if e.is_none() {
            self.input.save();
            if !self.input.char(b'(') {
                self.input.forget();
                return Ok(None);
            }
            let Some(mut selector) = self.selector(false)? else {
                self.input.restore(Some("Missing closing ')'"))?;
                return Ok(None);
            };
            let mut selectors = Vec::new();
            while self.input.char(b',') {
                selectors.push(selector);
                selectors.push(self.s.t.anonymous(Val::Str(",".into()), None, None));
                selector = match self.selector(false)? {
                    Some(s) => s,
                    None => self.s.t.hole(),
                };
            }
            selectors.push(selector);
            if !self.input.char(b')') {
                self.input.restore(Some("Missing closing ')'"))?;
                return Ok(None);
            }
            let inner = if selectors.len() > 1 {
                self.s.t.selector_of(selectors)
            } else {
                selector
            };
            e = Some(Val::Node(self.s.t.paren(inner)));
            self.input.forget();
        }
        let e = e.unwrap_or(Val::Null);
        let is_variable = matches!(e, Val::Node(n) if self.s.t.is_variable(n));
        let at = self.at_index(index);
        let info = self.info();
        Ok(Some(self.s.t.element(combinator, e, is_variable, at, info)))
    }

    fn combinator(&mut self) -> Id {
        let i = self.input.i;
        let c = self.input.at(i);
        if c == 0x2F {
            // \/[a-z]+\/
            let mut end = i + 1;
            while is_letter(self.input.at(end)) {
                end += 1;
            }
            if end > i + 1 && self.input.at(end) == 0x2F {
                let text = self.input.take(end + 1);
                return self.s.t.combinator(Some(&text));
            }
        }
        if c == 0x3E || c == 0x2B || c == 0x7E || c == 0x7C || c == 0x5E {
            let mut text = (c as u8 as char).to_string();
            self.input.i += 1;
            if c == 0x5E && self.input.peek_char(b'^') {
                text = "^^".into();
                self.input.i += 1;
            }
            while self.input.is_whitespace() {
                self.input.i += 1;
            }
            return self.s.t.combinator(Some(&text));
        }
        let space = self.input.is_whitespace_back(1);
        self.s.t.combinator(if space { Some(" ") } else { None })
    }

    fn selector(&mut self, is_less: bool) -> R<Option<Id>> {
        let index = self.input.i;
        let mut elements: Option<Vec<Id>> = None;
        let mut all_extends: Option<Vec<Id>> = None;
        let mut condition: Option<Id> = None;
        let mut c: i32 = -1;
        loop {
            let extend_list = if is_less { self.extend(false)? } else { None };
            let mut e = None;
            let mut is_guard = false;
            if extend_list.is_none() {
                is_guard = is_less && self.input.str("when");
                if !is_guard {
                    e = self.element()?;
                    if e.is_none() {
                        break;
                    }
                }
            }
            if is_guard {
                condition = match self.conditions()? {
                    Some(c) => Some(c),
                    None => return self.error("expected condition"),
                };
            } else if condition.is_some() {
                return self.error("CSS guard can only be used at the end of selector");
            } else if let Some(extend_list) = extend_list {
                all_extends.get_or_insert_with(Vec::new).extend(extend_list);
            } else {
                if all_extends.is_some() {
                    return self.error("Extend can only be used at the end of selector");
                }
                c = self.input.at(self.input.i);
                elements
                    .get_or_insert_with(Vec::new)
                    .push(e.unwrap_or_default());
            }
            if c == 0x7B || c == 0x7D || c == 0x3B || c == 0x2C || c == 0x29 {
                break;
            }
        }
        if let Some(elements) = elements {
            let at = self.at_index(index);
            let info = self.info();
            return Ok(Some(self.s.t.selector_new(
                Some(elements),
                all_extends,
                condition,
                at,
                info,
            )));
        }
        if all_extends.is_some() {
            return self
                .error("Extend must be used to extend a selector, it cannot be used on its own");
        }
        Ok(None)
    }

    fn selectors(&mut self) -> R<Option<Vec<Id>>> {
        let mut selectors: Option<Vec<Id>> = None;
        while let Some(selector) = self.selector(true)? {
            let list = selectors.get_or_insert_with(Vec::new);
            list.push(selector);
            let count = list.len();
            self.input.comment_store.clear();
            let has_condition = self.s.t.selector(selector).condition.is_some();
            if has_condition && count > 1 {
                return self.error("Guards are only currently allowed on a single selector.");
            }
            if !self.input.char(b',') {
                break;
            }
            if has_condition {
                return self.error("Guards are only currently allowed on a single selector.");
            }
            self.input.comment_store.clear();
        }
        Ok(selectors)
    }

    /// `(?:[_A-Za-z0-9\-*]*\|)?(?:[_A-Za-z0-9-]|\\.)+`: the key of an
    /// attribute selector.
    fn attribute_key_end(&self) -> Option<usize> {
        let start = self.input.i;
        let rest = |from: usize| -> Option<usize> {
            let mut end = from;
            loop {
                let c = self.input.at(end);
                if is_name_char(c) {
                    end += 1;
                } else if c == 0x5C {
                    let next = self.input.at(end + 1);
                    if next == -1
                        || next == 0x0A
                        || next == 0x0D
                        || next == 0x2028
                        || next == 0x2029
                    {
                        break;
                    }
                    end = self.input.step(end + 1);
                } else {
                    break;
                }
            }
            if end > from { Some(end) } else { None }
        };
        let mut prefix = start;
        while is_name_char(self.input.at(prefix)) || self.input.at(prefix) == 0x2A {
            prefix += 1;
        }
        if self.input.at(prefix) == 0x7C
            && let Some(end) = rest(prefix + 1)
        {
            return Some(end);
        }
        rest(start)
    }

    fn attribute(&mut self) -> R<Option<Id>> {
        if !self.input.char(b'[') {
            return Ok(None);
        }
        let key = match self.variable_curly()? {
            Some(node) => Val::Node(node),
            None => match self.attribute_key_end() {
                Some(end) => Val::Str(self.input.take(end)),
                None => return self.error("unexpected token"),
            },
        };
        // [|~*$^]?=
        let i = self.input.i;
        let c = self.input.at(i);
        let op_end =
            if matches!(c, 0x7C | 0x7E | 0x2A | 0x24 | 0x5E) && self.input.at(i + 1) == 0x3D {
                Some(i + 2)
            } else if c == 0x3D {
                Some(i + 1)
            } else {
                None
            };
        let op = op_end.map(|end| self.input.take(end));
        let mut value = Val::Null;
        let mut cif = None;
        if op.is_some() {
            value = match self.quoted(false)? {
                Some(q) => Val::Node(q),
                None => {
                    let i = self.input.i;
                    let digits = self.digits_end(i);
                    let end = if digits > i && self.input.at(digits) == 0x25 {
                        digits + 1
                    } else {
                        self.name_end(i)
                    };
                    if end > i {
                        Val::Str(self.input.take(end))
                    } else {
                        self.variable_curly()?.map_or(Val::Null, Val::Node)
                    }
                }
            };
            if !value.is_null() && matches!(self.input.at(self.input.i), 0x69 | 0x49 | 0x73 | 0x53)
            {
                let i = self.input.i;
                cif = Some(self.input.take(i + 1));
            }
        }
        self.expect_char(b']')?;
        Ok(Some(self.s.t.attribute(key, op, value, cif)))
    }

    fn block(&mut self) -> R<Option<Vec<Id>>> {
        if !self.input.char(b'{') {
            return Ok(None);
        }
        let content = self.primary()?;
        Ok(if self.input.char(b'}') {
            Some(content)
        } else {
            None
        })
    }

    fn block_ruleset(&mut self) -> R<Option<Id>> {
        let Some(block) = self.block()? else {
            return Ok(None);
        };
        Ok(Some(self.s.t.ruleset_new(None, Some(block), false)))
    }

    fn detached_ruleset(&mut self) -> R<Option<Id>> {
        self.input.save();
        let mut params = None;
        if (self.input.peek_char(b'.') || self.input.peek_char(b'#'))
            && self.input.at(self.input.i + 1) == 0x28
        {
            self.input.advance(2);
            params = Some(self.mixin_args(false)?);
            if !self.input.char(b')') {
                self.input.restore(None)?;
                return Ok(None);
            }
        }
        let Some(ruleset) = self.block_ruleset()? else {
            self.input.restore(None)?;
            return Ok(None);
        };
        self.input.forget();
        if let Some((args, variadic)) = params {
            return Ok(Some(self.s.t.mixin_definition(
                None,
                args,
                None,
                None,
                variadic,
                None,
                Some(ruleset),
            )));
        }
        Ok(Some(self.s.t.detached_ruleset(Some(ruleset), None)))
    }

    fn ruleset(&mut self) -> R<Option<Id>> {
        self.input.save();
        let debug_info = if self.cx.dump_line_numbers.is_none() {
            None
        } else {
            Some(self.debug_info(self.input.i))
        };
        let selectors = self.selectors()?;
        let rules = if selectors.is_some() {
            self.block()?
        } else {
            None
        };
        let Some(rules) = rules else {
            self.input.restore(None)?;
            return Ok(None);
        };
        self.input.forget();
        let ruleset = self
            .s
            .t
            .ruleset_new(selectors, Some(rules), self.cx.strict_imports);
        self.s.t.ruleset_mut(ruleset).debug_info = debug_info;
        Ok(Some(ruleset))
    }

    fn declaration(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let c = self.input.at(index);
        if c == 0x2E || c == 0x23 || c == 0x26 || c == 0x3A {
            return Ok(None);
        }
        self.input.save();
        let mut name = match self.variable_definition() {
            Some(n) => DeclName::Str(n),
            None => match self.rule_property()? {
                Some(nodes) => DeclName::Nodes(nodes),
                None => {
                    self.input.restore(None)?;
                    return Ok(None);
                }
            },
        };
        let is_variable = matches!(name, DeclName::Str(_));
        let mut value = None;
        let mut important = None;
        let mut merge = None;
        if is_variable {
            value = self.detached_ruleset()?;
        }
        let has_detached_ruleset = value.is_some();
        self.input.comment_store.clear();
        if value.is_none() {
            // a name returned by `rule_property` is always a list of the form
            // [node-1, ..., node-n, ""] or [node-1, ..., node-n, "+"]
            let mut first_text: Option<String> = None;
            if let DeclName::Nodes(nodes) = &mut name {
                if nodes.len() > 1 {
                    let last = nodes.pop().unwrap_or_default();
                    merge = Some(self.s.t.text_of(last).to_string());
                }
                if let Some(&first) = nodes.first()
                    && let Some(text) = self.s.t.n(first).value.str()
                {
                    first_text = Some(text.to_string());
                }
            }
            // Custom property values get permissive parsing
            if first_text.is_some_and(|f| f.starts_with("--")) {
                value = if self.input.char(b';') {
                    Some(self.s.t.anonymous(Val::Str(String::new()), None, None))
                } else {
                    self.permissive_value(&|c| c == 0x3B || c == 0x7D, false)?
                };
            } else {
                // Try to store values as anonymous; if we need the value later
                // we'll re-parse it in ruleset.parseValue
                value = self.anonymous_value();
            }
            if let Some(value) = value {
                self.input.forget();
                // anonymous values absorb the end ';' which is required for them to work
                let at = self.at_index(index);
                let info = self.info();
                return Ok(Some(
                    self.s
                        .t
                        .declaration(name, value, None, merge, at, info, false, None),
                ));
            }
            value = self.value()?;
            if value.is_some() {
                important = self.important();
            } else if is_variable {
                value = self.permissive_value(&|c| c == 0x3B, false)?;
            }
        }
        if let Some(value) = value
            && (self.end() || has_detached_ruleset)
        {
            self.input.forget();
            let at = self.at_index(index);
            let info = self.info();
            return Ok(Some(self.s.t.declaration(
                name,
                value,
                important.as_deref(),
                merge,
                at,
                info,
                false,
                None,
            )));
        }
        self.input.restore(None)?;
        Ok(None)
    }

    fn anonymous_value(&mut self) -> Option<Id> {
        let index = self.input.i;
        let mut end = index;
        loop {
            match self.input.at(end) {
                0x3B => {
                    let text = self.slice(index, end);
                    self.input.advance(end + 1 - index);
                    let at = self.at_index(index);
                    return Some(self.s.t.anonymous(Val::Str(text), at, None));
                }
                -1 | 0x2E | 0x23 | 0x40 | 0x24 | 0x2B | 0x2F | 0x27 | 0x22 | 0x2A | 0x60 | 0x28
                | 0x7B | 0x7D | 0x2D => return None,
                _ => {}
            }
            end += 1;
        }
    }

    fn permissive_value(
        &mut self,
        is_end: &dyn Fn(i32) -> bool,
        is_prelude: bool,
    ) -> R<Option<Id>> {
        let index = self.input.i;
        let mut result = Vec::new();
        if is_end(self.input.at(self.input.i)) {
            return Ok(None);
        }
        let mut values = Vec::new();
        loop {
            let mut e = self.comment();
            if let Some(e) = e {
                values.push(e);
                continue;
            }
            // In an at-rule prelude, `@{var}` interpolation is the supported
            // form; consume it here so its `{` is not mistaken for a block.
            e = if is_prelude {
                self.at_rule_entity()?
            } else {
                self.entity()?
            };
            if let Some(e) = e {
                values.push(e);
            }
            if self.input.peek_char(b',') {
                let at = self.input.i;
                values.push(self.s.t.anonymous(Val::Str(",".into()), Some(at), None));
                self.input.char(b',');
            }
            if e.is_none() {
                break;
            }
        }
        let done = is_end(self.input.at(self.input.i));
        if !values.is_empty() {
            let expression = self.s.t.expression(values, None);
            if done {
                return Ok(Some(expression));
            }
            result.push(expression);
            // Preserve space before parseUntil as it will not
            if self.input.at_back(1) == 0x20 {
                result.push(self.s.t.anonymous(Val::Str(" ".into()), Some(index), None));
            }
        }
        self.input.save();
        let Some(raw) = self.input.parse_until(is_end, is_prelude) else {
            self.input.restore(None)?;
            return Ok(None);
        };
        let (groups, bare_variable_index) = match raw {
            RawText::Missing(expected) => {
                return self.error_at(format!("Expected '{expected}'"), "Parse", None);
            }
            RawText::Found {
                groups,
                bare_variable_index,
            } => (groups, bare_variable_index),
        };
        if groups.len() == 1 && groups[0] == Group::Text(" ".into()) {
            self.input.forget();
            return Ok(Some(self.s.t.anonymous(
                Val::Str(String::new()),
                Some(index),
                None,
            )));
        }
        // At-rule prelude: the first bare `@var` outside any `(...)` is a
        // structural reference.
        if let Some(bare) = bare_variable_index {
            self.warn_bare_at_rule_variable(bare);
        }
        let count = groups.len();
        for (i, item) in groups.into_iter().enumerate() {
            match item {
                Group::Quoted { quote, text } => {
                    // Treat actual quotes as normal quoted values
                    result.push(
                        self.s
                            .t
                            .quoted(&quote, &text, true, Some(index), self.info()),
                    );
                }
                Group::Text(mut text) => {
                    if i == count - 1 {
                        text = dart_trim(&text).to_string();
                    }
                    if self.has_warnings {
                        self.warn_bare_references(&text, index, is_prelude);
                    }
                    // Treat like quoted values, but replace vars like unquoted expressions
                    let quoted = self.s.t.quoted("'", &text, true, Some(index), self.info());
                    if let Kind::Quoted { loose, .. } = &mut self.s.t.m(quoted).kind {
                        *loose = true;
                    }
                    result.push(quoted);
                }
            }
        }
        self.input.forget();
        Ok(Some(self.s.t.expression(result, Some(true))))
    }

    fn warn_bare_references(&mut self, text: &str, index: usize, is_prelude: bool) {
        let bare_only = interpolation::strip_interpolations(text);
        let has = |sigil: u8| {
            let b = bare_only.as_bytes();
            (0..b.len().saturating_sub(1)).any(|i| b[i] == sigil && is_name_char(b[i + 1] as i32))
        };
        // The variables of at-rule preludes are handled by the caller.
        if !is_prelude && has(b'@') {
            self.deprecated(
                "variable-in-unknown-value",
                "@variable in unknown values will not be evaluated as variables in the future. Use @{variable}",
                index,
            );
        }
        if has(b'$') {
            self.deprecated(
                "property-in-unknown-value",
                "$property in unknown values will not be evaluated as property references in the future. Use ${property}",
                index,
            );
        }
    }

    fn at_rule_with_space(&mut self, name: &str) -> bool {
        if !self.input.peek(name) {
            return false;
        }
        let end = self.spaces_end(self.input.i + name.len());
        if end == self.input.i + name.len() {
            return false;
        }
        self.input.advance(end - self.input.i);
        true
    }

    fn import(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        if !self.at_rule_with_space("@import") {
            return Ok(None);
        }
        let options = self.import_options()?;
        let path = first!(self.quoted(false)?, self.url()?);
        let Some(path) = path else {
            return self.error_at("malformed import statement", "Syntax", Some(index));
        };
        let features = self.media_features(false)?;
        if !self.input.char(b';') {
            return self.error_at(
                "missing semi-colon or unrecognised media features on import",
                "Syntax",
                Some(index),
            );
        }
        let features = features.map(|f| self.s.t.value(f));
        let at = self.at_index(index);
        let info = self.info();
        Ok(Some(self.s.t.import_new(
            Some(path),
            features,
            options,
            at,
            info,
        )))
    }

    fn import_options(&mut self) -> R<ImportOptions> {
        let mut options = ImportOptions::default();
        // list of options, surrounded by parens
        if !self.input.char(b'(') {
            return Ok(options);
        }
        loop {
            let option = [
                "less",
                "css",
                "multiple",
                "once",
                "inline",
                "reference",
                "optional",
            ]
            .into_iter()
            .find(|o| self.input.peek(o));
            let Some(option) = option else {
                break;
            };
            self.input.advance(option.len());
            match option {
                "less" => options.less = Some(true),
                "css" => options.less = Some(false),
                "multiple" => options.multiple = true,
                "once" => options.multiple = false,
                "inline" => options.inline = true,
                "reference" => options.reference = true,
                _ => options.optional = true,
            }
            if !self.input.char(b',') {
                break;
            }
        }
        self.expect_char(b')')?;
        Ok(options)
    }

    fn css_character_end(&self, start: usize) -> Option<usize> {
        let input = &self.input;
        let c = input.at(start);
        if is_word_char(c) || c > 0x7F {
            return Some(input.step(start));
        }
        if c != 0x5C {
            return None;
        }
        let next = input.at(start + 1);
        if next == -1 || next == 0x0A || next == 0x0D || next == 0x0C {
            return None;
        }
        let mut end = start + 1;
        while end < start + 7 && is_hex_digit(input.at(end)) {
            end += 1;
        }
        if end == start + 1 {
            return Some(input.step(end));
        }
        let at = input.at(end);
        Some(if at >= 0 && is_space(at as u32) {
            input.step(end)
        } else {
            end
        })
    }

    fn css_identifier_end(&self) -> Option<usize> {
        let mut end = self.input.i;
        if self.input.at(end) == 0x2D && self.input.at(end + 1) == 0x2D {
            end += 2;
        } else {
            end = self.css_character_end(if self.input.at(end) == 0x2D {
                end + 1
            } else {
                end
            })?;
        }
        loop {
            let next = if self.input.at(end) == 0x2D {
                Some(end + 1)
            } else {
                self.css_character_end(end)
            };
            match next {
                None => return Some(end),
                Some(next) => end = next,
            }
        }
    }

    fn css_keyword(&mut self) -> Option<Id> {
        let end = self.css_identifier_end()?;
        let keyword = self.input.take(end);
        Some(match self.s.t.color_from_keyword(&keyword) {
            Some(color) => color,
            None => self.s.t.keyword(&keyword),
        })
    }

    fn spaced_parens_length(&self) -> Option<usize> {
        let name = self.css_identifier_end()?;
        let end = self.spaces_end(name);
        // The white space may be part of an escape.
        let before = self.input.char_before(end);
        if self.input.at(end) != 0x28 || (end == name && !(before >= 0 && is_space(before as u32)))
        {
            return None;
        }
        Some(end + 1 - self.input.i)
    }

    fn comparison_length(&self) -> Option<usize> {
        let mut last: Option<usize> = None;
        let len = self.input.len();
        let mut i = self.input.i;
        while i < len {
            match self.input.at(i) {
                0x3C..=0x3E => last = Some(i),
                0x29 => break,
                0x28 => {
                    loop {
                        i += 1;
                        if !(i < len && self.input.at(i) != 0x28 && self.input.at(i) != 0x29) {
                            break;
                        }
                    }
                    if self.input.at(i) != 0x29 {
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        last.map(|last| last + 1 - self.input.i)
    }

    fn bare_at_rule_variable(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let variable = self.variable()?;
        if variable.is_some() {
            self.warn_bare_at_rule_variable(index);
        }
        Ok(variable)
    }

    fn media_feature(&mut self, query_in_parens: bool) -> R<Option<Id>> {
        let mut nodes = Vec::new();
        let mut spacing = false;
        self.input.save();
        loop {
            self.input.save();
            if let Some(spaced_parens) = self.spaced_parens_length() {
                self.input.advance(spaced_parens);
                spacing = true;
            }
            self.input.restore(None)?;
            let mut e = first!(
                self.declaration_call()?,
                self.css_keyword(),
                self.keyword()?,
                self.variable_curly()?,
                self.bare_at_rule_variable()?,
                self.mixin_lookup()?,
            );
            if let Some(found) = e {
                nodes.push(found);
                let t = &self.s.t;
                if t.is_variable(found)
                    || (t.is_keyword(found) && is_query_operator(t.text_of(found)))
                {
                    spacing = true;
                }
                continue;
            }
            if !self.input.char(b'(') {
                break;
            }
            let mut closed = false;
            let name = self.property_name();
            let mut query: Option<Id> = None;
            let mut range: Option<Id> = None;
            self.input.save();
            let comparison = if name.is_none() && query_in_parens {
                self.comparison_length()
            } else {
                None
            };
            if let Some(comparison) = comparison {
                self.input.advance(comparison);
                self.input.restore(None)?;
                query = match self.condition(false, false)? {
                    Some(q) => Some(q),
                    None => return js_undefined("rvalue"),
                };
                self.input.save();
                let preparsed = match self.s.t.n(query.unwrap_or_default()).kind {
                    Kind::Condition { rvalue, .. } => Some(rvalue),
                    _ => None,
                };
                range = self.atomic_condition(false, preparsed, false)?;
                if range.is_none() {
                    self.input.restore(None)?;
                }
            } else {
                self.input.restore(None)?;
                self.input.save();
                e = self.value()?;
                if e.is_some() && self.input.char(b')') {
                    closed = true;
                    self.input.forget();
                } else {
                    self.input.restore(None)?;
                    e = self.media_feature(query_in_parens)?;
                }
            }
            if !closed && self.input.char(b')') {
                closed = true;
            }
            if !closed {
                return self.error_at("Missing closing ')'", "Parse", None);
            }
            let paren;
            if let Some(e) = e {
                let inner = match name {
                    None => e,
                    Some(name) => {
                        let at = self.at_index(self.input.i);
                        let info = self.info();
                        self.s.t.declaration(
                            DeclName::Str(name),
                            e,
                            None,
                            None,
                            at,
                            info,
                            true,
                            None,
                        )
                    }
                };
                paren = self.s.t.paren(inner);
                if !spacing {
                    self.s.t.m(paren).no_spacing = Some(true);
                }
                spacing = false;
            } else {
                if query.is_none() && name.is_none() {
                    return self.error("badly formed media feature definition");
                }
                let (op, lvalue, rvalue, own_index) =
                    match query.map(|q| (self.s.t.n(q).kind.clone(), q)) {
                        Some((
                            Kind::Condition {
                                op, lvalue, rvalue, ..
                            },
                            q,
                        )) => (op, Some(lvalue), Some(rvalue), self.s.t.n(q).own_index),
                        _ => (String::new(), None, None, None),
                    };
                let (op2, rvalue2) = match range.map(|r| self.s.t.n(r).kind.clone()) {
                    Some(Kind::Condition { op, rvalue, .. }) => (Some(op), Some(rvalue)),
                    _ => (None, None),
                };
                let query = self
                    .s
                    .t
                    .query_in_parens(&op, lvalue, rvalue, op2, rvalue2, own_index);
                paren = self.s.t.paren(query);
                if !spacing {
                    self.s.t.m(paren).no_spacing = Some(true);
                }
            }
            nodes.push(paren);
        }
        self.input.forget();
        if nodes.is_empty() {
            return Ok(None);
        }
        let expression = self.s.t.expression(nodes.clone(), None);
        let t = &self.s.t;
        if nodes.len() == 2
            && (t.is_keyword(nodes[0]) || t.is_variable(nodes[0]))
            && t.is_paren(nodes[1])
            && t.n(nodes[1]).no_spacing == Some(true)
        {
            self.s.t.m(expression).no_spacing = Some(true);
        }
        Ok(Some(expression))
    }

    fn media_features(&mut self, query_in_parens: bool) -> R<Option<Vec<Id>>> {
        let mut features = Vec::new();
        loop {
            let e = first!(
                self.media_feature(query_in_parens)?,
                self.variable_curly()?,
                self.bare_at_rule_variable()?,
                self.mixin_lookup()?,
            );
            let Some(e) = e else {
                break;
            };
            features.push(e);
            if !self.input.char(b',') {
                break;
            }
            if self.s.t.n(e).no_spacing != Some(true) {
                self.s.t.m(e).no_spacing = Some(false);
            }
        }
        Ok(if features.is_empty() {
            None
        } else {
            Some(features)
        })
    }

    fn nestable_at_rule(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        if !self.input.peek_char(b'@') {
            return Ok(None);
        }
        self.input.save();
        let is_media = self.input.str("@media");
        if !is_media && !self.input.str("@container") {
            self.input.restore(None)?;
            return Ok(None);
        }
        let debug_info = if self.cx.dump_line_numbers.is_none() {
            None
        } else {
            Some(self.debug_info(index))
        };
        let features = self.media_features(true)?;
        let Some(rules) = self.block()? else {
            return self.error("media definitions require block statements after any features");
        };
        self.input.forget();
        let Some(features) = features else {
            return js_type_error("Value requires an array argument");
        };
        let at = self.at_index(index);
        let kind = if is_media {
            Nestable::Media
        } else {
            Nestable::Container
        };
        let info = self.info();
        let node = self.s.t.nestable_new(
            kind,
            Some(rules),
            Some(NestFeatures::List(features)),
            at,
            info,
        );
        self.s.t.at_rule_mut(node).debug_info = debug_info;
        Ok(Some(node))
    }

    fn plugin(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        if self.cx.disable_plugin_rule {
            if self.at_rule_with_space("@plugin") || self.at_rule_with_space("@plugi") {
                return self.error(
                    "@plugin statements are not allowed when disablePluginRule is set to true",
                );
            }
            return Ok(None);
        }
        if !self.at_rule_with_space("@plugin") {
            return Ok(None);
        }
        self.deprecated(
            "at-plugin",
            "The @plugin directive is deprecated and will be replaced in Less 5.x. \
             Use --plugin CLI option or the programmatic plugin API instead.",
            index,
        );
        self.error_at(
            "@plugin is not supported: plugins are JavaScript modules, which this compiler cannot run",
            "Syntax",
            Some(index),
        )
    }

    fn at_rule_entity(&mut self) -> R<Option<Id>> {
        if let Some(curly) = self.variable_curly()? {
            return Ok(Some(curly));
        }
        let index = self.input.i;
        let e = self.entity()?;
        if self.is_bare_variable_reference(e) {
            self.warn_bare_at_rule_variable(index);
        }
        Ok(e)
    }

    fn atrule_unknown(&mut self, name: &str) -> R<(Option<Id>, bool)> {
        let value = self.permissive_value(&|c| c == 0x7B || c == 0x3B, true)?;
        let has_block = self.input.peek_char(b'{');
        match value {
            None => {
                if !has_block && !self.input.peek_char(b';') {
                    return self
                        .error(format!("{name} rule is missing block or ending semi-colon"));
                }
            }
            Some(v) if self.s.t.n(v).value == Val::Str(String::new()) => {
                return Ok((None, has_block));
            }
            _ => {}
        }
        Ok((value, has_block))
    }

    fn atrule_block(
        &mut self,
        mut value: Option<Id>,
        is_rooted: bool,
    ) -> R<(Option<Id>, Option<Id>, bool)> {
        let mut rules = self.block_ruleset()?;
        self.input.save();
        if rules.is_some() || is_rooted {
            self.input.forget();
            return Ok((rules, value, false));
        }
        value = self.at_rule_entity()?;
        rules = self.block_ruleset()?;
        if rules.is_some() {
            self.input.forget();
            return Ok((rules, value, false));
        }
        self.input.restore(None)?;
        let mut list: Vec<Option<Id>> = Vec::new();
        value = self.at_rule_entity()?;
        while self.input.char(b',') {
            list.push(value);
            value = self.at_rule_entity()?;
        }
        if let Some(last) = value
            && !list.is_empty()
        {
            let mut nodes = Vec::new();
            for e in list {
                nodes.push(match e {
                    Some(e) => e,
                    None => self.s.t.hole(),
                });
            }
            nodes.push(last);
            let anonymous = self.s.t.anonymous(Val::List(nodes), None, None);
            return Ok((None, Some(anonymous), true));
        }
        Ok((self.block_ruleset()?, value, false))
    }

    fn at_rule_name(&mut self) -> Option<String> {
        if !self.input.peek_char(b'@') {
            return None;
        }
        let mut end = self.input.i + 1;
        loop {
            let c = self.input.at(end);
            if c != 0x2D && !(0x61..=0x7A).contains(&c) {
                break;
            }
            end += 1;
        }
        if end == self.input.i + 1 {
            None
        } else {
            Some(self.input.take(end))
        }
    }

    fn atrule(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        if !self.input.peek_char(b'@') {
            return Ok(None);
        }
        let known = first!(self.import()?, self.plugin()?, self.nestable_at_rule()?);
        if known.is_some() {
            return Ok(known);
        }
        self.input.save();
        let Some(mut name) = self.at_rule_name() else {
            return Ok(None);
        };
        let mut non_vendor_specific_name = name.clone();
        if name.as_bytes().get(1) == Some(&b'-')
            && let Some(p) = name[2..].find('-')
        {
            let prefix_end = p + 2;
            if prefix_end > 0 {
                non_vendor_specific_name = format!("@{}", &name[prefix_end + 1..]);
            }
        }
        let mut has_identifier = false;
        let mut has_expression = false;
        let mut has_unknown = false;
        let mut has_block = true;
        let mut is_rooted = true;
        match non_vendor_specific_name.as_str() {
            "@charset" => {
                has_identifier = true;
                has_block = false;
            }
            "@namespace" => {
                has_expression = true;
                has_block = false;
            }
            "@keyframes" | "@counter-style" => has_identifier = true,
            "@document" | "@supports" => {
                has_unknown = true;
                is_rooted = false;
            }
            "@starting-style" | "@layer" => is_rooted = false,
            _ => has_unknown = true,
        }
        self.input.comment_store.clear();
        let mut value = None;
        if has_identifier {
            value = self.at_rule_entity()?;
            let Some(v) = value else {
                return self.error(format!("expected {name} identifier"));
            };
            if non_vendor_specific_name == "@charset" {
                self.warn_dynamic_charset(v, index);
            }
        } else if has_expression {
            // `@namespace` may carry an interpolated `@{ns}` prefix (or a
            // deprecated bare `@ns`), then the namespace URL.
            let prefix = first!(self.variable_curly()?, self.bare_at_rule_variable()?);
            let expression = self.expression()?;
            value = match (prefix, expression) {
                (Some(prefix), Some(expression)) => {
                    let mut nodes = vec![prefix];
                    nodes.extend(self.s.t.list_of(expression));
                    Some(self.s.t.expression(nodes, None))
                }
                (prefix, expression) => expression.or(prefix),
            };
            if value.is_none() {
                return self.error(format!("expected {name} expression"));
            }
        } else if has_unknown {
            (value, has_block) = self.atrule_unknown(&name)?;
        }
        let mut rules = None;
        let mut is_keyword_list = false;
        if has_block {
            (rules, value, is_keyword_list) = self.atrule_block(value, is_rooted)?;
            if rules.is_none() && !has_unknown {
                self.input.restore(None)?;
                name = match self.at_rule_name() {
                    Some(n) => n,
                    None => {
                        return js_type_error("Cannot read properties of null (reading 'concat')");
                    }
                };
                (value, has_block) = self.atrule_unknown(&name)?;
                if has_block {
                    (rules, value, is_keyword_list) = self.atrule_block(value, is_rooted)?;
                }
            }
        }
        if rules.is_some()
            || is_keyword_list
            || (!has_block && value.is_some() && self.input.char(b';'))
        {
            self.input.forget();
            let at = self.at_index(index);
            let info = self.info();
            let debug_info = if self.cx.dump_line_numbers.is_none() {
                None
            } else {
                Some(self.debug_info(index))
            };
            let block = match rules {
                Some(r) => AtRuleBlock::Ruleset(r),
                None => AtRuleBlock::None,
            };
            return Ok(Some(self.s.t.at_rule_new(
                &name, value, block, at, info, debug_info, is_rooted,
            )));
        }
        self.input.restore(Some("at-rule options not recognised"))?;
        Ok(None)
    }

    fn value(&mut self) -> R<Option<Id>> {
        let mut expressions = Vec::new();
        while let Some(e) = self.expression()? {
            expressions.push(e);
            if !self.input.char(b',') {
                break;
            }
        }
        Ok(if expressions.is_empty() {
            None
        } else {
            Some(self.s.t.value(expressions))
        })
    }

    fn important(&mut self) -> Option<String> {
        if !self.input.peek_char(b'!') {
            return None;
        }
        let mut end = self.input.i + 1;
        while self.input.at(end) == 0x20 {
            end += 1;
        }
        if self
            .input
            .text
            .get(end..)
            .is_some_and(|t| t.starts_with("important"))
        {
            Some(self.input.take(end + 9))
        } else {
            None
        }
    }

    fn sub(&mut self) -> R<Option<Id>> {
        self.input.save();
        if self.input.char(b'(') {
            let a = self.addition()?;
            if let Some(a) = a
                && self.input.char(b')')
            {
                self.input.forget();
                let expression = self.s.t.expression(vec![a], None);
                if let Kind::Expression { parens, .. } = &mut self.s.t.m(expression).kind {
                    *parens = true;
                }
                return Ok(Some(expression));
            }
            self.input.restore(Some("Expected ')'"))?;
            return Ok(None);
        }
        self.input.restore(None)?;
        Ok(None)
    }

    fn color_operand(&mut self) -> Option<Id> {
        let i = self.input.i;
        let c = self.input.at(i);
        if !matches!(c, 0x6C | 0x63 | 0x68 | 0x72 | 0x67 | 0x62 | 0x73) {
            return None;
        }
        let next = self.input.at(i + 1);
        if next != -1
            && next != 0x2C
            && next != 0x2F
            && next != 0x2A
            && next != 0x29
            && !(next >= 0 && is_space(next as u32))
        {
            return None;
        }
        let text = self.input.take(i + 1);
        Some(self.s.t.keyword(&text))
    }

    fn set_operand(&mut self, node: Id) {
        if let Kind::Expression { parens_in_op, .. } = &mut self.s.t.m(node).kind {
            *parens_in_op = true;
        }
    }

    fn multiplication(&mut self) -> R<Option<Id>> {
        let Some(m) = self.operand()? else {
            return Ok(None);
        };
        let mut result = m;
        let mut is_spaced = self.input.is_whitespace_back(1);
        loop {
            let i = self.input.i;
            let c = self.input.at(i);
            if c == 0x2F && (self.input.at(i + 1) == 0x2A || self.input.at(i + 1) == 0x2F) {
                break;
            }
            self.input.save();
            let op;
            if self.input.char(b'/') {
                op = "/";
            } else if self.input.char(b'*') {
                op = "*";
            } else {
                let index = self.input.i;
                if !self.input.str("./") {
                    self.input.forget();
                    break;
                }
                op = "./";
                self.deprecated("dot-slash-operator", "./ operator is deprecated", index);
            }
            let Some(a) = self.operand()? else {
                self.input.restore(None)?;
                break;
            };
            self.input.forget();
            self.set_operand(m);
            self.set_operand(a);
            result = self.s.t.operation(op, vec![result, a], is_spaced);
            is_spaced = self.input.is_whitespace_back(1);
        }
        Ok(Some(result))
    }

    fn addition(&mut self) -> R<Option<Id>> {
        let Some(m) = self.multiplication()? else {
            return Ok(None);
        };
        let mut result = m;
        let mut is_spaced = self.input.is_whitespace_back(1);
        loop {
            let c = self.input.at(self.input.i);
            if c != 0x2B && c != 0x2D {
                break;
            }
            // [-+]\s+
            let end = self.spaces_end(self.input.i + 1);
            if end == self.input.i + 1 && is_spaced {
                break;
            }
            self.input.advance(end - self.input.i);
            let Some(a) = self.multiplication()? else {
                break;
            };
            self.set_operand(m);
            self.set_operand(a);
            result = self.s.t.operation(
                if c == 0x2B { "+" } else { "-" },
                vec![result, a],
                is_spaced,
            );
            is_spaced = self.input.is_whitespace_back(1);
        }
        Ok(Some(result))
    }

    /// `,\s*(not\s*)?\(` at the position.
    fn next_condition(&self) -> bool {
        let i = self.input.i;
        if self.input.at(i) != 0x2C {
            return false;
        }
        let mut j = self.spaces_end(i + 1);
        if self
            .input
            .text
            .get(j..)
            .is_some_and(|t| t.starts_with("not"))
        {
            let k = self.spaces_end(j + 3);
            if self.input.at(k) == 0x28 {
                return true;
            }
            j = j.min(k);
        }
        self.input.at(j) == 0x28
    }

    fn conditions(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let Some(mut result) = self.condition(true, false)? else {
            return Ok(None);
        };
        while self.input.peek_char(b',') && self.next_condition() {
            self.input.char(b',');
            let Some(b) = self.condition(true, false)? else {
                break;
            };
            let at = self.at_index(index);
            result = self.s.t.condition("or", result, b, at, false);
        }
        Ok(Some(result))
    }

    fn condition(&mut self, needs_parens: bool, allow_operands: bool) -> R<Option<Id>> {
        let result = self.condition_and(needs_parens, allow_operands)?;
        let Some(result) = result else {
            return Ok(None);
        };
        if !self.input.str("or") {
            return Ok(Some(result));
        }
        let next = self.condition(needs_parens, allow_operands)?;
        Ok(next.map(|next| self.s.t.condition("or", result, next, None, false)))
    }

    fn condition_and(&mut self, needs_parens: bool, allow_operands: bool) -> R<Option<Id>> {
        let mut result = first!(
            self.negated_condition(needs_parens, allow_operands)?,
            self.parenthesis_condition(needs_parens, allow_operands)?,
        );
        if result.is_none() && !needs_parens {
            result = self.atomic_condition(needs_parens, None, false)?;
        }
        let Some(mut result) = result else {
            return Ok(None);
        };
        if allow_operands {
            result = self
                .atomic_condition(needs_parens, Some(result), allow_operands)?
                .unwrap_or(result);
        }
        if !self.input.str("and") {
            return Ok(Some(result));
        }
        let next = self.condition_and(needs_parens, allow_operands)?;
        Ok(next.map(|next| self.s.t.condition("and", result, next, None, false)))
    }

    fn negated_condition(&mut self, needs_parens: bool, allow_operands: bool) -> R<Option<Id>> {
        if !self.input.str("not") {
            return Ok(None);
        }
        if let Some(result) = self.parenthesis_condition(needs_parens, allow_operands)? {
            if let Kind::Condition { negate, .. } = &mut self.s.t.m(result).kind {
                *negate = !*negate;
            }
            return Ok(Some(result));
        }
        // Allow simple bare values (keyword/variable) without parens.
        let index = self.input.i;
        let a = first!(
            self.keyword()?,
            self.variable()?,
            self.quoted(false)?,
            self.mixin_lookup()?
        );
        let Some(a) = a else {
            return Ok(None);
        };
        let yes = self.s.t.keyword("true");
        let at = self.at_index(index);
        Ok(Some(self.s.t.condition("=", a, yes, at, true)))
    }

    fn parenthesis_condition(&mut self, needs_parens: bool, allow_operands: bool) -> R<Option<Id>> {
        self.input.save();
        if !self.input.char(b'(') {
            self.input.restore(None)?;
            return Ok(None);
        }
        // conditionFollowedByParenthesis
        self.input.save();
        let body = self.condition(needs_parens, allow_operands)?;
        if let Some(body) = body
            && self.input.char(b')')
        {
            self.input.forget();
            self.input.forget();
            return Ok(Some(body));
        }
        self.input.restore(None)?;
        let Some(body) = self.atomic_condition(needs_parens, None, false)? else {
            self.input.restore(None)?;
            return Ok(None);
        };
        if !self.input.char(b')') {
            let got = self.input.current_char();
            self.input
                .restore(Some(&format!("expected ')' got '{got}'")))?;
            return Ok(None);
        }
        self.input.forget();
        Ok(Some(body))
    }

    fn atomic_condition(
        &mut self,
        needs_parens: bool,
        preparsed: Option<Id>,
        allow_operands: bool,
    ) -> R<Option<Id>> {
        let index = self.input.i;
        let a = match preparsed {
            Some(a) => Some(a),
            None => self.condition_operand(needs_parens, allow_operands)?,
        };
        let Some(a) = a else {
            return Ok(None);
        };
        let op = if self.input.char(b'>') {
            if self.input.char(b'=') { ">=" } else { ">" }
        } else if self.input.char(b'<') {
            if self.input.char(b'=') { "<=" } else { "<" }
        } else if self.input.char(b'=') {
            if self.input.char(b'>') {
                "=>"
            } else if self.input.char(b'<') {
                "=<"
            } else {
                "="
            }
        } else {
            if preparsed.is_some() {
                return Ok(None);
            }
            let yes = self.s.t.keyword("true");
            let at = self.at_index(index);
            return Ok(Some(self.s.t.condition("=", a, yes, at, false)));
        };
        let Some(b) = self.condition_operand(needs_parens, allow_operands)? else {
            return self.error("expected expression");
        };
        let at = self.at_index(index);
        Ok(Some(self.s.t.condition(op, a, b, at, false)))
    }

    fn condition_operand(&mut self, needs_parens: bool, allow_operands: bool) -> R<Option<Id>> {
        Ok(first!(
            if allow_operands {
                self.parenthesis_condition(needs_parens, false)?
            } else {
                None
            },
            self.addition()?,
            self.keyword()?,
            self.quoted(false)?,
            self.mixin_lookup()?,
        ))
    }

    fn operand(&mut self) -> R<Option<Id>> {
        let mut negate = false;
        if self.input.peek_char(b'-') {
            let next = self.input.at(self.input.i + 1);
            negate = next == 0x40 || next == 0x24 || next == 0x28;
            if negate {
                self.input.advance(1);
            }
        }
        let o = first!(
            self.sub()?,
            self.dimension()?,
            self.color()?,
            self.variable()?,
            self.property(),
            self.call()?,
            self.quoted(true)?,
            self.color_keyword()?,
            self.color_operand(),
            self.mixin_lookup()?,
        );
        if !negate {
            return Ok(o);
        }
        let Some(o) = o else {
            return js_type_error("Cannot set properties of undefined (setting 'parensInOp')");
        };
        self.set_operand(o);
        Ok(Some(self.s.t.negative(o)))
    }

    fn expression(&mut self) -> R<Option<Id>> {
        let index = self.input.i;
        let mut entities = Vec::new();
        loop {
            // A line comment is dropped: upstream's `_comment()` took it,
            // and the loop goes on to the entities.
            if let Some(comment) = self.comment()
                && !matches!(
                    self.s.t.n(comment).kind,
                    Kind::Comment {
                        is_line_comment: true,
                        ..
                    }
                )
            {
                entities.push(comment);
                continue;
            }
            let e = first!(self.addition()?, self.entity()?);
            let Some(e) = e else {
                break;
            };
            if self.s.t.is_comment(e) {
                break;
            }
            entities.push(e);
            // operations do not allow keyword "/" dimension (e.g. small/20px) so we support that here
            let i = self.input.i;
            if self.input.peek_char(b'/')
                && self.input.at(i + 1) != 0x2F
                && self.input.at(i + 1) != 0x2A
            {
                self.input.char(b'/');
                let at = self.at_index(index);
                entities.push(self.s.t.anonymous(Val::Str("/".into()), at, None));
            }
        }
        Ok(if entities.is_empty() {
            None
        } else {
            Some(self.s.t.expression(entities, None))
        })
    }

    fn property_name(&mut self) -> Option<String> {
        let start = self.input.i;
        let name_start = if self.input.peek_char(b'*') {
            start + 1
        } else {
            start
        };
        let end = self.name_end(name_start);
        if end == name_start {
            return None;
        }
        let colon = self.spaces_end(end);
        if self.input.at(colon) != 0x3A {
            return None;
        }
        let name = self.slice(start, end);
        self.input.advance(colon + 1 - start);
        Some(name)
    }

    fn interpolation_end(&self, start: usize, allow_lookups: bool) -> Option<usize> {
        if self.input.at(start) != 0x7B {
            return None;
        }
        let mut end = self.name_end(start + 1);
        if end == start + 1 {
            return None;
        }
        while allow_lookups && self.input.at(end) == 0x5B {
            let mut key = end + 1;
            while key < end + 3 && (self.input.at(key) == 0x40 || self.input.at(key) == 0x24) {
                key += 1;
            }
            key = self.name_end(key);
            if self.input.at(key) != 0x5D {
                return None;
            }
            end = key + 1;
        }
        if self.input.at(end) == 0x7D {
            Some(end + 1)
        } else {
            None
        }
    }

    fn rule_property(&mut self) -> R<Option<Vec<Id>>> {
        self.input.save();
        // ([_a-zA-Z0-9-]+)\s*:
        let start = self.input.i;
        let mut end = self.name_end(start);
        if end > start {
            let colon = self.spaces_end(end);
            if self.input.at(colon) == 0x3A {
                let name = self.slice(start, end);
                self.input.advance(colon + 1 - start);
                self.input.forget();
                return Ok(Some(vec![self.s.t.keyword(&name)]));
            }
        }
        let mut names: Vec<(String, usize)> = Vec::new();
        let has_asterisk = self.input.char(b'*');
        if has_asterisk {
            names.push(("*".into(), start));
        } else {
            self.input.advance(0);
        }
        loop {
            let index = self.input.i;
            let c = self.input.at(index);
            if c == 0x40 || c == 0x24 {
                match self.interpolation_end(index + 1, c == 0x40) {
                    Some(e) => end = e,
                    None => break,
                }
            } else {
                end = self.name_end(index);
                if end == index {
                    break;
                }
            }
            let text = self.input.take(end);
            names.push((text, index));
        }
        if names.len() > usize::from(has_asterisk) {
            // ((?:\+_|\+)?)\s*:
            let i = self.input.i;
            end = i;
            if self.input.peek_char(b'+') {
                end += if self.input.at(end + 1) == 0x5F { 2 } else { 1 };
            }
            let colon = self.spaces_end(end);
            if self.input.at(colon) == 0x3A {
                let merge = self.slice(i, end);
                self.input.advance(colon + 1 - i);
                self.input.forget();
                // at last, we have the complete match now. move forward,
                // convert name particles to tree objects and return:
                let mut out = Vec::new();
                for (name, index) in names {
                    out.push(self.name_particle(&name, index));
                }
                out.push(self.s.t.keyword(&merge));
                return Ok(Some(out));
            }
        }
        self.input.restore(None)?;
        Ok(None)
    }

    fn name_particle(&mut self, text: &str, index: usize) -> Id {
        let sigil = text.as_bytes()[0];
        if sigil != b'@' && sigil != b'$' {
            return self.s.t.keyword(text);
        }
        // `@{name}` / `@{name[key]}`: strip the sigil and braces.
        let raw = &text[2..text.len() - 1];
        let at = self.at_index(index);
        let info = self.info();
        if sigil == b'$' {
            return interpolation::resolve_property(&mut self.s.t, raw, at, info);
        }
        if self.has_warnings {
            let name = interpolation::split_lookups(raw).0;
            self.warn_variable_name(&name, index);
        }
        interpolation::resolve_variable(&mut self.s.t, raw, at, info)
    }
}

fn is_query_operator(keyword: &str) -> bool {
    keyword.len() <= 4
        && matches!(
            keyword.to_lowercase().as_str(),
            "and" | "or" | "not" | "only"
        )
}

/// `Parser.serializeVars`.
pub(crate) fn serialize_vars(vars: &[(String, String)]) -> String {
    let mut out = String::new();
    for (name, value) in vars {
        if !name.starts_with('@') {
            out.push('@');
        }
        out.push_str(name);
        out.push_str(": ");
        out.push_str(value);
        if !value.ends_with(';') {
            out.push(';');
        }
    }
    out
}

/// Interpolation in strings and names (port of `tree/interpolated_variable.dart`
/// and of the patterns of `parser/lookup_pattern.dart`).
pub(crate) mod interpolation {
    use super::super::js::is_name_char;
    use super::super::tree::{Id, Info, Tree};

    /// `[\w-]+` from `start`.
    fn name_end(b: &[u8], mut i: usize) -> usize {
        while i < b.len() && is_name_char(b[i] as i32) {
            i += 1;
        }
        i
    }

    /// The end of `(?:\[(?:[@$]{0,2})[_a-zA-Z0-9-]*\])*` from `i`.
    fn lookup_chain_end(b: &[u8], mut i: usize) -> usize {
        loop {
            if b.get(i) != Some(&b'[') {
                return i;
            }
            let mut j = i + 1;
            let mut sigils = 0;
            while sigils < 2 && matches!(b.get(j), Some(b'@') | Some(b'$')) {
                j += 1;
                sigils += 1;
            }
            j = name_end(b, j);
            if b.get(j) != Some(&b']') {
                return i;
            }
            i = j + 1;
        }
    }

    /// A match of an interpolation: its range and that of its name (group 1
    /// or 2).
    pub(crate) struct Found {
        pub start: usize,
        pub end: usize,
        pub name: (usize, usize),
    }

    /// `@\{(variableWithLookups)\}` at `i` (and, when `loose`, also
    /// `@(variableWithLookups)` first, as `_looseVariables`).
    fn variable_at(b: &[u8], i: usize, loose: bool) -> Option<Found> {
        if b.get(i) != Some(&b'@') {
            return None;
        }
        if loose {
            let end = name_end(b, i + 1);
            if end > i + 1 {
                let end = lookup_chain_end(b, end);
                return Some(Found {
                    start: i,
                    end,
                    name: (i + 1, end),
                });
            }
        }
        if b.get(i + 1) != Some(&b'{') {
            return None;
        }
        let name = name_end(b, i + 2);
        if name == i + 2 {
            return None;
        }
        let end = lookup_chain_end(b, name);
        if b.get(end) != Some(&b'}') {
            return None;
        }
        Some(Found {
            start: i,
            end: end + 1,
            name: (i + 2, end),
        })
    }

    /// `\$\{([\w-]+)\}` at `i` (and, when `loose`, `\$([\w-]+)` first).
    fn property_at(b: &[u8], i: usize, loose: bool) -> Option<Found> {
        if b.get(i) != Some(&b'$') {
            return None;
        }
        if loose {
            let end = name_end(b, i + 1);
            if end > i + 1 {
                return Some(Found {
                    start: i,
                    end,
                    name: (i + 1, end),
                });
            }
        }
        if b.get(i + 1) != Some(&b'{') {
            return None;
        }
        let name = name_end(b, i + 2);
        if name == i + 2 || b.get(name) != Some(&b'}') {
            return None;
        }
        Some(Found {
            start: i,
            end: name + 1,
            name: (i + 2, name),
        })
    }

    /// All the matches of the variables (or properties) in `text`, as
    /// `allMatches` finds them.
    pub(crate) fn find_all(text: &str, properties: bool, loose: bool) -> Vec<Found> {
        let b = text.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            let found = if properties {
                property_at(b, i, loose)
            } else {
                variable_at(b, i, loose)
            };
            match found {
                Some(f) => {
                    i = if f.end > f.start { f.end } else { i + 1 };
                    out.push(f);
                }
                None => i += 1,
            }
        }
        out
    }

    pub(crate) fn contains_variables(text: &str, loose: bool) -> bool {
        text.contains('@') && !find_all(text, false, loose).is_empty()
    }

    pub(crate) fn contains_properties(text: &str, loose: bool) -> bool {
        text.contains('$') && !find_all(text, true, loose).is_empty()
    }

    pub(crate) fn has_interpolation(text: &str) -> bool {
        (text.contains("@{") && !find_all(text, false, false).is_empty())
            || (text.contains("${") && !find_all(text, true, false).is_empty())
    }

    /// `text` without its (strict) interpolations.
    pub(crate) fn strip_interpolations(text: &str) -> String {
        let strip = |text: &str, properties: bool| -> String {
            let mut out = String::new();
            let mut last = 0;
            for f in find_all(text, properties, false) {
                out.push_str(&text[last..f.start]);
                last = f.end;
            }
            out.push_str(&text[last..]);
            out
        };
        strip(&strip(text, false), true)
    }

    /// The variable of `name[key][...]`, and the keys (`None` without).
    pub(crate) fn split_lookups(raw: &str) -> (String, Option<Vec<String>>) {
        let Some(open) = raw.find('[') else {
            return (raw.to_string(), None);
        };
        let b = raw.as_bytes();
        let mut lookups = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'[' {
                let mut j = i + 1;
                let mut sigils = 0;
                while sigils < 2 && matches!(b.get(j), Some(b'@') | Some(b'$')) {
                    j += 1;
                    sigils += 1;
                }
                let key_end = name_end(b, j);
                if b.get(key_end) == Some(&b']') {
                    lookups.push(raw[i + 1..key_end].to_string());
                    i = key_end + 1;
                    continue;
                }
            }
            i += 1;
        }
        (raw[..open].to_string(), Some(lookups))
    }

    /// The node of what `@{raw}` refers to.
    pub(crate) fn resolve_variable(
        t: &mut Tree,
        raw: &str,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let (name, lookups) = split_lookups(raw);
        match lookups {
            None => t.variable(&format!("@{name}"), index, info),
            Some(lookups) => {
                let call = t.variable_call(&format!("@{name}"), index, info.clone());
                t.namespace_value(call, lookups, index, info)
            }
        }
    }

    /// The node of what `${raw}` refers to.
    pub(crate) fn resolve_property(
        t: &mut Tree,
        raw: &str,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        t.property(&format!("${raw}"), index, info)
    }
}
