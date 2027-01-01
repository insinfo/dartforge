//! Declarations, annotations and constant expressions of a Dart library.

use super::lexer::{NO_MATCH, Tk, TokenStream, is_ident_part, skip_brace_expression, tokenize};
use super::model::*;

const ANGULAR_ANNOTATIONS: [&str; 7] = [
    "Component",
    "Directive",
    "Pipe",
    "Injectable",
    "Service",
    "NgModule",
    "GenerateInjector",
];

/// Scans `source` into its directives and declarations.
///
/// # Examples
///
/// ```
/// let info = dartforge_ngx_generator::scanner::scan_dart_library("@Component(selector: 'a') class A {}");
/// assert_eq!(info.classes[0].annotations[0].name, "Component");
/// ```
pub fn scan_dart_library(source: &str) -> LibraryInfo {
    Parser::new(tokenize(source)).parse()
}

/// Whether `source` has an annotation that could be one of the framework's.
pub fn might_contain_angular_annotations(source: &str) -> bool {
    let b = source.as_bytes();
    let matches_at = |p: usize| {
        ANGULAR_ANNOTATIONS.iter().any(|n| {
            b[p.min(b.len())..].starts_with(n.as_bytes())
                && !b.get(p + n.len()).is_some_and(|&c| is_ident_part(c))
        })
    };
    source.match_indices('@').any(|(pos, _)| {
        let p = pos + 1;
        let mut q = p;
        while q < b.len() && is_ident_part(b[q]) {
            q += 1;
        }
        (q > p && b.get(q) == Some(&b'.') && matches_at(q + 1)) || matches_at(p)
    })
}

#[derive(Default)]
struct ClassBuilder {
    name: String,
    constructors: Vec<Constructor>,
    fields: Vec<Variable>,
    methods: Vec<Method>,
}

#[derive(Default, Clone, Copy)]
struct Mods {
    is_external: bool,
    is_static: bool,
    is_final: bool,
    is_const: bool,
    is_var: bool,
    is_late: bool,
}

#[derive(Default)]
struct Clauses {
    supers: Vec<String>,
    mixins: Vec<String>,
    interfaces: Vec<String>,
    on: Vec<String>,
}

struct Parser<'a> {
    ts: TokenStream<'a>,
    src: &'a str,
    eof: usize,
    prefixes: Vec<String>,
    info: LibraryInfo,
    /// One past the last token of the expression parsed last.
    pe: usize,
}

impl<'a> Parser<'a> {
    fn new(ts: TokenStream<'a>) -> Self {
        Parser {
            src: ts.source,
            eof: ts.eof_index,
            ts,
            prefixes: Vec::new(),
            info: LibraryInfo::default(),
            pe: 0,
        }
    }

    fn parse(mut self) -> LibraryInfo {
        let mut i = 0;
        while self.k(i) != Tk::Eof {
            i = self.top_level(i).max(i + 1);
        }
        let mut errors = std::mem::take(&mut self.ts.errors);
        errors.append(&mut self.info.errors);
        self.info.errors = errors;
        self.info
    }

