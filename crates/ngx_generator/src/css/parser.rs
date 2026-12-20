//! The rules of a style sheet (`internal/css_parser/css_parser.go`).

use std::borrow::Cow;
use std::cell::RefCell;

use rustc_hash::{FxHashMap, FxHashSet};

use super::ast::*;
use super::compat::{Targets, feature};
use super::decl_table;
use super::equal::{DeadRuleRemover, Urls};
use super::lexer::{LegalComment, LexToken, Log, T, Tokens, tokenize};
use super::names::is_invalid_animation_name;
use super::selectors::SelectorOptions;

/// How a style sheet is read.
#[derive(Clone, Copy, Default)]
pub(crate) struct Options<'a> {
    /// The browsers it is for; `None` for those that have everything.
    pub targets: Option<&'a Targets>,
    pub minify_syntax: bool,
    pub minify_whitespace: bool,
}

/// Parses `contents`. The imports and the URLs go to the end of `records`.
pub(crate) fn parse(
    log: &mut Log,
    contents: &str,
    options: Options,
    records: &mut Vec<ImportRecord>,
) -> Ast {
    let Tokens {
        tokens,
        legal_comments,
        source_map_comment,
    } = tokenize(log, contents);
    let mut p = Parser {
        log,
        contents,
        targets: options.targets,
        minify_syntax: options.minify_syntax,
        minify_whitespace: options.minify_whitespace,
        global_scope: RefCell::default(),
        enclosing_at_media: Vec::new(),
        tokens,
        legal_comments,
        records,
        layers_pre_import: Vec::new(),
        layers_post_import: Vec::new(),
        enclosing_layer: Vec::new(),
        anonymous_layers: 0,
        index: 0,
        legal_comment: 0,
        in_selector: 0,
        previous_error: None,
        nesting_is_present: false,
        nesting_warnings: FxHashSet::default(),
        has_seen_import: false,
    };
    let rules = p.rules(true);
    p.expect(T::EndOfFile);
    Ast {
        rules,
        layers_pre_import: p.layers_pre_import,
        layers_post_import: p.layers_post_import,
        source_map_comment,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum AtRule {
    Unknown,
    Declarations,
    InheritContext,
    QualifiedOrEmpty,
    Empty,
}

fn special_at_rule(name: &str) -> AtRule {
    match name {
        "media" | "supports" | "document" | "-moz-document" | "scope" | "container"
        | "starting-style" => AtRule::InheritContext,
        "font-face"
        | "page"
        | "bottom-center"
        | "bottom-left-corner"
        | "bottom-left"
        | "bottom-right-corner"
        | "bottom-right"
        | "left-bottom"
        | "left-middle"
        | "left-top"
        | "right-bottom"
        | "right-middle"
        | "right-top"
        | "top-center"
        | "top-left-corner"
        | "top-left"
        | "top-right-corner"
        | "top-right"
        | "viewport"
        | "-ms-viewport"
        | "font-palette-values"
        | "counter-style"
        | "font-feature-values"
        | "annotation"
        | "character-variant"
        | "historical-forms"
        | "ornaments"
        | "styleset"
        | "stylistic"
        | "swash"
        | "position-try"
        | "view-transition" => AtRule::Declarations,
        "layer" => AtRule::QualifiedOrEmpty,
        _ => AtRule::Unknown,
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Validity {
    #[default]
    Invalid,
    Valid,
    InvalidAfter,
}

/// Where an at-rule is.
#[derive(Clone, Copy, Default)]
struct Context {
    charset: Validity,
    import: Validity,
    /// Whether the rule is among declarations.
    is_declaration_list: bool,
    is_top_level: bool,
    /// Whether `& { ... }` in it can be written without the selector.
    can_inline_no_op_nesting: bool,
}

#[derive(Clone, Copy, Default)]
struct Convert {
    allow_imports: bool,
    verbatim_whitespace: bool,
    is_inside_calc: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum EndOfRule {
    Unknown,
    Semicolon(usize),
    OpenBrace,
}

/// A prelude that has to be read again as any tokens.
struct Abort;

pub(crate) struct Parser<'a> {
    pub log: &'a mut Log,
    pub contents: &'a str,
    pub targets: Option<&'a Targets>,
    pub minify_syntax: bool,
    pub minify_whitespace: bool,
    /// Where the file first names each name of a symbol.
    global_scope: RefCell<FxHashMap<String, usize>>,
    /// The queries of the `@media` rules around.
    enclosing_at_media: Vec<Vec<MediaQuery>>,
    tokens: Vec<LexToken>,
    legal_comments: Vec<LegalComment>,
    records: &'a mut Vec<ImportRecord>,
    layers_pre_import: Vec<Vec<String>>,
    layers_post_import: Vec<Vec<String>>,
    enclosing_layer: Vec<String>,
    anonymous_layers: usize,
    pub index: usize,
    legal_comment: usize,
    in_selector: usize,
    pub previous_error: Option<usize>,
    pub nesting_is_present: bool,
    pub nesting_warnings: FxHashSet<usize>,
    has_seen_import: bool,
}

impl<'a> Parser<'a> {
    /// `name` as a symbol: where the file names it first.
    pub fn symbol(&self, loc: usize, name: &str) -> Symbol {
        let mut scope = self.global_scope.borrow_mut();
        let loc = *scope.entry(name.to_string()).or_insert(loc);
        Symbol {
            name: name.to_string(),
            loc,
        }
    }

    pub fn lowers(&self, features: u32) -> bool {
        self.targets.is_some_and(|t| t.lowers(features))
    }

    pub fn advance(&mut self) {
        if self.index < self.tokens.len() {
            self.index += 1;
        }
    }

    pub fn at(&self, i: usize) -> LexToken {
        let end = self.contents.len();
        self.tokens.get(i).copied().unwrap_or(LexToken {
            kind: T::EndOfFile,
            start: end,
            end,
            unit_offset: 0,
            is_id: false,
            warned_about_single_line_comment: false,
        })
    }

    pub fn current(&self) -> LexToken {
        self.at(self.index)
    }

    pub fn next(&self) -> LexToken {
        self.at(self.index + 1)
    }

    fn raw(&self) -> &'a str {
        let t = self.current();
        &self.contents[t.start..t.end]
    }

    pub fn decoded(&self) -> Cow<'a, str> {
        self.current().decoded(self.contents)
    }

    pub fn peek(&self, kind: T) -> bool {
        self.current().kind == kind
    }

    /// Whether the token is the word `word`.
    pub fn peek_word(&self, word: &str) -> bool {
        self.peek(T::Ident) && equal_fold(&self.decoded(), word)
    }

    pub fn eat(&mut self, kind: T) -> bool {
        let found = self.peek(kind);
        if found {
            self.advance();
        }
        found
    }

    pub fn expect(&mut self, kind: T) -> bool {
        self.expect_matching(kind, None)
    }

    /// Expects a token that goes with the one at `matching`.
    pub fn expect_matching(&mut self, kind: T, matching: Option<usize>) -> bool {
        if self.eat(kind) {
            return true;
        }
        let t = self.current();
        if t.warned_about_single_line_comment {
            return false;
        }
        let expected = kind.name();
        let previous = self.index.checked_sub(1).map(|i| self.at(i));
        let closes = matches!(kind, T::CloseBrace | T::CloseBracket | T::CloseParen);
        let matched =
            matching.and_then(|at| self.contents[at.min(self.contents.len())..].chars().next());
        let mut start = t.start;
        let text = if matches!(kind, T::Semicolon | T::Colon)
            && let Some(space) = previous.filter(|t| t.kind == T::Whitespace)
        {
            start = space.start;
            format!("Expected {expected}")
        } else if let (true, Some(c)) = (closes, matched) {
            format!("Expected {expected} to go with \"{c}\"")
        } else {
            format!("Expected {expected} but found {}", self.found())
        };
        if self.previous_error.is_none_or(|e| start > e) {
            self.log.warning(start, text);
            self.previous_error = Some(start);
        }
        false
    }

    fn found(&self) -> String {
        let t = self.current();
        match t.kind {
            T::EndOfFile | T::Whitespace | T::BadUrl | T::UnterminatedString => {
                t.kind.name().to_string()
            }
            _ => format!("\"{}\"", self.raw()),
        }
    }

    pub fn unexpected(&mut self) {
        let t = self.current();
        let is_new = self.previous_error.is_none_or(|e| t.start > e);
        if is_new && !t.warned_about_single_line_comment {
            let text = format!("Unexpected {}", self.found());
            self.log.warning(t.start, text);
            self.previous_error = Some(t.start);
        }
    }

    fn record_layers(&mut self, layers: &[Vec<String>]) {
        if self.anonymous_layers > 0 {
            return;
        }
        for layer in layers {
            let layer = [self.enclosing_layer.as_slice(), layer].concat();
            self.layers_post_import.push(layer);
        }
    }

    /// The rules of the file or of a block.
    fn rules(&mut self, is_top_level: bool) -> Vec<Rule> {
        let mut context = Context::default();
        if is_top_level {
            context.charset = Validity::Valid;
            context.import = Validity::Valid;
            context.is_top_level = true;
        }
        let mut rules = Vec::new();
        let mut did_find_import = false;
        loop {
            if is_top_level {
                self.nesting_is_present = false;
            }
            while let Some(comment) = self.legal_comments.get(self.legal_comment)
                && comment.token_index_after <= self.index
            {
                if comment.token_index_after == self.index {
                    let text = comment.text.clone();
                    rules.push(Rule::new(comment.loc, R::Comment(text)));
                }
                self.legal_comment += 1;
            }
            match self.current().kind {
                T::EndOfFile => break,
                T::CloseBrace if !is_top_level => break,
                T::Whitespace => {
                    self.advance();
                    continue;
                }
                T::AtKeyword => {
                    let rule = self.at_rule(context);
                    // `@charset` and `@import` come before the other rules.
                    if is_top_level {
                        match &rule.data {
                            R::AtCharset(_) => {}
                            R::AtImport { .. } => {
                                did_find_import = true;
                                if context.charset == Validity::Valid {
                                    context.charset = Validity::InvalidAfter;
                                }
                            }
                            R::AtLayer { rules, .. } => {
                                if context.charset == Validity::Valid {
                                    context.charset = Validity::InvalidAfter;
                                }
                                if context.import == Validity::Valid
                                    && (rules.is_some() || did_find_import)
                                {
                                    context.import = Validity::InvalidAfter;
                                }
                            }
                            _ => {
                                if context.import == Validity::Valid {
                                    context.charset = Validity::InvalidAfter;
                                    context.import = Validity::InvalidAfter;
                                }
                            }
                        }
                    }
                    self.push_rule(rule, is_top_level, &mut rules);
                    continue;
                }
                T::Cdo | T::Cdc if is_top_level => {
                    self.advance();
                    continue;
                }
                _ => {}
            }
            if context.import == Validity::Valid {
                context.charset = Validity::InvalidAfter;
                context.import = Validity::InvalidAfter;
            }
            // A declaration is read and left as it is.
            if !is_top_level && let EndOfRule::Semicolon(end) = self.scan_for_end_of_rule() {
                let tokens = self.convert(self.index, end, Convert::default());
                let start = self.current().start;
                rules.push(Rule::new(start, R::BadDeclaration(tokens)));
                self.index = end + 1;
                continue;
            }
            let rule = self.selector_rule(is_top_level, SelectorOptions::default());
            self.push_rule(rule, is_top_level, &mut rules);
        }
        if self.minify_syntax {
            rules = self.mangle_rules(rules, is_top_level);
        }
        rules
    }

    fn push_rule(&mut self, rule: Rule, is_top_level: bool, rules: &mut Vec<Rule>) {
        if self.nesting_is_present && is_top_level && self.lowers(feature::NESTING) {
            self.lower_nesting(rule, rules);
        } else {
            rules.push(rule);
        }
    }

    fn declarations(&mut self, can_inline_no_op_nesting: bool) -> Vec<Rule> {
        let mut list = Vec::new();
        let mut found_nesting = false;
        loop {
            match self.current().kind {
                T::Whitespace | T::Semicolon => self.advance(),
                T::EndOfFile | T::CloseBrace => {
                    list = self.process_declarations(list);
                    if self.minify_syntax {
                        list = self.mangle_rules(list, false);
                        // `a { & { b: c } d: e }` is `a { d: e; b: c }`.
                        if can_inline_no_op_nesting && found_nesting {
                            let mut inline = Vec::new();
                            let mut kept = Vec::new();
                            for rule in list {
                                match rule.data {
                                    R::Selector {
                                        selectors, rules, ..
                                    } if selectors.len() == 1
                                        && selectors[0].0.len() == 1
                                        && selectors[0].0[0].is_single_ampersand() =>
                                    {
                                        inline.extend(rules);
                                    }
                                    data => kept.push(Rule::new(rule.loc, data)),
                                }
                            }
                            kept.extend(inline);
                            list = kept;
                        }
                    }
                    return list;
                }
                T::AtKeyword => {
                    if self.in_selector > 0 {
                        self.nesting_is_present = true;
                    }
                    let context = Context {
                        is_declaration_list: true,
                        can_inline_no_op_nesting,
                        ..Context::default()
                    };
                    list.push(self.at_rule(context));
                }
                _ => {
                    if self.scan_for_end_of_rule() == EndOfRule::OpenBrace {
                        self.nesting_is_present = true;
                        found_nesting = true;
                        let options = SelectorOptions {
                            is_declaration_context: true,
                            ..SelectorOptions::default()
                        };
                        list.push(self.selector_rule(false, options));
                    } else {
                        list.push(self.declaration());
                    }
                }
            }
        }
    }

    /// A string or a URL, and its place.
    fn url_or_string(&mut self) -> Option<(String, usize, usize)> {
        let t = self.current();
        match t.kind {
            T::String | T::Url => {
                let text = self.decoded().into_owned();
                self.advance();
                return Some((text, t.start, t.end));
            }
            T::Function if equal_fold(&self.decoded(), "url") => {
                let skip = |p: &Self, mut i: usize| {
                    while p.at(i).kind == T::Whitespace {
                        i += 1;
                    }
                    i
                };
                let at = skip(self, self.index + 1);
                let string = self.at(at);
                let close = skip(self, at + 1);
                if string.kind == T::String
                    && matches!(self.at(close).kind, T::CloseParen | T::EndOfFile)
                {
                    let text = string.decoded(self.contents).into_owned();
                    self.index = close;
                    self.expect_matching(T::CloseParen, Some(t.end - 1));
                    return Some((text, string.start, string.end));
                }
            }
            _ => {}
        }
        self.expect(T::Url);
        None
    }

    fn at_rule(&mut self, context: Context) -> Rule {
        let at = self.current();
        let at_token = self.decoded().into_owned();
        let name = at_token.to_lowercase();
        let mut kind = special_at_rule(&name);
        self.advance();
        let prelude_start = self.index;
        let is = |data| Rule::new(at.start, data);
        let parsed = match name.as_str() {
            "charset" => {
                if context.charset == Validity::Valid {
                    kind = AtRule::Empty;
                    self.expect(T::Whitespace);
                    if self.peek(T::String) {
                        let encoding = self.decoded().into_owned();
                        if !equal_fold(&encoding, "UTF-8") {
                            let text = format!(
                                "\"UTF-8\" will be used instead of unsupported charset \"{encoding}\""
                            );
                            let start = self.current().start;
                            self.log.warning(start, text);
                        }
                        self.advance();
                        self.expect(T::Semicolon);
                        return is(R::AtCharset(encoding));
                    }
                    self.expect(T::String);
                } else {
                    let text = "\"@charset\" must be the first rule in the file";
                    self.log.warning(at.start, text);
                }
                Err(Abort)
            }
            "import" => match context.import {
                Validity::Invalid => {
                    let text = "\"@import\" is only valid at the top level";
                    self.log.warning(at.start, text);
                    Err(Abort)
                }
                Validity::InvalidAfter => {
                    let text = "All \"@import\" rules must come first";
                    self.log.warning(at.start, text);
                    Err(Abort)
                }
                Validity::Valid => {
                    kind = AtRule::Empty;
                    self.import_rule()
                }
            },
            "keyframes" | "-webkit-keyframes" | "-moz-keyframes" | "-ms-keyframes"
            | "-o-keyframes" => self.keyframes_rule(&at_token, prelude_start),
            "layer" => self.layer_rule(context),
            "media" => self.media_rule(context),
            "scope" => self.scope_rule(context),
            _ => {
                if kind == AtRule::Unknown && name == "namespace" {
                    let text = "\"@namespace\" rules are not supported";
                    self.log.warning(at.start, text);
                }
                Err(Abort)
            }
        };
        if let Ok(data) = parsed {
            return is(data);
        }

        // Any prelude.
        self.index = prelude_start;
        loop {
            match self.current().kind {
                T::OpenBrace | T::EndOfFile => break,
                T::Semicolon | T::CloseBrace => {
                    if kind == AtRule::QualifiedOrEmpty {
                        break;
                    }
                    let prelude = self.convert(prelude_start, self.index, Convert::default());
                    if matches!(kind, AtRule::Empty | AtRule::Unknown) {
                        self.expect(T::Semicolon);
                    } else {
                        self.expect(T::OpenBrace);
                        self.eat(T::Semicolon);
                    }
                    return is(R::UnknownAt {
                        at_token,
                        prelude,
                        block: None,
                    });
                }
                _ => self.component_value(),
            }
        }
        let mut prelude = self.convert(prelude_start, self.index, Convert::default());
        let block_start = self.index;
        match kind {
            AtRule::Empty => {
                // There should be no block.
                self.expect(T::Semicolon);
                self.block(T::OpenBrace, T::CloseBrace);
                let block = self.convert(block_start, self.index, Convert::default());
                is(R::UnknownAt {
                    at_token,
                    prelude,
                    block: Some(block),
                })
            }
            AtRule::Declarations | AtRule::InheritContext => {
                let matching = self.current().start;
                self.expect(T::OpenBrace);
                let rules = if kind == AtRule::Declarations {
                    self.declarations(false)
                } else {
                    self.context_rules(context)
                };
                let close = self.close_brace(matching);
                let names_first = match name.as_str() {
                    "counter-style" => prelude.len() == 1,
                    "container" => prelude.first().is_some_and(|t| !equal_fold(&t.text, "not")),
                    _ => false,
                };
                if let Some(t) = prelude.first_mut()
                    && names_first
                    && t.kind == T::Ident
                {
                    t.kind = T::Symbol;
                    self.symbol(t.loc, &t.text);
                }
                is(R::KnownAt {
                    at_token,
                    prelude,
                    rules: Some(rules),
                    close,
                })
            }
            AtRule::QualifiedOrEmpty => {
                let matching = self.current().start;
                let (rules, close) = if self.eat(T::OpenBrace) {
                    let rules = self.rules(false);
                    let close = self.close_brace(matching);
                    (Some(rules), close)
                } else {
                    self.expect(T::Semicolon);
                    (None, 0)
                };
                is(R::KnownAt {
                    at_token,
                    prelude,
                    rules,
                    close,
                })
            }
            AtRule::Unknown => {
                self.block(T::OpenBrace, T::CloseBrace);
                let options = Convert {
                    allow_imports: true,
                    ..Convert::default()
                };
                let block = self.convert(block_start, self.index, options);
                is(R::UnknownAt {
                    at_token,
                    prelude,
                    block: Some(block),
                })
            }
        }
    }

    /// The rules of a block that has what is around it.
    fn context_rules(&mut self, context: Context) -> Vec<Rule> {
        if context.is_declaration_list {
            self.declarations(context.can_inline_no_op_nesting)
        } else {
            self.rules(false)
        }
    }

    /// Where the `}` that goes with the `{` at `matching` is; 0 when it is not
    /// there.
    fn close_brace(&mut self, matching: usize) -> usize {
        let close = self.current().start;
        if self.expect_matching(T::CloseBrace, Some(matching)) {
            close
        } else {
            0
        }
    }

    fn import_rule(&mut self) -> Result<R, Abort> {
        self.eat(T::Whitespace);
        let (path, start, end) = self.url_or_string().ok_or(Abort)?;
        let mut conditions = ImportConditions::default();
        let mut from = self.index;
        let mut condition = |p: &mut Self, name: &str, also_word: bool| {
            p.eat(T::Whitespace);
            let is_kind = p.peek(T::Function) || also_word && p.peek(T::Ident);
            if !is_kind || !equal_fold(&p.decoded(), name) {
                return Vec::new();
            }
            p.component_value();
            let mut tokens = p.convert(from, p.index, Convert::default());
            from = p.index;
            if let Some(t) = tokens.first_mut() {
                t.whitespace = 0;
            }
            tokens
        };
        conditions.layers = condition(self, "layer", true);
        conditions.supports = condition(self, "supports", false);
        conditions.queries = self.media_queries(|kind| {
            matches!(
                kind,
                T::Semicolon | T::OpenBrace | T::CloseBrace | T::EndOfFile
            )
        });
        if self.peek(T::OpenBrace) {
            return Err(Abort);
        }
        let is_empty = conditions.layers.is_empty()
            && conditions.supports.is_empty()
            && conditions.queries.is_empty();
        self.expect(T::Semicolon);
        let record = self.records.len();
        self.records.push(ImportRecord {
            path,
            start,
            end,
            is_url: false,
            is_unused: false,
            is_quoted: false,
        });
        if !self.has_seen_import {
            self.has_seen_import = true;
            self.layers_pre_import = std::mem::take(&mut self.layers_post_import);
        }
        Ok(R::AtImport {
            record,
            conditions: (!is_empty).then_some(conditions),
        })
    }

    fn keyframes_rule(&mut self, at_token: &str, prelude_start: usize) -> Result<R, Abort> {
        self.eat(T::Whitespace);
        let name_loc = self.current().start;
        let name = self.decoded().into_owned();
        if self.peek(T::Ident) {
            if is_invalid_animation_name(&name) {
                let text =
                    format!("Cannot use \"{name}\" as a name for \"@keyframes\" without quotes");
                let start = self.current().start;
                self.log.warning(start, text);
                return Err(Abort);
            }
            self.advance();
        } else if self.peek(T::String) {
            // Chrome only takes an identifier.
            self.advance();
            if is_invalid_animation_name(&name) {
                return Err(Abort);
            }
        } else {
            self.expect(T::Ident);
            return Err(Abort);
        }
        self.eat(T::Whitespace);
        let block_start = self.index;
        let matching = self.current().start;
        if !self.expect(T::OpenBrace) {
            return Err(Abort);
        }
        if let Some((blocks, close)) = self.keyframe_blocks() {
            return Ok(R::AtKeyframes {
                at_token: at_token.to_string(),
                name: self.symbol(name_loc, &name),
                blocks,
                close,
            });
        }
        while !self.peek(T::CloseBrace) && !self.peek(T::EndOfFile) {
            self.component_value();
        }
        self.expect_matching(T::CloseBrace, Some(matching));
        let prelude = self.convert(prelude_start, block_start, Convert::default());
        let options = Convert {
            allow_imports: true,
            ..Convert::default()
        };
        let block = self.convert(block_start, self.index, options);
        Ok(R::UnknownAt {
            at_token: at_token.to_string(),
            prelude,
            block: Some(block),
        })
    }

    /// The blocks and where the `}` is. `None` after a syntax error.
    fn keyframe_blocks(&mut self) -> Option<(Vec<KeyframeBlock>, usize)> {
        let mut blocks = Vec::new();
        loop {
            match self.current().kind {
                T::Whitespace => {
                    self.advance();
                    continue;
                }
                T::CloseBrace => {
                    let close = self.current().start;
                    self.advance();
                    return Some((blocks, close));
                }
                T::EndOfFile => return None,
                T::OpenBrace => {
                    self.expect(T::Percentage);
                    return None;
                }
                _ => {}
            }
            let mut selectors = Vec::new();
            let mut first_loc = 0;
            loop {
                let t = self.current();
                match t.kind {
                    T::Whitespace => self.advance(),
                    T::OpenBrace => {
                        self.advance();
                        let rules = self.declarations(false);
                        let close = self.close_brace(t.start);
                        // `from {}` does nothing.
                        if !self.minify_syntax || !rules.is_empty() {
                            blocks.push(KeyframeBlock {
                                selectors,
                                rules,
                                loc: first_loc,
                                close,
                            });
                        }
                        break;
                    }
                    T::CloseBrace | T::EndOfFile => {
                        self.expect(T::OpenBrace);
                        return None;
                    }
                    T::Ident | T::Percentage => {
                        if first_loc == 0 {
                            first_loc = t.start;
                        }
                        let mut text = self.decoded().into_owned();
                        if t.kind == T::Ident {
                            if equal_fold(&text, "from") {
                                if self.minify_syntax {
                                    text = "0%".to_string();
                                }
                            } else if !equal_fold(&text, "to") {
                                self.expect(T::Percentage);
                            }
                        } else if self.minify_syntax && text == "100%" {
                            text = "to".to_string();
                        }
                        selectors.push(text);
                        self.advance();
                        self.eat(T::Whitespace);
                        if self.eat(T::Comma) {
                            self.eat(T::Whitespace);
                            if !self.peek(T::Ident) && !self.peek(T::Percentage) {
                                self.expect(T::Percentage);
                                return None;
                            }
                        } else if !matches!(
                            self.current().kind,
                            T::OpenBrace | T::CloseBrace | T::EndOfFile
                        ) {
                            self.expect(T::Comma);
                            return None;
                        }
                    }
                    _ => {
                        self.expect(T::Percentage);
                        return None;
                    }
                }
            }
        }
    }

    fn layer_rule(&mut self, context: Context) -> Result<R, Abort> {
        let mut names: Vec<Vec<String>> = Vec::new();
        self.eat(T::Whitespace);
        if self.peek(T::Ident) {
            loop {
                let mut name = vec![self.layer_name()?];
                loop {
                    self.eat(T::Whitespace);
                    if !self.eat(T::DelimDot) {
                        break;
                    }
                    self.eat(T::Whitespace);
                    name.push(self.layer_name()?);
                }
                names.push(name);
                self.eat(T::Whitespace);
                if !self.eat(T::Comma) {
                    break;
                }
                self.eat(T::Whitespace);
            }
        }
        let matching = self.current().start;
        if names.len() <= 1 && self.eat(T::OpenBrace) {
            self.record_layers(&names);
            let enclosing = self.enclosing_layer.clone();
            match names.first() {
                Some(name) => self.enclosing_layer.extend(name.iter().cloned()),
                None => self.anonymous_layers += 1,
            }
            let rules = self.context_rules(context);
            if names.is_empty() {
                self.anonymous_layers -= 1;
            }
            self.enclosing_layer = enclosing;
            let close = self.close_brace(matching);
            return Ok(R::AtLayer {
                names,
                rules: Some(rules),
                close,
            });
        }
        let has_end = !names.is_empty() && self.eat(T::Semicolon);
        if !has_end {
            match self.current().kind {
                T::EndOfFile => {
                    self.expect(T::Semicolon);
                }
                T::CloseBrace => {
                    self.expect(T::Semicolon);
                    if context.is_top_level {
                        return Err(Abort);
                    }
                }
                T::OpenBrace => {
                    self.expect(T::Semicolon);
                    return Err(Abort);
                }
                _ => {
                    self.unexpected();
                    return Err(Abort);
                }
            }
        }
        self.record_layers(&names);
        Ok(R::AtLayer {
            names,
            rules: None,
            close: 0,
        })
    }

    fn layer_name(&mut self) -> Result<String, Abort> {
        let t = self.current();
        let text = self.decoded().into_owned();
        if !self.expect(T::Ident) {
            return Err(Abort);
        }
        if matches!(text.as_str(), "initial" | "inherit" | "unset") {
            let message = format!("\"{text}\" cannot be used as a layer name");
            self.log.warning(t.start, message);
            self.previous_error = Some(t.start);
            return Err(Abort);
        }
        Ok(text)
    }

    fn media_rule(&mut self, context: Context) -> Result<R, Abort> {
        let queries = self.media_queries(|kind| kind == T::OpenBrace);
        let matching = self.current().start;
        if !self.expect(T::OpenBrace) {
            return Err(Abort);
        }
        self.enclosing_at_media.push(queries.clone());
        let rules = self.context_rules(context);
        self.enclosing_at_media.pop();
        let close = self.close_brace(matching);
        Ok(R::AtMedia {
            queries,
            rules,
            close,
        })
    }

    fn scope_rule(&mut self, context: Context) -> Result<R, Abort> {
        let options = SelectorOptions {
            stop_on_close_paren: true,
            ..SelectorOptions::default()
        };
        let limit = |p: &mut Self| {
            let selectors = p.selector_list(options).ok_or(Abort)?;
            if !p.expect(T::CloseParen) {
                return Err(Abort);
            }
            Ok(selectors)
        };
        self.eat(T::Whitespace);
        let mut start = None;
        if self.eat(T::OpenParen) {
            start = Some(limit(self)?);
            self.eat(T::Whitespace);
        }
        let mut end = None;
        if equal_fold(&self.decoded(), "to") && self.eat(T::Ident) {
            self.eat(T::Whitespace);
            if !self.expect(T::OpenParen) {
                return Err(Abort);
            }
            end = Some(limit(self)?);
        }
        self.eat(T::Whitespace);
        let matching = self.current().start;
        if !self.expect(T::OpenBrace) {
            return Err(Abort);
        }
        let rules = self.context_rules(context);
        let close = self.close_brace(matching);
        Ok(R::AtScope {
            start,
            end,
            rules,
            close,
        })
    }

    pub fn convert_any(&mut self, start: usize, end: usize) -> Vec<Token> {
        self.convert(start, end, Convert::default())
    }

    fn convert(&mut self, start: usize, end: usize, options: Convert) -> Vec<Token> {
        self.convert_until(start, end, T::EndOfFile, options).0
    }

    /// Makes component values of the tokens `start..end`, up to the first `close`.
    /// Returns the place after it.
    fn convert_until(
        &mut self,
        start: usize,
        end: usize,
        close: T,
        mut options: Convert,
    ) -> (Vec<Token>, usize) {
        let mut result: Vec<Token> = Vec::new();
        let mut next_whitespace = 0;
        // The white space of `--name:` is part of its value.
        if !options.verbatim_whitespace {
            let mut tokens = self.tokens[start..end]
                .iter()
                .filter(|t| t.kind != T::Whitespace);
            options.verbatim_whitespace = tokens
                .next()
                .is_some_and(|t| t.kind == T::Ident && t.decoded(self.contents).starts_with("--"))
                && tokens.next().is_some_and(|t| t.kind == T::Colon);
        }
        let mut i = start;
        while i < end {
            let t = self.tokens[i];
            i += 1;
            if t.kind == close {
                break;
            }
            let text = t.decoded(self.contents).into_owned();
            let whitespace = std::mem::take(&mut next_whitespace);
            let last_kind = result.last().map(|t| t.kind);
            if options.is_inside_calc
                && t.kind.is_numeric()
                && last_kind.is_some_and(T::is_numeric)
                && let Some(sign @ ('+' | '-')) = text.chars().next()
            {
                let message = format!(
                    "The \"{sign}\" operator only works if there is whitespace on both sides"
                );
                self.log.warning(t.start, message);
            }
            let mut token = Token::new(t.kind, text, t.start).with_whitespace(whitespace);
            match t.kind {
                T::Whitespace => {
                    if let Some(last) = result.last_mut() {
                        last.whitespace |= WHITESPACE_AFTER;
                    }
                    next_whitespace = WHITESPACE_BEFORE;
                    continue;
                }
                T::DelimPlus | T::DelimMinus if options.is_inside_calc && i < end => {
                    let text = &token.text;
                    if last_kind.is_none_or(|k| k == T::Comma) {
                        let message = format!(
                            "\"{text}\" can only be used as an infix operator, not a prefix operator"
                        );
                        self.log.warning(t.start, message);
                    } else if whitespace != WHITESPACE_BEFORE
                        || self.tokens[i].kind != T::Whitespace
                    {
                        let message = format!(
                            "The \"{text}\" operator only works if there is whitespace on both sides"
                        );
                        self.log.warning(t.start, message);
                    }
                }
                T::Number if self.minify_syntax => {
                    if let Some(mangled) = mangle_number(&token.text) {
                        token.text = mangled;
                    }
                }
                T::Percentage if self.minify_syntax => {
                    if let Some(mangled) = mangle_number(token.percentage()) {
                        token.text = mangled + "%";
                    }
                }
                T::Dimension => {
                    token.unit_offset = t.unit_offset;
                    if self.minify_syntax {
                        if let Some(mangled) = mangle_number(token.dimension_value()) {
                            token.text = mangled.clone() + token.dimension_unit();
                            token.unit_offset = mangled.len();
                        }
                        let dimension =
                            mangle_dimension(token.dimension_value(), token.dimension_unit());
                        if let Some((value, unit)) = dimension {
                            token.unit_offset = value.len();
                            token.text = value + &unit;
                        }
                    }
                }
                T::Url => {
                    token.record =
                        self.add_url(std::mem::take(&mut token.text), t.start, t.end, options);
                }
                T::Function => {
                    let mut nested = options;
                    nested.verbatim_whitespace |= equal_fold(&token.text, "var");
                    nested.is_inside_calc |= equal_fold(&token.text, "calc");
                    let (mut children, rest) = self.convert_until(i, end, T::CloseParen, nested);
                    i = rest;
                    if self.minify_syntax && equal_fold(&token.text, "calc") {
                        token.children = Some(children);
                        token = self.try_to_reduce_calc(token);
                        children = token.children.take().unwrap_or_default();
                        if token.kind != T::Function {
                            result.push(token);
                            continue;
                        }
                    }
                    if equal_fold(&token.text, "url")
                        && children.len() == 1
                        && children[0].kind == T::String
                    {
                        token.kind = T::Url;
                        token.text = String::new();
                        let path = std::mem::take(&mut children[0].text);
                        token.record =
                            self.add_url(path, t.start, self.tokens[rest - 1].end, options);
                    } else {
                        token.children = Some(children);
                    }
                }
                T::OpenParen | T::OpenBracket | T::OpenBrace => {
                    let close = match t.kind {
                        T::OpenParen => T::CloseParen,
                        T::OpenBracket => T::CloseBracket,
                        _ => T::CloseBrace,
                    };
                    let (mut children, rest) = self.convert_until(i, end, close, options);
                    i = rest;
                    if t.kind == T::OpenBrace
                        && !options.verbatim_whitespace
                        && !self.minify_whitespace
                    {
                        if let Some(first) = children.first_mut() {
                            first.whitespace |= WHITESPACE_BEFORE;
                        }
                        if let Some(last) = children.last_mut() {
                            last.whitespace |= WHITESPACE_AFTER;
                        }
                    }
                    token.children = Some(children);
                }
                _ => {}
            }
            result.push(token);
        }
        if !options.verbatim_whitespace {
            for i in 0..result.len() {
                if i == 0 {
                    result[i].whitespace &= !WHITESPACE_BEFORE;
                }
                if i + 1 == result.len() {
                    result[i].whitespace &= !WHITESPACE_AFTER;
                }
                if result[i].kind == T::Comma {
                    result[i].whitespace &= !WHITESPACE_BEFORE;
                    if i > 0 {
                        result[i - 1].whitespace &= !WHITESPACE_AFTER;
                    }
                    if self.minify_whitespace {
                        result[i].whitespace &= !WHITESPACE_AFTER;
                        if let Some(next) = result.get_mut(i + 1) {
                            next.whitespace &= !WHITESPACE_BEFORE;
                        }
                    } else {
                        result[i].whitespace |= WHITESPACE_AFTER;
                        if let Some(next) = result.get_mut(i + 1) {
                            next.whitespace |= WHITESPACE_BEFORE;
                        }
                    }
                }
            }
        } else if result.is_empty() && next_whitespace == WHITESPACE_BEFORE {
            result.push(Token::new(T::Whitespace, "", 0));
        }
        (result, i)
    }

    fn add_url(&mut self, path: String, start: usize, end: usize, options: Convert) -> usize {
        self.records.push(ImportRecord {
            path,
            start,
            end,
            is_url: true,
            is_unused: !options.allow_imports,
            is_quoted: false,
        });
        self.records.len() - 1
    }

    fn selector_rule(&mut self, is_top_level: bool, options: SelectorOptions) -> Rule {
        let prelude_start = self.index;
        if let Some(selectors) = self.selector_list(options) {
            // `a, b::before { & { ... } }` applies to `a` only.
            let can_inline = !selectors.iter().any(ComplexSelector::uses_pseudo_element);
            let matching = self.current().start;
            if self.expect(T::OpenBrace) {
                self.in_selector += 1;
                let rules = self.declarations(can_inline);
                self.in_selector -= 1;
                let close = self.close_brace(matching);
                let start = self.tokens[prelude_start].start;
                let data = R::Selector {
                    selectors,
                    rules,
                    close,
                };
                return Rule::new(start, data);
            }
        }
        // The problem was already reported.
        self.index = prelude_start;
        let start = self.current().start;
        loop {
            match self.current().kind {
                T::OpenBrace | T::EndOfFile => break,
                T::CloseBrace if !is_top_level => break,
                T::Semicolon if options.is_declaration_context => {
                    let tokens = self.convert(prelude_start, self.index, Convert::default());
                    return Rule::new(start, R::BadDeclaration(tokens));
                }
                _ => self.component_value(),
            }
        }
        let prelude = self.convert(prelude_start, self.index, Convert::default());
        let matching = self.current().start;
        let mut rules = Vec::new();
        let mut close = 0;
        if self.eat(T::OpenBrace) {
            rules = self.declarations(false);
            close = self.close_brace(matching);
        }
        let data = R::Qualified {
            prelude,
            rules,
            close,
        };
        Rule::new(start, data)
    }

    fn scan_for_end_of_rule(&self) -> EndOfRule {
        #[derive(PartialEq)]
        enum Custom {
            Name,
            Colon,
            Accept,
            Reject,
        }
        let mut stack = Vec::new();
        // The value of `--name:` may have blocks.
        let mut custom = Custom::Name;
        for (i, t) in self.tokens.iter().enumerate().skip(self.index) {
            custom = match custom {
                Custom::Name
                    if t.kind == T::Ident && self.contents[t.start..].starts_with("--") =>
                {
                    Custom::Colon
                }
                Custom::Colon if t.kind == T::Colon => Custom::Accept,
                Custom::Name | Custom::Colon if t.kind != T::Whitespace => Custom::Reject,
                c => c,
            };
            match t.kind {
                T::Semicolon if stack.is_empty() => return EndOfRule::Semicolon(i),
                T::Function | T::OpenParen => stack.push(T::CloseParen),
                T::OpenBracket => stack.push(T::CloseBracket),
                T::OpenBrace => {
                    if stack.is_empty() && custom != Custom::Accept {
                        return EndOfRule::OpenBrace;
                    }
                    stack.push(T::CloseBrace);
                }
                T::CloseParen | T::CloseBracket | T::CloseBrace => {
                    if stack.last() == Some(&t.kind) {
                        stack.pop();
                    } else if t.kind == T::CloseBrace {
                        return EndOfRule::Unknown;
                    }
                }
                _ => {}
            }
        }
        EndOfRule::Unknown
    }

    fn declaration(&mut self) -> Rule {
        let key_start = self.index;
        let key = self.tokens[key_start];
        let key_is_ident = self.expect(T::Ident);
        let mut is_valid = false;
        if key_is_ident {
            self.eat(T::Whitespace);
            is_valid = self.eat(T::Colon);
        }
        let value_start = self.index;
        while !matches!(
            self.current().kind,
            T::EndOfFile | T::Semicolon | T::CloseBrace
        ) {
            self.component_value();
        }
        if !is_valid {
            if key_is_ident && self.previous_error.is_none_or(|e| key.end > e) {
                self.previous_error = Some(key.end);
                self.log.warning(key.end, "Expected \":\"");
            }
            let tokens = self.convert(key_start, self.index, Convert::default());
            return Rule::new(key.start, R::BadDeclaration(tokens));
        }
        let key_text = key.decoded(self.contents).into_owned();
        let verbatim_whitespace = key_text.starts_with("--");

        // `!important` at the end, whose parts may have white space after them.
        let mut value_end = self.index;
        let before = |end: usize| {
            let kind = |i: usize| self.tokens[i].kind;
            let mut i = end;
            if i > value_start && kind(i - 1) == T::Whitespace {
                i -= 1;
            }
            (i > value_start).then(|| i - 1)
        };
        let mut important = false;
        if let Some(word) = before(value_end)
            && self.tokens[word].kind == T::Ident
            && equal_fold(&self.tokens[word].decoded(self.contents), "important")
            && let Some(mark) = before(word)
            && self.tokens[mark].kind == T::DelimExclamation
        {
            value_end = mark;
            important = true;
        }
        let options = Convert {
            allow_imports: true,
            verbatim_whitespace,
            is_inside_calc: false,
        };
        let mut value = self.convert(value_start, value_end, options);
        if let Some(first) = value.first_mut().filter(|_| !verbatim_whitespace) {
            if self.minify_whitespace {
                first.whitespace &= !WHITESPACE_BEFORE;
            } else {
                first.whitespace |= WHITESPACE_BEFORE;
            }
        }
        let lower = key_text.to_lowercase();
        let known = decl_table::known(&lower);
        if known.is_empty()
            && let Some(corrected) = decl_table::correct_typo(&lower)
        {
            let text = format!(
                "\"{key_text}\" is not a known CSS property (did you mean \"{corrected}\"?)"
            );
            self.log.warning(key.start, text);
        }
        Rule::new(
            key.start,
            R::Declaration(Declaration {
                key: known,
                key_text,
                value,
                important,
            }),
        )
    }

    pub fn component_value(&mut self) {
        match self.current().kind {
            T::Function => self.block(T::Function, T::CloseParen),
            T::OpenParen => self.block(T::OpenParen, T::CloseParen),
            T::OpenBrace => self.block(T::OpenBrace, T::CloseBrace),
            T::OpenBracket => self.block(T::OpenBracket, T::CloseBracket),
            T::EndOfFile => self.unexpected(),
            _ => self.advance(),
        }
    }

    fn block(&mut self, open: T, close: T) {
        let matching = self.current().end.saturating_sub(1);
        if !self.expect(open) {
            return;
        }
        while !self.eat(close) {
            if self.peek(T::EndOfFile) {
                self.expect_matching(close, Some(matching));
                return;
            }
            self.component_value();
        }
    }

    /// Removes empty rules and joins rules with the same content.
    fn mangle_rules(&mut self, rules: Vec<Rule>, is_top_level: bool) -> Vec<Rule> {
        let mut mangled: Vec<Rule> = Vec::with_capacity(rules.len());
        // Where the last rule that is not a comment is in `mangled`.
        let mut previous: Option<usize> = None;
        for mut rule in rules {
            let mut is_comment = false;
            match &mut rule.data {
                // Empty keyframes still dispatch the events of animations.
                R::AtKeyframes { .. } => {}
                R::AtLayer { names, rules, .. } => {
                    if rules.as_ref().is_none_or(Vec::is_empty) && !names.is_empty() {
                        // It still sets the order of the layers.
                        *rules = None;
                    } else if names.len() == 1
                        && let Some([only]) = rules.as_deref()
                        && let R::AtLayer {
                            names: inner_names,
                            rules: inner_rules,
                            ..
                        } = &only.data
                        && inner_names.len() == 1
                    {
                        // `@layer a { @layer b { ... } }` is `@layer a.b { ... }`.
                        let mut name = names[0].clone();
                        name.extend(inner_names[0].iter().cloned());
                        let inner = inner_rules.clone();
                        names[0] = name;
                        *rules = inner;
                    }
                }
                R::KnownAt {
                    at_token, rules, ..
                } => {
                    if rules.as_ref().is_none_or(Vec::is_empty) && can_be_removed_if_empty(at_token)
                    {
                        continue;
                    }
                }
                R::AtMedia { queries, rules, .. } => {
                    if rules.is_empty() {
                        continue;
                    }
                    // The conditions of a `@media` around it.
                    let urls = Urls {
                        records: self.records,
                        between_files: false,
                    };
                    if self
                        .enclosing_at_media
                        .iter()
                        .any(|q| urls.queries(queries, q))
                    {
                        mangled.append(rules);
                        continue;
                    }
                }
                R::Selector {
                    selectors, rules, ..
                } => {
                    if rules.is_empty() {
                        continue;
                    }
                    // `a { color: red } b { color: red }` is `a, b { color: red }`.
                    let urls = Urls {
                        records: self.records,
                        between_files: false,
                    };
                    if let Some(at) = previous
                        && let R::Selector {
                            selectors: previous_selectors,
                            rules: previous_rules,
                            ..
                        } = &mut mangled[at].data
                        && urls.rules(rules, previous_rules)
                        && is_safe_selectors(selectors)
                        && is_safe_selectors(previous_selectors)
                    {
                        for sel in selectors.drain(..) {
                            if !previous_selectors.iter().any(|p| urls.selector(&sel, p)) {
                                previous_selectors.push(sel);
                            }
                        }
                        continue;
                    }
                }
                R::Comment(_) => is_comment = true,
                _ => {}
            }
            if !is_comment {
                previous = Some(mangled.len());
            }
            mangled.push(rule);
        }
        // The rules of the top level are mangled by the linker.
        if !is_top_level {
            mangled = DeadRuleRemover::default().remove(mangled, self.records);
        }
        mangled
    }
}

fn can_be_removed_if_empty(at_token: &str) -> bool {
    matches!(
        at_token,
        "media"
            | "supports"
            | "font-face"
            | "page"
            | "bottom-center"
            | "bottom-left-corner"
            | "bottom-left"
            | "bottom-right-corner"
            | "bottom-right"
            | "left-bottom"
            | "left-middle"
            | "left-top"
            | "right-bottom"
            | "right-middle"
            | "right-top"
            | "top-center"
            | "top-left-corner"
            | "top-left"
            | "top-right-corner"
            | "top-right"
            | "scope"
            | "font-palette-values"
            | "container"
    )
}

/// Whether the selectors work in any browser that a user may still have (IE 7
/// and later): a rule joined with them is never dropped.
pub(crate) fn is_safe_selectors(selectors: &[ComplexSelector]) -> bool {
    const ELEMENTS: [&str; 75] = [
        "a",
        "abbr",
        "address",
        "area",
        "b",
        "base",
        "blockquote",
        "body",
        "br",
        "button",
        "caption",
        "cite",
        "code",
        "col",
        "colgroup",
        "dd",
        "del",
        "dfn",
        "div",
        "dl",
        "dt",
        "em",
        "embed",
        "fieldset",
        "form",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "head",
        "hr",
        "html",
        "i",
        "iframe",
        "img",
        "input",
        "ins",
        "kbd",
        "label",
        "legend",
        "li",
        "link",
        "map",
        "menu",
        "meta",
        "noscript",
        "object",
        "ol",
        "optgroup",
        "option",
        "p",
        "param",
        "pre",
        "q",
        "ruby",
        "s",
        "samp",
        "script",
        "select",
        "small",
        "span",
        "strong",
        "style",
        "sub",
        "sup",
        "table",
        "tbody",
        "td",
        "textarea",
        "tfoot",
        "th",
        "thead",
        "title",
    ];
    const MORE: [&str; 4] = ["tr", "u", "ul", "var"];
    selectors.iter().flat_map(|c| &c.0).all(|compound| {
        if !compound.nesting_locs.is_empty() || compound.combinator.is_some() {
            return false;
        }
        if let Some(ts) = &compound.type_selector {
            if ts.prefix.is_some() {
                return false;
            }
            let name = ts.name.text.as_str();
            if ts.name.kind == T::Ident && !ELEMENTS.contains(&name) && !MORE.contains(&name) {
                return false;
            }
        }
        compound.subclasses.iter().all(|ss| match &ss.data {
            SS::Attribute { modifier, .. } => modifier.is_none(),
            SS::Pseudo {
                name,
                args,
                is_element,
            } => {
                args.is_none()
                    && !is_element
                    && matches!(
                        name.as_str(),
                        "active" | "first-child" | "hover" | "link" | "visited"
                    )
            }
            SS::PseudoList { .. } => false,
            SS::Hash(_) | SS::Class(_) => true,
        })
    })
}

/// Moves the point of a number by `offset` places (`shiftDot`).
pub(crate) fn shift_dot(text: &str, offset: isize) -> Option<String> {
    if text.contains(['e', 'E']) {
        return None;
    }
    let (sign, text) = match text.as_bytes().first() {
        Some(b'-' | b'+') => text.split_at(1),
        _ => ("", text),
    };
    let mut digits: Vec<u8> = text.bytes().collect();
    let mut dot = match digits.iter().position(|b| *b == b'.') {
        Some(at) => {
            digits.remove(at);
            at as isize
        }
        None => digits.len() as isize,
    };
    dot += offset;
    while !digits.is_empty() && dot > 0 && digits[0] == b'0' {
        digits.remove(0);
        dot -= 1;
    }
    while !digits.is_empty() && digits.len() as isize > dot && digits[digits.len() - 1] == b'0' {
        digits.pop();
    }
    let digits = String::from_utf8(digits).ok()?;
    if dot >= digits.len() as isize {
        let zeros = "0".repeat((dot - digits.len() as isize) as usize);
        return Some(format!("{sign}{digits}{zeros}"));
    }
    let (digits, dot) = if dot < 0 {
        (format!("{}{digits}", "0".repeat((-dot) as usize)), 0)
    } else {
        (digits, dot as usize)
    };
    Some(format!("{sign}{}.{}", &digits[..dot], &digits[dot..]))
}

/// Writes a time in `s` or `ms`, whichever is shorter (`mangleDimension`).
pub(crate) fn mangle_dimension(value: &str, unit: &str) -> Option<(String, String)> {
    if equal_fold(unit, "ms")
        && let Some(shifted) = shift_dot(value, -3)
        && shifted.len() + 1 < value.len() + 2
    {
        return Some((shifted, "s".to_string()));
    }
    if equal_fold(unit, "s")
        && let Some(shifted) = shift_dot(value, 3)
        && shifted.len() + 2 < value.len() + 1
    {
        return Some((shifted, "ms".to_string()));
    }
    None
}

/// A shorter way to write a number (`mangleNumber`); `None` when there is none.
pub(crate) fn mangle_number(original: &str) -> Option<String> {
    let mut t = original.to_string();
    if let Some(dot) = t.find('.') {
        while t.ends_with('0') {
            t.pop();
        }
        if dot + 1 == t.len() {
            t.truncate(dot);
            if t.is_empty() || t == "+" || t == "-" {
                t.push('0');
            }
        } else {
            let b = t.as_bytes();
            if b.len() >= 3 && b[0] == b'0' && b[1] == b'.' && b[2].is_ascii_digit() {
                t.remove(0);
            } else if b.len() >= 4
                && matches!(b[0], b'+' | b'-')
                && b[1] == b'0'
                && b[2] == b'.'
                && b[3].is_ascii_digit()
            {
                t.remove(1);
            }
        }
    }
    (t != original).then_some(t)
}