    fn k(&self, i: usize) -> Tk {
        self.ts.kinds.get(i).copied().unwrap_or(Tk::Eof)
    }
    fn st(&self, i: usize) -> usize {
        self.ts.starts[i.min(self.ts.starts.len() - 1)] as usize
    }
    fn en(&self, i: usize) -> usize {
        self.ts.ends[i.min(self.ts.ends.len() - 1)] as usize
    }
    fn mt(&self, i: usize) -> Option<usize> {
        let m = self.ts.matches[i];
        (m != NO_MATCH).then_some(m as usize)
    }
    fn w(&self, i: usize, word: &str) -> bool {
        self.ts.is_word(i.min(self.ts.kinds.len() - 1), word)
    }
    fn id(&self, i: usize) -> bool {
        self.k(i) == Tk::Identifier
    }
    fn lex(&self, i: usize) -> &'a str {
        self.ts.lexeme(i)
    }
    fn txt(&self, from: usize, to: usize) -> &'a str {
        self.ts.text(from, to)
    }

    /// The text of a type, without comments.
    fn type_txt(&self, from: usize, to: usize) -> String {
        if to <= from {
            return String::new();
        }
        let whole = &self.src[self.st(from)..self.en(to - 1)];
        if !whole.contains('/') {
            return whole.to_string();
        }
        let mut b = String::new();
        for t in from..to {
            if t > from && self.src[self.en(t - 1)..self.st(t)].contains([' ', '\n', '\r', '\t']) {
                b.push(' ');
            }
            b.push_str(self.lex(t));
        }
        b
    }

    fn jump(&self, i: usize) -> usize {
        self.mt(i).map_or(self.eof, |m| m + 1)
    }

    fn error(&mut self, message: &str, i: usize) {
        let (offset, end) = (self.st(i), self.en(i));
        self.info.errors.push(ScanError {
            message: message.into(),
            offset,
            end,
        });
    }

    fn is_close(k: Tk) -> bool {
        matches!(
            k,
            Tk::CloseParen | Tk::CloseBracket | Tk::CloseBrace | Tk::Eof
        )
    }

    fn starts_line(&self, i: usize) -> bool {
        for &c in self.src.as_bytes()[..self.st(i)].iter().rev() {
            match c {
                b'\n' | b'\r' => return true,
                b' ' | b'\t' => {}
                _ => return false,
            }
        }
        true
    }

    fn looks_like_prefix(&self, first: &str, second: &str) -> bool {
        if self.prefixes.iter().any(|p| p == first) {
            return true;
        }
        let f = first.as_bytes()[0];
        let s = second.as_bytes();
        let mut idx = 0;
        while idx < s.len() - 1 && s[idx] == b'_' {
            idx += 1;
        }
        (f.is_ascii_lowercase() || f == b'$')
            && (s[0].is_ascii_uppercase() || s[idx].is_ascii_uppercase())
    }

    fn recover(&mut self, mut i: usize, limit: usize, top: bool, message: &str) -> usize {
        self.error(message, i);
        let start = i;
        while i < limit {
            let k = self.k(i);
            match k {
                Tk::Eof => return i,
                Tk::Semicolon => return i + 1,
                Tk::OpenBrace => return self.jump(i),
                Tk::OpenParen | Tk::OpenBracket => {
                    i = self.jump(i);
                    continue;
                }
                _ => {}
            }
            if Self::is_close(k) {
                return if i == start { i + 1 } else { i };
            }
            if i > start && self.starts_line(i) {
                if k == Tk::At {
                    return i;
                }
                if top
                    && k == Tk::Identifier
                    && matches!(
                        self.lex(i),
                        "class"
                            | "abstract"
                            | "base"
                            | "sealed"
                            | "interface"
                            | "mixin"
                            | "enum"
                            | "extension"
                            | "typedef"
                            | "import"
                            | "export"
                            | "part"
                            | "library"
                    )
                {
                    return i;
                }
            }
            i += 1;
        }
        i
    }

    fn top_level(&mut self, mut i: usize) -> usize {
        if self.k(i) == Tk::Semicolon {
            return i + 1;
        }
        let decl_start = i;
        let mut annotations = Vec::new();
        i = self.metadata(i, &mut annotations);
        if self.k(i) == Tk::Eof {
            if !annotations.is_empty() {
                self.error("Dangling metadata", decl_start);
            }
            return i;
        }
        if !self.id(i) {
            if self.k(i) == Tk::OpenParen {
                return self.member(i, self.eof, decl_start, annotations, None);
            }
            return self.recover(i, self.eof, true, "Unexpected token");
        }
        match self.lex(i) {
            "import" if self.k(i + 1) == Tk::String => {
                return self.import_export(i, DirectiveKind::Import, annotations);
            }
            "export" if self.k(i + 1) == Tk::String => {
                return self.import_export(i, DirectiveKind::Export, annotations);
            }
            "part" if self.k(i + 1) == Tk::String || self.w(i + 1, "of") => {
                return self.part(i, annotations);
            }
            "library" if self.k(i + 1) == Tk::Semicolon || self.id(i + 1) => {
                return self.library(i, annotations);
            }
            "typedef" => return self.typedef(i, &annotations),
            _ => {}
        }
        let mut j = i;
        let mut mods = Vec::new();
        loop {
            if self.w(j, "mixin") && self.w(j + 1, "class") {
                mods.push("mixin".to_string());
                j += 1;
                continue;
            }
            if self.id(j)
                && self.id(j + 1)
                && matches!(
                    self.lex(j),
                    "abstract" | "base" | "final" | "interface" | "sealed" | "augment" | "macro"
                )
            {
                mods.push(self.lex(j).to_string());
                j += 1;
                continue;
            }
            break;
        }
        if self.w(j, "class") && self.id(j + 1) {
            return self.class(j, decl_start, mods, annotations, ClassKind::Class);
        }
        if self.w(j, "mixin") && self.id(j + 1) {
            return self.class(j, decl_start, mods, annotations, ClassKind::Mixin);
        }
        if self.w(j, "enum") && self.id(j + 1) {
            return self.class(j, decl_start, mods, annotations, ClassKind::Enum);
        }
        if self.w(j, "extension") && (self.id(j + 1) || self.k(j + 1) == Tk::Lt) {
            return self.extension(j, decl_start, mods, annotations);
        }
        self.member(i, self.eof, decl_start, annotations, None)
    }

    fn string_run(&self, i: usize) -> usize {
        let mut j = i;
        while self.k(j) == Tk::String {
            j += 1;
        }
        j
    }

    fn decoded(&self, from: usize, to: usize) -> String {
        match self.decode_strings(from, to).kind {
            ExprKind::Str { value, .. } => value,
            _ => String::new(),
        }
    }

    fn import_export(
        &mut self,
        start: usize,
        kind: DirectiveKind,
        annotations: Vec<Annotation>,
    ) -> usize {
        let j = self.string_run(start + 1);
        let uri = self.decoded(start + 1, j);
        let mut i = j;
        let (mut prefix, mut deferred) = (None, false);
        let (mut show, mut hide) = (Vec::new(), Vec::new());
        let mut configurations = Vec::new();
        loop {
            if self.w(i, "if") && self.k(i + 1) == Tk::OpenParen {
                let Some(close) = self.mt(i + 1) else { break };
                i = self.string_run(close + 1);
                configurations.push(self.decoded(close + 1, i));
            } else if self.w(i, "deferred") {
                deferred = true;
                i += 1;
            } else if self.w(i, "as") && self.id(i + 1) {
                prefix = Some(self.lex(i + 1).to_string());
                i += 2;
            } else if (self.w(i, "show") || self.w(i, "hide")) && self.id(i + 1) {
                let list = if self.w(i, "show") {
                    &mut show
                } else {
                    &mut hide
                };
                i += 1;
                while self.ts.kinds[i] == Tk::Identifier {
                    list.push(self.ts.lexeme(i).to_string());
                    i += 1;
                    if self.ts.kinds[i] == Tk::Comma && self.ts.kinds[i + 1] == Tk::Identifier {
                        i += 1;
                    } else {
                        break;
                    }
                }
            } else {
                break;
            }
        }
        if let Some(p) = &prefix {
            self.prefixes.push(p.clone());
        }
        let end;
        if self.k(i) == Tk::Semicolon {
            end = self.en(i);
            i += 1;
        } else {
            end = self.en(i - 1);
            i = self.recover(i, self.eof, true, "Expected \";\" after directive");
        }
        let offset = annotations.first().map_or(self.st(start), |a| a.offset);
        self.info.directives.push(Directive {
            kind,
            uri,
            prefix,
            deferred,
            show,
            hide,
            configurations,
            annotations,
            offset,
            end,
        });
        i
    }

    fn name_directive(
        &mut self,
        start: usize,
        mut i: usize,
        kind: DirectiveKind,
        uri: String,
        annotations: Vec<Annotation>,
    ) -> usize {
        let end;
        if self.k(i) == Tk::Semicolon {
            end = self.en(i);
            i += 1;
        } else {
            end = self.en(i - 1);
            i = self.recover(i, self.eof, true, "Expected \";\" after directive");
        }
        let offset = annotations.first().map_or(self.st(start), |a| a.offset);
        self.info.directives.push(Directive {
            kind,
            uri,
            prefix: None,
            deferred: false,
            show: Vec::new(),
            hide: Vec::new(),
            configurations: Vec::new(),
            annotations,
            offset,
            end,
        });
        i
    }

    fn dotted_name_end(&self, mut i: usize) -> usize {
        while self.id(i) && self.k(i + 1) == Tk::Dot {
            i += 2;
        }
        if self.id(i) { i + 1 } else { i }
    }

    fn part(&mut self, start: usize, annotations: Vec<Annotation>) -> usize {
        let mut i = start + 1;
        let mut kind = DirectiveKind::Part;
        if self.w(i, "of") {
            kind = DirectiveKind::PartOf;
            i += 1;
            if self.k(i) != Tk::String {
                let e = self.dotted_name_end(i);
                let name = self.txt(i, e).to_string();
                return self.name_directive(start, e, kind, name, annotations);
            }
        }
        let j = self.string_run(i);
        let uri = self.decoded(i, j);
        self.name_directive(start, j, kind, uri, annotations)
    }

    fn library(&mut self, start: usize, annotations: Vec<Annotation>) -> usize {
        let e = self.dotted_name_end(start + 1);
        let name = self.txt(start + 1, e).to_string();
        self.name_directive(start, e, DirectiveKind::Library, name, annotations)
    }

    fn typedef(&mut self, start: usize, annotations: &[Annotation]) -> usize {
        let mut j = start + 1;
        let mut name_tok = None;
        if self.id(j) && self.k(j + 1) == Tk::Eq {
            name_tok = Some(j);
        } else if self.id(j)
            && self.k(j + 1) == Tk::Lt
            && let Some(m) = self.match_type_args(j + 1, false)
            && (self.k(m) == Tk::Eq
                || matches!(self.k(m - 1), Tk::GtEq | Tk::GtGtEq | Tk::GtGtGtEq))
        {
            name_tok = Some(j);
        }
        loop {
            let k = self.k(j);
            if matches!(k, Tk::Semicolon | Tk::Eof) {
                break;
            }
            if k.is_open_bracket() {
                if name_tok.is_none() && k == Tk::OpenParen {
                    let mut n = j - 1;
                    if self.k(n).gt_count() > 0 {
                        n = self.type_args_start(n, start) - 1;
                    }
                    if self.id(n) && n > start {
                        name_tok = Some(n);
                    }
                }
                j = self.jump(j);
                continue;
            }
            if Self::is_close(k) {
                break;
            }
            j += 1;
        }
        if self.k(j) != Tk::Semicolon {
            return self.recover(j, self.eof, true, "Expected \";\" after typedef");
        }
        if let Some(n) = name_tok {
            let offset = annotations.first().map_or(self.st(start), |a| a.offset);
            let t = TypedefInfo {
                name: self.lex(n).to_string(),
                offset,
                end: self.en(j),
            };
            self.info.typedefs.push(t);
        } else {
            self.error("Could not determine typedef name", start);
        }
        j + 1
    }

    /// Walks back from the closing `>` at `n` to the `<` that opens the list.
    fn type_args_start(&self, mut n: usize, limit: usize) -> usize {
        let mut d = 0;
        while n > limit {
            d += self.k(n).gt_count();
            if self.k(n) == Tk::Lt {
                d -= 1;
            }
            if d == 0 {
                break;
            }
            n -= 1;
        }
        n
    }

    fn metadata(&mut self, mut i: usize, out: &mut Vec<Annotation>) -> usize {
        while self.k(i) == Tk::At {
            let start = i;
            i += 1;
            if !self.id(i) {
                self.error("Expected annotation name", start);
                return i;
            }
            let mut names = vec![self.lex(i)];
            i += 1;
            while self.k(i) == Tk::Dot && self.id(i + 1) {
                names.push(self.lex(i + 1));
                i += 2;
            }
            if self.k(i) == Tk::Lt
                && let Some(m) = self.match_type_args(i, false)
                && (self.k(m) == Tk::OpenParen || (self.k(m) == Tk::Dot && self.id(m + 1)))
            {
                i = m;
                if self.k(i) == Tk::Dot {
                    names.push(self.lex(i + 1));
                    i += 2;
                }
            }
            let mut arguments = None;
            if self.k(i) == Tk::OpenParen && self.annotation_args_follow(i) {
                arguments = Some(self.arguments(i));
                i = self.jump(i);
            }
            let has_prefix = names.len() >= 2 && self.looks_like_prefix(names[0], names[1]);
            let idx = usize::from(has_prefix);
            out.push(Annotation {
                name: names[idx].to_string(),
                prefix: has_prefix.then(|| names[0].to_string()),
                constructor_name: (names.len() > idx + 1).then(|| names[idx + 1..].join(".")),
                arguments,
                offset: self.st(start),
                end: self.en(i - 1),
            });
        }
        i
    }

    fn annotation_args_follow(&self, i: usize) -> bool {
        if self.en(i - 1) == self.st(i) {
            return true;
        }
        let Some(m) = self.mt(i) else { return true };
        let after = m + 1;
        match self.k(after) {
            Tk::Question => false,
            Tk::Identifier => matches!(
                self.lex(after),
                "class"
                    | "abstract"
                    | "base"
                    | "final"
                    | "sealed"
                    | "interface"
                    | "mixin"
                    | "enum"
                    | "extension"
                    | "typedef"
                    | "const"
                    | "var"
                    | "late"
                    | "static"
                    | "external"
                    | "factory"
                    | "covariant"
                    | "required"
                    | "void"
                    | "import"
                    | "export"
                    | "part"
                    | "library"
            ),
            _ => true,
        }
    }

    fn match_type_args(&self, i: usize, expr: bool) -> Option<usize> {
        let mut depth = 0;
        let mut j = i;
        loop {
            let k = self.k(j);
            if k == Tk::Lt {
                depth += 1;
                j += 1;
                continue;
            }
            let gc = k.gt_count();
            if gc > 0 {
                depth -= gc;
                if matches!(k, Tk::GtEq | Tk::GtGtEq | Tk::GtGtGtEq) {
                    return if expr || depth > 0 { None } else { Some(j + 1) };
                }
                j += 1;
                if depth == 0 {
                    break;
                }
                if depth < 0 {
                    return if expr { None } else { Some(j) };
                }
                continue;
            }
            match k {
                Tk::Identifier | Tk::Dot | Tk::Comma | Tk::Question => j += 1,
                Tk::OpenParen => j = self.mt(j)? + 1,
                Tk::At if !expr => j += 1,
                _ => return None,
            }
        }
        if !expr {
            return Some(j);
        }
        match self.k(j) {
            Tk::OpenParen
            | Tk::CloseParen
            | Tk::CloseBracket
            | Tk::CloseBrace
            | Tk::Colon
            | Tk::Semicolon
            | Tk::Comma
            | Tk::Dot
            | Tk::QuestionDot
            | Tk::DotDot
            | Tk::QuestionDotDot
            | Tk::QuestionQuestion
            | Tk::Question
            | Tk::Eof => Some(j),
            Tk::Operator if matches!(self.lex(j), "==" | "!=") => Some(j),
            _ => None,
        }
    }

    fn function_type_at(&self, j: usize) -> bool {
        self.w(j, "Function") && matches!(self.k(j + 1), Tk::OpenParen | Tk::Lt)
    }

    fn skip_type(&self, i: usize) -> Option<usize> {
        let mut j = i;
        match self.k(j) {
            Tk::OpenParen => {
                j = self.mt(j)? + 1;
                if self.k(j) == Tk::Question {
                    j += 1;
                }
            }
            Tk::Identifier => {
                if !self.function_type_at(j) {
                    j += 1;
                    if self.k(j) == Tk::Dot && self.id(j + 1) {
                        j += 2;
                    }
                    if self.k(j) == Tk::Lt {
                        j = self.match_type_args(j, false)?;
                    }
                    if self.k(j) == Tk::Question {
                        j += 1;
                    }
                }
            }
            _ => return None,
        }
        while self.function_type_at(j) {
            j += 1;
            if self.k(j) == Tk::Lt {
                j = self.match_type_args(j, false)?;
            }
            if self.k(j) != Tk::OpenParen {
                return None;
            }
            j = self.mt(j)? + 1;
            if self.k(j) == Tk::Question {
                j += 1;
            }
        }
        Some(j)
    }

    fn type_list(&self, mut i: usize, out: &mut Vec<String>) -> usize {
        while let Some(e) = self.skip_type(i) {
            out.push(self.type_txt(i, e));
            i = e;
            if self.k(i) != Tk::Comma {
                return i;
            }
            i += 1;
        }
        i
    }

    fn clauses(&self, mut i: usize, c: &mut Clauses) -> usize {
        loop {
            if self.w(i, "extends") {
                let Some(e) = self.skip_type(i + 1) else {
                    return i;
                };
                c.supers.push(self.type_txt(i + 1, e));
                i = e;
            } else if self.w(i, "with") {
                i = self.type_list(i + 1, &mut c.mixins);
            } else if self.w(i, "implements") {
                i = self.type_list(i + 1, &mut c.interfaces);
            } else if self.w(i, "on") {
                i = self.type_list(i + 1, &mut c.on);
            } else if self.w(i, "native") && self.k(i + 1) == Tk::String {
                i += 2;
            } else {
                return i;
            }
        }
    }

    fn type_params(&self, i: usize, out: &mut Option<String>) -> usize {
        if self.k(i) != Tk::Lt {
            return i;
        }
        let Some(m) = self.match_type_args(i, false) else {
            return i;
        };
        *out = Some(self.type_txt(i, m));
        m
    }

    fn decl_offset(&self, decl_start: usize, annotations: &[Annotation]) -> usize {
        annotations
            .first()
            .map_or(self.st(decl_start), |a| a.offset)
    }

    fn class(
        &mut self,
        kw: usize,
        decl_start: usize,
        mods: Vec<String>,
        annotations: Vec<Annotation>,
        kind: ClassKind,
    ) -> usize {
        let name_tok = kw + 1;
        let mut type_parameters = None;
        let mut i = self.type_params(name_tok + 1, &mut type_parameters);
        let mut c = Clauses::default();
        if kind == ClassKind::Class && self.k(i) == Tk::Eq {
            if let Some(e) = self.skip_type(i + 1) {
                c.supers.push(self.type_txt(i + 1, e));
                i = e;
            } else {
                i += 1;
            }
            i = self.clauses(i, &mut c);
            if self.k(i) != Tk::Semicolon {
                return self.recover(i, self.eof, true, "Expected \";\" after mixin application");
            }
            let offset = self.decl_offset(decl_start, &annotations);
            self.info.classes.push(ClassInfo {
                kind: ClassKind::MixinApplication,
                name: self.ts.lexeme(name_tok).to_string(),
                modifiers: mods,
                type_parameters,
                superclass: c.supers.into_iter().next(),
                interfaces: c.interfaces,
                mixins: c.mixins,
                on_types: c.on,
                annotations,
                constructors: Vec::new(),
                enum_values: Vec::new(),
                fields: Vec::new(),
                methods: Vec::new(),
                offset,
                end: self.ts.ends[i] as usize,
                name_offset: self.ts.starts[name_tok] as usize,
            });
            return i + 1;
        }
        i = self.clauses(i, &mut c);
        self.class_like(
            kind,
            i,
            decl_start,
            Some(name_tok),
            mods,
            type_parameters,
            c,
            annotations,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn class_like(
        &mut self,
        kind: ClassKind,
        mut i: usize,
        decl_start: usize,
        name_tok: Option<usize>,
        modifiers: Vec<String>,
        type_parameters: Option<String>,
        c: Clauses,
        annotations: Vec<Annotation>,
        primary: Option<Constructor>,
    ) -> usize {
        let name = name_tok.map_or("", |n| self.lex(n)).to_string();
        if self.k(i) != Tk::OpenBrace {
            self.error("Expected \"{\" to start a body", i);
            let mut j = i;
            while !matches!(self.k(j), Tk::Eof | Tk::OpenBrace | Tk::Semicolon)
                && !Self::is_close(self.k(j))
            {
                j = if self.k(j).is_open_bracket() {
                    self.jump(j)
                } else {
                    j + 1
                };
            }
            if self.k(j) != Tk::OpenBrace {
                return j + 1;
            }
            i = j;
        }
        let close = self.mt(i).unwrap_or(self.eof);
        let mut cls = ClassBuilder {
            name,
            ..ClassBuilder::default()
        };
        cls.constructors.extend(primary);
        let mut j = i + 1;
        let mut enum_values = Vec::new();
        if kind == ClassKind::Enum {
            j = self.enum_values(j, close, &mut enum_values);
        }
        self.class_body(j, close, &mut cls);
        let offset = self.decl_offset(decl_start, &annotations);
        self.info.classes.push(ClassInfo {
            kind,
            name: cls.name,
            modifiers,
            type_parameters,
            superclass: c.supers.into_iter().next(),
            interfaces: c.interfaces,
            mixins: c.mixins,
            on_types: c.on,
            annotations,
            constructors: cls.constructors,
            enum_values,
            fields: cls.fields,
            methods: cls.methods,
            offset,
            end: self.ts.ends[close] as usize,
            name_offset: self.ts.starts[name_tok.unwrap_or(decl_start)] as usize,
        });
        if close == self.eof {
            self.eof
        } else {
            close + 1
        }
    }

    fn enum_values(&mut self, mut i: usize, close: usize, names: &mut Vec<String>) -> usize {
        while i < close {
            i = self.metadata(i, &mut Vec::new());
            if self.k(i) == Tk::Semicolon {
                return i + 1;
            }
            if i >= close {
                return i;
            }
            if self.id(i) {
                names.push(self.ts.lexeme(i).to_string());
                i += 1;
                if self.k(i) == Tk::Lt
                    && let Some(m) = self.match_type_args(i, false)
                {
                    i = m;
                }
                if self.k(i) == Tk::Dot && self.id(i + 1) {
                    i += 2;
                }
                if self.k(i) == Tk::OpenParen {
                    i = self.jump(i);
                }
            } else {
                self.error("Expected enum value", i);
            }
            if i < close && !matches!(self.k(i), Tk::Comma | Tk::Semicolon) {
                self.error("Expected \",\" or \";\" after enum value", i);
                while i < close && !matches!(self.k(i), Tk::Comma | Tk::Semicolon) {
                    i = if self.k(i).is_open_bracket() {
                        self.jump(i)
                    } else {
                        i + 1
                    };
                }
            }
            match self.k(i) {
                Tk::Semicolon => return i + 1,
                Tk::Comma => i += 1,
                _ => {}
            }
        }
        i
    }

    fn extension(
        &mut self,
        kw: usize,
        decl_start: usize,
        mods: Vec<String>,
        annotations: Vec<Annotation>,
    ) -> usize {
        let mut i = kw + 1;
        let mut c = Clauses::default();
        let mut type_parameters = None;
        if self.w(i, "type") && self.id(i + 1) && !self.w(i + 1, "on") {
            i += 1;
            if self.w(i, "const") && self.id(i + 1) {
                i += 1;
            }
            let name_tok = i;
            i = self.type_params(i + 1, &mut type_parameters);
            let mut ctor_name = None;
            if self.k(i) == Tk::Dot && self.id(i + 1) {
                ctor_name = Some(self.lex(i + 1).to_string()).filter(|n| n != "new");
                i += 2;
            }
            let mut primary = None;
            if self.k(i) == Tk::OpenParen {
                let parameters = self.params(i);
                primary = Some(Constructor {
                    name: ctor_name,
                    is_factory: false,
                    is_external: false,
                    redirects: false,
                    initializers: None,
                    parameters,
                    offset: self.st(name_tok),
                    end: self.en(i),
                });
                i = self.jump(i);
            } else {
                self.error("Expected representation declaration", i);
            }
            i = self.clauses(i, &mut c);
            return self.class_like(
                ClassKind::ExtensionType,
                i,
                decl_start,
                Some(name_tok),
                mods,
                type_parameters,
                c,
                annotations,
                primary,
            );
        }
        let mut name_tok = None;
        if self.id(i) && !self.w(i, "on") {
            name_tok = Some(i);
            i += 1;
        }
        i = self.type_params(i, &mut type_parameters);
        if self.w(i, "on") {
            if let Some(e) = self.skip_type(i + 1) {
                c.on.push(self.type_txt(i + 1, e));
                i = e;
            } else {
                self.error("Expected extended type", i + 1);
            }
        } else {
            self.error("Expected \"on\" in extension declaration", i);
        }
        i = self.clauses(i, &mut c);
        self.class_like(
            ClassKind::Extension,
            i,
            decl_start,
            name_tok,
            mods,
            type_parameters,
            c,
            annotations,
            None,
        )
    }

    fn class_body(&mut self, mut i: usize, close: usize, cls: &mut ClassBuilder) {
        while i < close {
            match self.k(i) {
                Tk::Semicolon => {
                    i += 1;
                    continue;
                }
                Tk::Eof => return,
                _ => {}
            }
            let decl_start = i;
            let mut annotations = Vec::new();
            i = self.metadata(i, &mut annotations);
            if i >= close {
                if !annotations.is_empty() {
                    self.error("Dangling metadata", decl_start);
                }
                return;
            }
            i = self
                .member(i, close, decl_start, annotations, Some(cls))
                .max(i + 1);
        }
    }

    fn modifier_follows(&self, i: usize) -> bool {
        match self.k(i + 1) {
            Tk::Identifier => true,
            Tk::OpenParen => self
                .mt(i + 1)
                .is_some_and(|m| matches!(self.k(m + 1), Tk::Identifier | Tk::Question)),
            _ => false,
        }
    }

    fn is_operator_name(&self, i: usize) -> bool {
        !matches!(
            self.k(i),
            Tk::Identifier
                | Tk::OpenParen
                | Tk::Eof
                | Tk::Semicolon
                | Tk::Eq
                | Tk::Comma
                | Tk::CloseBrace
        )
    }

    fn member(
        &mut self,
        mut i: usize,
        limit: usize,
        decl_start: usize,
        annotations: Vec<Annotation>,
        cls: Option<&mut ClassBuilder>,
    ) -> usize {
        let top = cls.is_none();
        let mut mods = Mods::default();
        while self.id(i) {
            match self.lex(i) {
                "external" if self.modifier_follows(i) => mods.is_external = true,
                "late" if self.modifier_follows(i) => mods.is_late = true,
                "abstract" | "covariant" | "augment" if self.modifier_follows(i) => {}
                "static" if self.modifier_follows(i) => mods.is_static = true,
                "final" => mods.is_final = true,
                "const" => mods.is_const = true,
                "var" => mods.is_var = true,
                _ => break,
            }
            i += 1;
        }
        let offset = self.decl_offset(decl_start, &annotations);
        if let Some(c) = &cls {
            if self.w(i, "factory") && self.id(i + 1) {
                return self.constructor(i + 1, limit, offset, cls, true, mods.is_external);
            }
            if self.w(i, &c.name)
                && (self.k(i + 1) == Tk::OpenParen
                    || (self.k(i + 1) == Tk::Dot
                        && self.id(i + 2)
                        && self.k(i + 3) == Tk::OpenParen))
            {
                return self.constructor(i, limit, offset, cls, false, mods.is_external);
            }
        }
        if (self.w(i, "get") || self.w(i, "set"))
            && self.id(i + 1)
            && !self.id(i + 2)
            && !matches!(self.k(i + 2), Tk::Eq | Tk::Comma)
        {
            let kind = if self.w(i, "get") {
                MethodKind::Getter
            } else {
                MethodKind::Setter
            };
            return self.method_like(
                kind,
                i + 1,
                None,
                limit,
                offset,
                annotations,
                cls,
                mods.is_static,
            );
        }
        if self.w(i, "operator") && self.is_operator_name(i + 1) {
            return self.method_like(
                MethodKind::Operator,
                i + 1,
                None,
                limit,
                offset,
                annotations,
                cls,
                mods.is_static,
            );
        }
        let mut ty = None;
        let name_tok = match self.skip_type(i) {
            Some(t) if t > i && self.id(t) => {
                ty = Some(self.type_txt(i, t));
                if (self.w(t, "get") || self.w(t, "set")) && self.id(t + 1) {
                    let kind = if self.w(t, "get") {
                        MethodKind::Getter
                    } else {
                        MethodKind::Setter
                    };
                    return self.method_like(
                        kind,
                        t + 1,
                        ty,
                        limit,
                        offset,
                        annotations,
                        cls,
                        mods.is_static,
                    );
                }
                if self.w(t, "operator") && self.is_operator_name(t + 1) {
                    return self.method_like(
                        MethodKind::Operator,
                        t + 1,
                        ty,
                        limit,
                        offset,
                        annotations,
                        cls,
                        mods.is_static,
                    );
                }
                t
            }
            _ if self.id(i) => i,
            _ => return self.recover(i, limit, top, "Unexpected token in declaration"),
        };
        match self.k(name_tok + 1) {
            Tk::OpenParen | Tk::Lt => {
                if mods.is_var || mods.is_final || mods.is_const {
                    return self.recover(
                        name_tok + 1,
                        limit,
                        top,
                        "Unexpected token in variable declaration",
                    );
                }
                self.method_like(
                    MethodKind::Method,
                    name_tok,
                    ty,
                    limit,
                    offset,
                    annotations,
                    cls,
                    mods.is_static,
                )
            }
            Tk::Eq | Tk::Semicolon | Tk::Comma => {
                self.variables(name_tok, ty, limit, offset, annotations, cls, mods)
            }
            _ => self.recover(name_tok + 1, limit, top, "Unexpected token after name"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn variables(
        &mut self,
        name_tok: usize,
        ty: Option<String>,
        limit: usize,
        offset: usize,
        annotations: Vec<Annotation>,
        cls: Option<&mut ClassBuilder>,
        mods: Mods,
    ) -> usize {
        let mut decls = Vec::new();
        let mut i = name_tok;
        let ok = loop {
            let n = i;
            i += 1;
            let mut init = None;
            if self.k(i) == Tk::Eq {
                let s = i + 1;
                let e = self.expr_end(s, limit, false);
                init = (e > s).then_some((s, e));
                i = e;
            }
            decls.push((n, init));
            if self.k(i) == Tk::Comma && self.id(i + 1) {
                i += 1;
                continue;
            }
            break self.k(i) == Tk::Semicolon;
        };
        let end = if ok { self.en(i) } else { self.en(i - 1) };
        let mut vars = Vec::with_capacity(decls.len());
        for (n, init) in decls {
            vars.push(Variable {
                name: self.lex(n).to_string(),
                ty: ty.clone(),
                annotations: annotations.clone(),
                is_static: mods.is_static,
                is_final: mods.is_final,
                is_const: mods.is_const,
                is_late: mods.is_late,
                initializer: init.and_then(|(s, e)| self.parse_whole(s, e)),
                initializer_range: init.map(|(s, e)| (self.st(s), self.en(e - 1))),
                offset,
                end,
                name_offset: self.st(n),
            });
        }
        let top = cls.is_none();
        match cls {
            Some(c) => c.fields.append(&mut vars),
            None => self.info.variables.append(&mut vars),
        }
        if !ok {
            return self.recover(i, limit, top, "Expected \";\" after variable declaration");
        }
        i + 1
    }

    #[allow(clippy::too_many_arguments)]
    fn method_like(
        &mut self,
        kind: MethodKind,
        name_tok: usize,
        return_type: Option<String>,
        limit: usize,
        offset: usize,
        annotations: Vec<Annotation>,
        cls: Option<&mut ClassBuilder>,
        is_static: bool,
    ) -> usize {
        let top = cls.is_none();
        let mut i = name_tok;
        let mut name = String::new();
        if kind == MethodKind::Operator {
            while !matches!(self.k(i), Tk::OpenParen | Tk::Eof) && i < limit {
                name.push_str(self.lex(i));
                i += 1;
            }
        } else {
            name.push_str(self.lex(i));
            i += 1;
        }
        let mut type_parameters = None;
        i = self.type_params(i, &mut type_parameters);
        let mut parameters = Vec::new();
        if self.k(i) == Tk::OpenParen {
            parameters = self.params(i);
            i = self.jump(i);
        } else if kind != MethodKind::Getter {
            return self.recover(i, limit, top, "Expected parameter list");
        }
        let Some(e) = self.skip_function_body(i, limit) else {
            return self.recover(i, limit, top, "Expected function body");
        };
        self.add_body(i, e);
        let m = Method {
            name,
            kind,
            is_static,
            return_type,
            type_parameters,
            parameters,
            annotations,
            offset,
            end: self.en(e - 1),
        };
        match cls {
            Some(c) => c.methods.push(m),
            None => self.info.functions.push(m),
        }
        e
    }

    /// Records the body between two tokens, unless it is only a semicolon.
    fn add_body(&mut self, from: usize, to: usize) {
        if self.k(from) != Tk::Semicolon {
            self.info.bodies.push((self.st(from), self.en(to - 1)));
        }
    }

    fn skip_function_body(&self, mut i: usize, limit: usize) -> Option<usize> {
        if self.w(i, "async") {
            i += 1;
            if self.k(i) == Tk::Star {
                i += 1;
            }
        } else if self.w(i, "sync") && self.k(i + 1) == Tk::Star {
            i += 2;
        }
        match self.k(i) {
            Tk::OpenBrace => Some(self.jump(i)),
            Tk::Semicolon => Some(i + 1),
            Tk::Arrow => self.skip_to_semicolon(i + 1, limit),
            _ if self.w(i, "native") => self.skip_to_semicolon(i + 1, limit),
            _ => None,
        }
    }

    fn skip_to_semicolon(&self, mut i: usize, limit: usize) -> Option<usize> {
        while i < limit {
            let k = self.k(i);
            if k == Tk::Semicolon {
                return Some(i + 1);
            }
            if k.is_open_bracket() {
                i = self.jump(i);
                continue;
            }
            if Self::is_close(k) {
                return None;
            }
            i += 1;
        }
        None
    }

    fn constructor(
        &mut self,
        name_tok: usize,
        limit: usize,
        offset: usize,
        cls: Option<&mut ClassBuilder>,
        is_factory: bool,
        is_external: bool,
    ) -> usize {
        let mut i = name_tok + 1;
        let mut names = Vec::new();
        while self.k(i) == Tk::Dot && self.id(i + 1) {
            names.push(self.lex(i + 1));
            i += 2;
        }
        let name = Some(names.join(".")).filter(|n| !n.is_empty() && n != "new");
        if self.k(i) != Tk::OpenParen {
            return self.recover(i, limit, false, "Expected constructor parameters");
        }
        let parameters = self.params(i);
        i = self.jump(i);
        let mut redirects = false;
        let mut initializers = None;
        if self.k(i) == Tk::Colon {
            redirects = self.w(i + 1, "this");
            let mut j = i + 1;
            while j < limit {
                let k = self.k(j);
                if k == Tk::Semicolon || (k == Tk::OpenBrace && self.is_body_brace(j)) {
                    break;
                }
                if k.is_open_bracket() {
                    j = self.jump(j);
                    continue;
                }
                if Self::is_close(k) {
                    break;
                }
                j += 1;
            }
            if j > i + 1 {
                initializers = Some((self.st(i + 1), self.en(j - 1)));
            }
            i = j;
        } else if self.k(i) == Tk::Eq {
            let Some(e) = self.skip_to_semicolon(i + 1, limit) else {
                return self.recover(i + 1, limit, false, "Expected \";\" after redirect");
            };
            redirects = true;
            i = e - 1;
        }
        let Some(e) = self.skip_function_body(i, limit) else {
            return self.recover(i, limit, false, "Expected constructor body");
        };
        self.add_body(i, e);
        if let Some(c) = cls {
            c.constructors.push(Constructor {
                name,
                is_factory,
                is_external,
                redirects,
                initializers,
                parameters,
                offset,
                end: self.en(e - 1),
            });
        }
        e
    }

    fn is_body_brace(&self, j: usize) -> bool {
        let p = j - 1;
        match self.k(p) {
            Tk::CloseParen => {
                let Some(o) = self.mt(p).filter(|&o| o > 0) else {
                    return true;
                };
                let ok = self.k(o - 1);
                if ok == Tk::Identifier {
                    return !self.w(o - 1, "async");
                }
                if matches!(ok, Tk::CloseParen | Tk::CloseBracket) || ok.gt_count() > 0 {
                    return true;
                }
                !self.looks_like_param_list(o)
            }
            Tk::Identifier => !(self.w(p, "const") || self.w(p, "new") || self.w(p, "async")),
            Tk::Operator => self.lex(p) == "!",
            k => matches!(
                k,
                Tk::String | Tk::Number | Tk::CloseBracket | Tk::CloseBrace
            ),
        }
    }

    fn looks_like_param_list(&self, open: usize) -> bool {
        let Some(close) = self.mt(open) else {
            return false;
        };
        let mut j = open + 1;
        while j < close {
            match self.k(j) {
                Tk::Identifier
                | Tk::Comma
                | Tk::Dot
                | Tk::Question
                | Tk::Lt
                | Tk::Gt
                | Tk::GtGt
                | Tk::GtGtGt
                | Tk::At => {
                    j += 1;
                }
                Tk::OpenParen => {
                    let Some(m) = self.mt(j).filter(|&m| m < close) else {
                        return false;
                    };
                    if !matches!(self.k(m + 1), Tk::Identifier | Tk::Question | Tk::Comma)
                        && m + 1 != close
                    {
                        return false;
                    }
                    j = m + 1;
                }
                Tk::OpenBracket | Tk::OpenBrace => {
                    let Some(m) = self.mt(j).filter(|&m| m < close) else {
                        return false;
                    };
                    j = m + 1;
                    if self.k(j) == Tk::Comma {
                        j += 1;
                    }
                    if j != close {
                        return false;
                    }
                }
                _ => return false,
            }
        }
        true
    }

    fn params(&mut self, open: usize) -> Vec<Parameter> {
        let mut out = Vec::new();
        match self.mt(open) {
            Some(close) => self.param_group(open + 1, close, 0, &mut out),
            None => self.error("Unclosed parameter list", open),
        }
        out
    }

    /// `mode` is 0 for required positional, 1 for `[...]` and 2 for `{...}`.
    fn param_group(&mut self, mut i: usize, end: usize, mode: u8, out: &mut Vec<Parameter>) {
        while i < end {
            let k = self.k(i);
            if k == Tk::Comma {
                i += 1;
                continue;
            }
            if mode == 0 && matches!(k, Tk::OpenBracket | Tk::OpenBrace) {
                let Some(m) = self.mt(i).filter(|&m| m <= end) else {
                    return;
                };
                self.param_group(i + 1, m, if k == Tk::OpenBracket { 1 } else { 2 }, out);
                i = m + 1;
                continue;
            }
            let e = self.param_end(i, end);
            out.extend(self.param(i, e, mode));
            i = e.max(i + 1);
        }
    }

    fn param_end(&self, mut i: usize, end: usize) -> usize {
        let mut in_default = false;
        while i < end {
            let k = self.k(i);
            if k.is_open_bracket() {
                let Some(m) = self.mt(i).filter(|&m| m < end) else {
                    return end;
                };
                i = m + 1;
                continue;
            }
            if k == Tk::Comma {
                return i;
            }
            if k == Tk::Lt {
                if let Some(m) = self.match_type_args(i, in_default && self.is_operand_end(i - 1)) {
                    i = m;
                    continue;
                }
            } else if matches!(k, Tk::Eq | Tk::Colon) {
                in_default = true;
            }
            i += 1;
        }
        end
    }

    fn param(&mut self, s: usize, e: usize, mode: u8) -> Option<Parameter> {
        let mut annotations = Vec::new();
        let mut i = self.metadata(s, &mut annotations);
        let mut is_required = false;
        while i < e && self.id(i) {
            if i + 1 >= e || matches!(self.k(i + 1), Tk::Comma | Tk::Eq | Tk::Colon) {
                break;
            }
            match self.lex(i) {
                "required" => is_required = true,
                "covariant" | "final" | "var" | "const" => {}
                _ => break,
            }
            i += 1;
        }
        let mut d = i;
        while d < e {
            let k = self.k(d);
            if matches!(k, Tk::Eq | Tk::Colon) {
                break;
            }
            if k.is_open_bracket() {
                d = self.jump(d);
                continue;
            }
            if k == Tk::Lt
                && let Some(m) = self.match_type_args(d, false)
            {
                d = m;
                continue;
            }
            d += 1;
        }
        d = d.min(e);
        if d <= i {
            self.error("Expected parameter name", s.min(e));
            return None;
        }
        let default_value = (d < e).then(|| self.txt(d + 1, e).to_string());
        let mut last = d - 1;
        let nullable_fn =
            self.k(last) == Tk::Question && last > i && self.k(last - 1) == Tk::CloseParen;
        if nullable_fn {
            last -= 1;
        }
        let this_or_super = |p: &Self, n: usize| -> (usize, bool, bool) {
            if n >= i + 2 && p.k(n - 1) == Tk::Dot {
                if p.w(n - 2, "this") {
                    return (n - 2, true, false);
                }
                if p.w(n - 2, "super") {
                    return (n - 2, false, true);
                }
            }
            (n, false, false)
        };
        let (name_idx, ty, is_this, is_super);
        match self
            .mt(last)
            .filter(|&o| self.k(last) == Tk::CloseParen && o > i)
        {
            Some(o) => {
                let mut n = o - 1;
                let mut fn_type_params = String::new();
                if self.k(n).gt_count() > 0 {
                    let b = self.type_args_start(n, i);
                    fn_type_params = self.type_txt(b, o);
                    n = b.saturating_sub(1);
                }
                if !self.id(n) || n < i || self.w(n, "Function") {
                    self.error("Expected parameter name", s);
                    return None;
                }
                let (type_end, t, sup) = this_or_super(self, n);
                let ret = self.type_txt(i, type_end);
                let sep = if ret.is_empty() { "" } else { " " };
                let args = self.type_txt(o, last + 1);
                let q = if nullable_fn { "?" } else { "" };
                name_idx = n;
                ty = Some(format!("{ret}{sep}Function{fn_type_params}{args}{q}"));
                (is_this, is_super) = (t, sup);
            }
            None => {
                if nullable_fn {
                    last += 1;
                }
                if !self.id(last) {
                    self.error("Expected parameter name", last);
                    return None;
                }
                let (type_end, t, sup) = this_or_super(self, last);
                name_idx = last;
                ty = (type_end > i).then(|| self.type_txt(i, type_end));
                (is_this, is_super) = (t, sup);
            }
        }
        Some(Parameter {
            name: self.lex(name_idx).to_string(),
            ty,
            is_named: mode == 2,
            is_optional_positional: mode == 1,
            is_required: mode == 0 || is_required,
            is_initializing_formal: is_this,
            is_super_formal: is_super,
            default_value,
            annotations,
            offset: self.st(s),
            end: self.en(e - 1),
        })
    }

    fn expr_end(&self, mut i: usize, limit: usize, stop_at_colon: bool) -> usize {
        let start = i;
        let mut q = 0;
        while i < limit {
            match self.k(i) {
                Tk::OpenParen | Tk::OpenBracket | Tk::OpenBrace => {
                    let Some(m) = self.mt(i).filter(|&m| m < limit) else {
                        return limit;
                    };
                    i = m + 1;
                    continue;
                }
                Tk::CloseParen
                | Tk::CloseBracket
                | Tk::CloseBrace
                | Tk::Semicolon
                | Tk::Comma
                | Tk::Eof => return i,
                Tk::Lt => {
                    let m = if i == start || !self.is_operand_end(i - 1) {
                        self.match_type_args(i, false)
                    } else if self.id(i - 1) {
                        self.match_type_args(i, true)
                    } else {
                        None
                    };
                    if let Some(m) = m {
                        i = m;
                        continue;
                    }
                }
                Tk::Question => q += 1,
                Tk::Colon if stop_at_colon => {
                    if q == 0 {
                        return i;
                    }
                    q -= 1;
                }
                _ => {}
            }
            i += 1;
        }
        limit
    }

    fn is_operand_end(&self, i: usize) -> bool {
        match self.k(i) {
            Tk::Identifier => !matches!(
                self.lex(i),
                "const" | "new" | "return" | "yield" | "await" | "in" | "is" | "as" | "else"
            ),
            k => matches!(
                k,
                Tk::String
                    | Tk::Number
                    | Tk::CloseParen
                    | Tk::CloseBracket
                    | Tk::CloseBrace
                    | Tk::Gt
                    | Tk::GtGt
                    | Tk::GtGtGt
            ),
        }
    }

    fn raw(&self, s: usize, e: usize) -> ConstExpr {
        let offset = self.st(s);
        ConstExpr {
            kind: ExprKind::Raw,
            offset,
            end: if s >= e { offset } else { self.en(e - 1) },
        }
    }

    fn expr(&mut self, s: usize, e: usize) -> ConstExpr {
        if s < e
            && let Some(r) = self.parse_whole(s, e)
        {
            return r;
        }
        self.raw(s, e)
    }

    fn parse_whole(&mut self, s: usize, e: usize) -> Option<ConstExpr> {
        let r = self.primary(s, e)?;
        (self.pe == e).then_some(r)
    }

    fn primary(&mut self, mut i: usize, e: usize) -> Option<ConstExpr> {
        let start = i;
        let (is_const, is_new) = (self.w(i, "const"), self.w(i, "new"));
        if is_const || is_new {
            i += 1;
        }
        if i >= e {
            return None;
        }
        let plain = !is_const && !is_new;
        match self.k(i) {
            Tk::String if plain => {
                let mut j = i;
                while j < e && self.k(j) == Tk::String {
                    j += 1;
                }
                self.pe = j;
                Some(self.decode_strings(i, j))
            }
            Tk::Number if plain => {
                self.pe = i + 1;
                Some(self.number(i, self.st(i)))
            }
            Tk::Minus if plain && i + 1 < e && self.k(i + 1) == Tk::Number => {
                self.pe = i + 2;
                Some(self.number(i + 1, self.st(i)))
            }
            Tk::Lt if !is_new => {
                let m = self.match_type_args(i, false).filter(|&m| m < e)?;
                if !matches!(self.k(m), Tk::OpenBracket | Tk::OpenBrace) {
                    return None;
                }
                let ta = self.txt(i, m);
                Some(self.collection(m, e, Some(ta), self.st(start)))
            }
            Tk::OpenBracket | Tk::OpenBrace if !is_new => {
                Some(self.collection(i, e, None, self.st(start)))
            }
            Tk::OpenParen if plain => {
                let m = self.mt(i).filter(|&m| m + 1 == e)?;
                if i + 1 == m || self.expr_end(i + 1, m, false) != m {
                    return None;
                }
                let r = self.parse_whole(i + 1, m)?;
                self.pe = m + 1;
                Some(r)
            }
            Tk::Identifier => self.identifier_expr(i, e, start, plain),
            _ => None,
        }
    }

    fn identifier_expr(
        &mut self,
        i: usize,
        e: usize,
        start: usize,
        plain: bool,
    ) -> Option<ConstExpr> {
        let at = |kind| {
            Some(ConstExpr {
                kind,
                offset: self.st(i),
                end: self.en(i),
            })
        };
        let first = self.lex(i);
        if matches!(first, "this" | "super") {
            return None;
        }
        if plain {
            let lit = match first {
                "true" => at(ExprKind::Bool(true)),
                "false" => at(ExprKind::Bool(false)),
                "null" => at(ExprKind::Null),
                _ => None,
            };
            if lit.is_some() {
                self.pe = i + 1;
                return lit;
            }
        }
        let mut toks = vec![i];
        let mut j = i + 1;
        while j + 1 < e && self.k(j) == Tk::Dot && self.id(j + 1) {
            toks.push(j + 1);
            j += 2;
        }
        let mut type_args = None;
        if j < e
            && self.k(j) == Tk::Lt
            && let Some(m) = self.match_type_args(j, true).filter(|&m| m <= e)
        {
            type_args = Some(self.txt(j, m).to_string());
            j = m;
            if j + 1 < e && self.k(j) == Tk::Dot && self.id(j + 1) {
                toks.push(j + 1);
                j += 2;
            }
        }
        let names: Vec<&str> = toks.iter().map(|&t| self.lex(t)).collect();
        let idx = usize::from(names.len() >= 2 && self.looks_like_prefix(names[0], names[1]));
        let prefix = (idx == 1).then(|| names[0].to_string());
        if j < e && self.k(j) == Tk::OpenParen {
            let rest = names.len() - idx;
            let arguments = self.arguments(j);
            self.pe = self.jump(j);
            let type_name = if rest > 2 {
                names[idx..names.len() - 1].join(".")
            } else {
                names[idx].to_string()
            };
            return Some(ConstExpr {
                kind: ExprKind::Instantiation(Box::new(Instantiation {
                    type_name,
                    prefix,
                    constructor_name: (rest >= 2).then(|| names[names.len() - 1].to_string()),
                    type_arguments: type_args,
                    arguments,
                })),
                offset: self.st(start),
                end: self.en(self.pe - 1),
            });
        }
        if !plain {
            return None;
        }
        let offset = self.st(i);
        let mut node = ConstExpr {
            kind: ExprKind::Identifier {
                prefix,
                name: names[idx].to_string(),
            },
            offset,
            end: self.en(toks[idx]),
        };
        for n in idx + 1..names.len() {
            node = ConstExpr {
                kind: ExprKind::PropertyAccess {
                    target: Box::new(node),
                    name: names[n].to_string(),
                },
                offset,
                end: self.en(toks[n]),
            };
        }
        if type_args.is_some() {
            node = ConstExpr {
                kind: ExprKind::FunctionReference,
                offset,
                end: self.en(j - 1),
            };
        }
        self.pe = j;
        Some(node)
    }

    fn number(&self, t: usize, offset: usize) -> ConstExpr {
        let text = self.lex(t);
        let hex = text.len() > 1 && text.as_bytes()[1] | 0x20 == b'x';
        let kind = if !hex && text.contains(['.', 'e', 'E']) {
            ExprKind::Double
        } else {
            ExprKind::Int
        };
        ConstExpr {
            kind,
            offset,
            end: self.en(t),
        }
    }

    fn collection(
        &mut self,
        open: usize,
        e: usize,
        type_args: Option<&str>,
        offset: usize,
    ) -> ConstExpr {
        let Some(close) = self.mt(open).filter(|&c| c < e) else {
            self.pe = e;
            return ConstExpr {
                kind: ExprKind::Raw,
                offset,
                end: self.en(e - 1),
            };
        };
        let is_list = self.k(open) == Tk::OpenBracket;
        let mut elements = Vec::new();
        let mut entries = Vec::new();
        let mut i = open + 1;
        while i < close {
            if self.k(i) == Tk::Comma {
                i += 1;
                continue;
            }
            if matches!(self.k(i), Tk::Ellipsis | Tk::EllipsisQuestion) {
                let x = self.expr_end(i + 1, close, false);
                let inner = self.expr(i + 1, x);
                let end = self.en(x - 1);
                elements.push(ConstExpr {
                    kind: ExprKind::Spread(Box::new(inner)),
                    offset: self.st(i),
                    end,
                });
                i = x;
                continue;
            }
            if self.w(i, "if") || self.w(i, "for") || self.w(i, "await") {
                let x = self.expr_end(i, close, false);
                elements.push(self.raw(i, x));
                i = x;
                continue;
            }
            let x = self.expr_end(i, close, !is_list);
            if !is_list && self.k(x) == Tk::Colon {
                let key = self.expr(i, x);
                let y = self.expr_end(x + 1, close, false);
                entries.push((key, self.expr(x + 1, y)));
                i = y;
            } else if x == i {
                i += 1;
            } else {
                elements.push(self.expr(i, x));
                i = x;
            }
        }
        self.pe = close + 1;
        let end = self.en(close);
        let kind = if is_list {
            ExprKind::List(elements, type_args.map(str::to_string))
        } else {
            let type_arg_count = type_args.map_or(0, |t| {
                let mut depth = 0;
                let mut n = 1;
                for c in t.bytes() {
                    match c {
                        b'<' | b'(' => depth += 1,
                        b'>' | b')' => depth -= 1,
                        b',' if depth == 1 => n += 1,
                        _ => {}
                    }
                }
                n
            });
            if !entries.is_empty()
                || type_arg_count == 2
                || (type_arg_count == 0 && elements.is_empty())
            {
                ExprKind::Map(entries)
            } else {
                ExprKind::Set
            }
        };
        ConstExpr { kind, offset, end }
    }

    fn arguments(&mut self, open: usize) -> Arguments {
        let close = self.mt(open).unwrap_or(self.eof);
        let mut out = Arguments::default();
        let mut i = open + 1;
        while i < close {
            if self.k(i) == Tk::Comma {
                i += 1;
                continue;
            }
            if self.id(i) && self.k(i + 1) == Tk::Colon {
                let e = self.expr_end(i + 2, close, false);
                let value = self.expr(i + 2, e);
                let name = self.lex(i);
                match out.named.iter_mut().find(|(n, _)| n == name) {
                    Some(slot) => slot.1 = value,
                    None => out.named.push((name.to_string(), value)),
                }
                i = e.max(i + 2);
                continue;
            }
            let e = self.expr_end(i, close, false);
            if e == i {
                i += 1;
                continue;
            }
            out.positional.push(self.expr(i, e));
            i = e;
        }
        out
    }

    /// Decodes the adjacent string tokens `from..to` into one literal.
    fn decode_strings(&self, from: usize, to: usize) -> ConstExpr {
        if from >= to {
            let o = self.st(from);
            return ConstExpr {
                kind: ExprKind::Str {
                    value: String::new(),
                    interpolated: false,
                    parts: Vec::new(),
                },
                offset: o,
                end: o,
            };
        }
        let b = self.src.as_bytes();
        let mut value = String::new();
        let mut parts: Vec<StringPart> = Vec::new();
        // Where the text after the last interpolation starts in `value`.
        let mut text = 0;
        for t in from..to {
            let (s, e) = (self.st(t), self.en(t));
            let raw = b[s] == b'r';
            let p = if raw { s + 1 } else { s };
            let q = b[p];
            let triple = e - p >= 3 && b[p + 1] == q && b[p + 2] == q;
            let ql = if triple { 3 } else { 1 };
            let mut cs = p + ql;
            let mut ce = e.saturating_sub(ql);
            if ce < cs || !b[ce..e].iter().all(|&c| c == q) {
                ce = e;
            }
            if triple {
                let mut x = cs;
                while x < ce && matches!(b[x], b' ' | b'\t') {
                    x += 1;
                }
                if x < ce && b[x] == b'\r' {
                    x += 1;
                    if x < ce && b[x] == b'\n' {
                        x += 1;
                    }
                    cs = x;
                } else if x < ce && b[x] == b'\n' {
                    cs = x + 1;
                }
            }
            if raw {
                value.push_str(&self.src[cs..ce]);
                continue;
            }
            let mut x = cs;
            let mut run = x;
            while x < ce {
                if b[x] == b'\\' {
                    value.push_str(&self.src[run..x]);
                    x = self.decode_escape(x, ce, &mut value);
                    run = x;
                } else if b[x] == b'$' && x + 1 < ce {
                    let n = b[x + 1];
                    let (expr_end, inner) = if n == b'{' {
                        let end = skip_brace_expression(b, x + 2, &mut Vec::new());
                        let closed = end <= ce && b[end - 1] == b'}';
                        let end = end.min(ce);
                        (end, x + 2..(end - usize::from(closed)).max(x + 2))
                    } else if n != b'$' && super::lexer::is_ident_start(n) {
                        let mut y = x + 2;
                        while y < ce && b[y] != b'$' && is_ident_part(b[y]) {
                            y += 1;
                        }
                        (y, x + 1..y)
                    } else {
                        x += 1;
                        continue;
                    };
                    value.push_str(&self.src[run..x]);
                    if text < value.len() {
                        parts.push(StringPart {
                            value: value[text..].to_string(),
                            is_expression: false,
                        });
                    }
                    parts.push(StringPart {
                        value: self.src[inner].to_string(),
                        is_expression: true,
                    });
                    value.push_str(&self.src[x..expr_end]);
                    text = value.len();
                    x = expr_end;
                    run = x;
                } else {
                    x += 1;
                }
            }
            if run < ce {
                value.push_str(&self.src[run..ce]);
            }
        }
        let interpolated = !parts.is_empty();
        if interpolated && text < value.len() {
            parts.push(StringPart {
                value: value[text..].to_string(),
                is_expression: false,
            });
        }
        ConstExpr {
            kind: ExprKind::Str {
                value,
                interpolated,
                parts,
            },
            offset: self.st(from),
            end: self.en(to - 1),
        }
    }

    fn decode_escape(&self, x: usize, ce: usize, out: &mut String) -> usize {
        let b = self.src.as_bytes();
        if x + 1 >= ce {
            out.push('\\');
            return ce;
        }
        let hex = |from: usize, to: usize| {
            self.src
                .get(from..to)
                .and_then(|s| u32::from_str_radix(s, 16).ok())
        };
        let mut next = x + 2;
        let c = match b[x + 1] {
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'v' => '\u{b}',
            b'x' => match (x + 4 <= ce).then(|| hex(x + 2, x + 4)).flatten() {
                Some(code) => {
                    next = x + 4;
                    char::from_u32(code).unwrap_or('\u{fffd}')
                }
                None => 'x',
            },
            b'u' => {
                let (code, end) = if x + 2 < ce && b[x + 2] == b'{' {
                    match self.src[x + 3..ce].find('}') {
                        Some(r) => (hex(x + 3, x + 3 + r), x + 4 + r),
                        None => (None, next),
                    }
                } else if x + 6 <= ce {
                    (hex(x + 2, x + 6), x + 6)
                } else {
                    (None, next)
                };
                match code {
                    Some(mut code) => {
                        next = end;
                        // A surrogate pair written as two escapes is one character.
                        if (0xD800..0xDC00).contains(&code)
                            && b.get(next) == Some(&b'\\')
                            && b.get(next + 1) == Some(&b'u')
                            && let Some(low) =
                                hex(next + 2, next + 6).filter(|l| (0xDC00..0xE000).contains(l))
                        {
                            code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            next += 6;
                        }
                        char::from_u32(code).unwrap_or('\u{fffd}')
                    }
                    None => 'u',
                }
            }
            b'\r' => {
                out.push('\r');
                if x + 2 < ce && b[x + 2] == b'\n' {
                    next = x + 3;
                    '\n'
                } else {
                    return next;
                }
            }
            _ => {
                let c = self.src[x + 1..].chars().next().unwrap_or('\\');
                next = x + 1 + c.len_utf8();
                c
            }
        };
        out.push(c);
        next
    }
}
