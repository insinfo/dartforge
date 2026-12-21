//! The styles of a component.

use std::borrow::Cow;
use std::path::Path;

use super::less;
use super::sass::{self, Failure, Language};
use super::shadow_css::{ShadowCss, namespace_css_variables};
use super::style_resources::{Base, Import, Media, Resolver, is_within, parent, relative};
use super::{TemplateInfo, locations, read_resource};
use rustc_hash::FxHashMap;

use crate::css::{self, Message, Url};
use crate::diagnostics::Problem;
use crate::emit::Compiler;
use crate::expr::units;
use crate::metadata::{DirectiveMeta, Encapsulation};
use crate::names::trim;
use crate::program::{Library, location_in};
use crate::template::Template;

/// The start of a CSS file written by the official compiler from a Sass file.
const GENERATED_CSS_MARKER: &str = "/* GENERATED CODE - DO NOT MODIFY BY HAND.";

/// Why a custom element with a shadow root cannot have `selector`.
fn shadow_selector_error(selector: &str) -> Option<&'static str> {
    if selector.contains('.') || (selector.contains('[') && selector.contains(']')) {
        None
    } else if !selector.starts_with(|c: char| c.is_ascii_lowercase()) {
        Some("Selector of a ShadowDom-encapsulated component must start with a lower case letter.")
    } else if selector.contains(|c: char| c.is_ascii_uppercase()) {
        Some("Selector of a ShadowDom-encapsulated component must all be in lower case.")
    } else if !selector.contains('-') {
        Some("Selector of a component that uses ViewEncapsulation.ShadowDom must contain a hyphen.")
    } else {
        None
    }
}

/// The styles of a component.
pub(super) struct Styles {
    pub sheets: Vec<String>,
    pub encapsulation: Encapsulation,
    /// The files that the sheets name.
    pub media: Vec<Media>,
}

/// Where the text of a sheet is, for the problems in it.
#[derive(Clone, Copy)]
enum Place {
    /// It is a file.
    File,
    /// In the file of the class, after this offset.
    After(usize),
    /// Not known: the class stands for it.
    Unknown,
}

/// A sheet as it was written.
struct Sheet<'a> {
    source: String,
    /// The file that holds it.
    file: &'a str,
    language: Language,
    place: Place,
    /// Which inline style of the component it is.
    order: Option<usize>,
    /// What to say when the language has no support.
    feature: &'static str,
}

/// `offset` of `text` after `units` UTF-16 units.
fn after(text: &str, offset: usize, units: usize) -> usize {
    let mut left = units;
    let mut rest = text[offset..].char_indices();
    let end = rest.find(|(_, c)| {
        let is_end = left < c.len_utf16();
        left = left.saturating_sub(c.len_utf16());
        is_end
    });
    end.map_or(text.len(), |(i, _)| offset + i)
}

fn warning(offset: usize, text: String) -> Message {
    Message {
        is_error: false,
        offset,
        text,
    }
}

/// Where `offset` is in the CSS that Sass wrote for `file`.
fn compiled_from(file: &str, css: &str, offset: usize) -> String {
    let (line, column) = location_in(css, offset);
    let name = file.rsplit('/').next().unwrap_or(file);
    format!(" (in the CSS compiled from {name}, line {line}, column {column})")
}

/// The file, the line and the column (0-based, in UTF-16 units) that the map of
/// the compiler gives for `offset` of the CSS of `file` (`_lineColumn` and
/// `InputSourceMap.find` of the official compiler).
fn mapped(file: &css::File, offset: usize) -> Option<(String, usize, usize)> {
    let map = file.input_map.as_ref()?;
    let css = &file.css;
    let starts = css::line_starts(css);
    let line = starts.partition_point(|s| *s <= offset).saturating_sub(1);
    let start = starts[line];
    let column = css
        .get(start..offset.min(css.len()))?
        .encode_utf16()
        .count();
    let m = map.find(i64::try_from(line).ok()?, i64::try_from(column).ok()?)?;
    let source = map.sources.get(usize::try_from(m.source_index).ok()?)?;
    let line = usize::try_from(m.original_line).ok()?;
    let column = usize::try_from(m.original_column).ok()?;
    Some((file_path(source)?, line, column))
}

/// Where an imported style sheet comes from.
enum Origin {
    File(String),
    Data(String),
    /// A Sass file.
    Compiled(String),
}

struct Source {
    base: Base,
    origin: Origin,
    /// Those of the parser, and those about its URLs.
    messages: Vec<Message>,
    url_messages: Vec<Message>,
}

/// A style sheet and the ones that it imports.
struct Sheets<'a, 's> {
    c: &'a Compiler,
    /// Whether the entry is a global style sheet of `web/`.
    global: bool,
    resolver: Resolver<'a>,
    entry: &'a Sheet<'s>,
    files: Vec<css::File>,
    sources: Vec<Source>,
    by_path: FxHashMap<String, usize>,
    /// Why an imported style sheet cannot be compiled: the unsupported feature, or
    /// the error.
    failure: Option<(Option<String>, String)>,
    /// What the name of an inline entry sheet has after that of its file.
    inline_suffix: Option<String>,
    /// Where the failure is, when it has a place of its own (that of a Less
    /// error in an imported sheet).
    failure_at: Option<Problem>,
}

impl Sheets<'_, '_> {
    fn add(
        &mut self,
        css: String,
        name: Option<String>,
        package: String,
        base: Base,
        origin: Origin,
    ) -> usize {
        self.files.push(css::File {
            css,
            name,
            package,
            input_map: None,
        });
        self.sources.push(Source {
            base,
            origin,
            messages: Vec::new(),
            url_messages: Vec::new(),
        });
        self.files.len() - 1
    }

    fn add_entry(&mut self, css: &str, class: &str) {
        let file = self.entry.file;
        let mut name = self.name_of(file);
        match self.entry.order {
            Some(order) => {
                let suffix = format!("?class={class}&order={order}");
                name += &suffix;
                self.inline_suffix = Some(suffix);
            }
            None => {
                self.by_path.insert(file.to_string(), 0);
            }
        }
        let base = Base {
            directory: parent(file).to_string(),
            in_data_url: false,
        };
        let package = self.package_of(file);
        self.add(
            css.to_string(),
            Some(name),
            package,
            base,
            Origin::File(file.to_string()),
        );
    }

    /// The path from the root of the package, or the one that development servers
    /// give to a file of another package.
    fn name_of(&self, path: &str) -> String {
        if !is_within(&self.c.root, path)
            && let Some(uri) = self
                .c
                .program
                .uri_of(Path::new(path))
                .strip_prefix("package:")
        {
            return format!("packages/{uri}");
        }
        relative(path, &self.c.root)
    }

    /// The name of a style sheet that is not of the project, for its licenses.
    fn package_of(&self, path: &str) -> String {
        if let Some((_, rest)) = path.rsplit_once("/node_modules/") {
            return rest.to_string();
        }
        if is_within(&self.c.root, path) {
            String::new()
        } else {
            self.name_of(path)
        }
    }

    /// The source map of a bundle of these sheets, as the official compiler writes
    /// it.
    fn source_map(&self, bundle: &css::Bundle, mappings: &str) -> String {
        let styles = &self.c.styles;
        let mut sources = Vec::new();
        let mut contents: Vec<Option<String>> = Vec::new();
        let mut ignore = Vec::new();
        for (index, input) in &bundle.sources {
            let (file, source) = (&self.files[*index], &self.sources[*index]);
            if let Origin::Data(url) = &source.origin {
                sources.push(format!("dataurl:{url}"));
                contents.push(Some(file.css.clone()));
                continue;
            }
            match input {
                Some(map) => {
                    contents.extend(map.sources_content.iter().cloned());
                    for url in &map.sources {
                        let (name, third_party) = match file_path(url) {
                            // The file of an inline sheet stands for it.
                            Some(path)
                                if *index == 0
                                    && self.inline_suffix.is_some()
                                    && crate::paths::file_uri(Path::new(self.entry.file))
                                        == *url =>
                            {
                                let suffix = self.inline_suffix.as_deref().unwrap_or_default();
                                (format!("{}{suffix}", self.name_of(&path)), false)
                            }
                            Some(path) => (self.name_of(&path), !self.package_of(&path).is_empty()),
                            None => (url.clone(), false),
                        };
                        if third_party && !styles.source_map_vendor {
                            ignore.push(sources.len());
                        }
                        sources.push(name);
                    }
                }
                None => {
                    contents.push(Some(file.css.clone()));
                    if !file.package.is_empty() && !styles.source_map_vendor {
                        ignore.push(sources.len());
                    }
                    sources.push(file.name.clone().unwrap_or_default());
                }
            }
        }
        let contents = styles.sources_content.then_some(contents.as_slice());
        css::source_map_json(&sources, contents, mappings, &bundle.names, &ignore)
    }

    fn resolve(&mut self, from: usize, url: &str, at: usize) -> Option<Import> {
        let source = &mut self.sources[from];
        let (base, messages) = (&source.base, &mut source.messages);
        let warn = |text| messages.push(warning(at, text));
        self.resolver.import(base, url, warn)
    }
}

impl css::Files for Sheets<'_, '_> {
    fn file(&self, index: usize) -> &css::File {
        &self.files[index]
    }

    fn load_source_map(&mut self, from: usize, url: &str) -> Option<css::InputSourceMap> {
        // Not for an inline sheet, nor one of a `data:` URL.
        let Origin::File(path) = &self.sources[from].origin else {
            return None;
        };
        if from == 0 && self.entry.order.is_some() {
            return None;
        }
        // Those of other packages, only with `sourceMap.vendor`.
        if !self.package_of(path).is_empty() && !self.c.styles.source_map_vendor {
            return None;
        }
        let (json, map_path) = if let Some(data) = url.strip_prefix("data:") {
            (data_url_text(data)?, path.clone())
        } else {
            let Some(map_path) = resolve_relative(path, url) else {
                self.failure.get_or_insert((
                    Some(format!("the sourceMappingURL \"{url}\" of a style sheet")),
                    String::new(),
                ));
                return None;
            };
            (read_resource(&map_path)?, map_path)
        };
        let mut map = css::InputSourceMap::parse(&json)?;
        let base = crate::paths::file_uri(Path::new(&map_path));
        for source in &mut map.sources {
            *source = resolve_uri(&base, source);
        }
        Some(map)
    }

    fn rewrite(&mut self, from: usize, url: &str, at: usize, kind: Url) -> String {
        let source = &mut self.sources[from];
        let (base, messages) = (&source.base, &mut source.messages);
        let warn = |text| messages.push(warning(at, text));
        self.resolver.rewrite(base, url, kind, warn)
    }

    fn import(&mut self, from: usize, url: &str, at: usize) -> Option<usize> {
        let import = self.resolve(from, url, at)?;
        let key = match &import {
            Import::File(path) | Import::Data(path) => path.clone(),
            Import::Disabled => String::new(),
        };
        if let Some(known) = self.by_path.get(&key) {
            return Some(*known);
        }
        let in_data_url = |directory: &str| Base {
            directory: directory.to_string(),
            in_data_url: true,
        };
        let directory = self.resolver.directory;
        let index = match import {
            Import::Disabled => self.add(
                String::new(),
                None,
                String::new(),
                in_data_url(directory),
                Origin::Data(String::new()),
            ),
            Import::Data(url) => {
                let css = css::css_of_data_url(&url).and_then(Result::ok);
                let name = css::data_url_name(&url);
                let base = in_data_url(directory);
                self.add(
                    css.unwrap_or_default(),
                    Some(name),
                    String::new(),
                    base,
                    Origin::Data(url),
                )
            }
            Import::File(path) => {
                let source = read_resource(&path).unwrap_or_default();
                let language = Language::of_path(&path);
                let mut input_map = None;
                let compiled = if language == Language::Css {
                    Ok(source)
                } else if language == Language::Less {
                    match less::compile(self.c, &source, &path, maps(self.c, self.global)) {
                        Ok(compiled) => {
                            input_map = compiled.map;
                            Ok(compiled.css)
                        }
                        Err(less::Failure::Unsupported(feature)) => {
                            Err((Some(feature), String::new()))
                        }
                        Err(less::Failure::Error {
                            message,
                            path: at,
                            line,
                            column,
                        }) => {
                            // Reported where the official compiler reports it: in
                            // the Less file (or the one it imports) at its line.
                            let file = at.unwrap_or_else(|| path.clone());
                            let text = read_resource(&file).unwrap_or_default();
                            let offset = less::offset_of(&text, line, column);
                            if self.failure.is_none() {
                                self.failure_at =
                                    Some(Problem::at(&file, &text, offset, message.clone(), false));
                            }
                            Err((None, message))
                        }
                    }
                } else if !self.c.include_paths.is_empty() {
                    let feature = "Sass with stylePreprocessorOptions.includePaths".to_string();
                    Err((Some(feature), String::new()))
                } else if self.c.sass {
                    let maps = maps(self.c, self.global);
                    let compiled = sass::compile(&source, Path::new(&path), language, maps);
                    compiled
                        .map(|compiled| {
                            input_map = compiled.map;
                            compiled.css
                        })
                        .map_err(|f| match f {
                            Failure::Unsupported(feature) => {
                                (Some(feature.to_string()), String::new())
                            }
                            Failure::Error(message) => (None, message),
                        })
                } else {
                    let feature = "Sass or Less style file".to_string();
                    Err((Some(feature), String::new()))
                };
                let css = compiled.unwrap_or_else(|failure| {
                    self.failure.get_or_insert(failure);
                    String::new()
                });
                let name = self.name_of(&path);
                let package = self.package_of(&path);
                let base = Base {
                    directory: parent(&path).to_string(),
                    in_data_url: false,
                };
                let origin = if language == Language::Css {
                    Origin::File(path)
                } else {
                    Origin::Compiled(path)
                };
                let index = self.add(css, Some(name), package, base, origin);
                self.files[index].input_map = input_map;
                index
            }
        };
        self.by_path.insert(key, index);
        Some(index)
    }
}

/// Who a style sheet is compiled for.
#[derive(Clone, Copy)]
enum Owner<'a> {
    Component(&'a DirectiveMeta),
    /// A global style sheet of `web/`: its file and its text. Its problems are
    /// at its start, as the official command reports those without a place.
    Global {
        path: &'a str,
        text: &'a str,
    },
}

/// Whether the style sheets of this kind have source maps: those of components
/// not when they are hidden, as in the official compiler.
fn maps(c: &Compiler, global: bool) -> bool {
    if global {
        c.styles.source_map
    } else {
        c.styles.maps()
    }
}

/// The compiled CSS of a sheet and its source map (JSON), without a comment that
/// names the map.
pub(crate) struct CompiledSheet {
    pub css: String,
    pub map: Option<String>,
}

struct Compilation<'a> {
    c: &'a Compiler,
    owner: Owner<'a>,
    media: Vec<Media>,
    warnings: &'a mut Vec<Problem>,
}

impl Compilation<'_> {
    fn global(&self) -> bool {
        matches!(self.owner, Owner::Global { .. })
    }

    /// The Dart file of the component.
    fn unit(&self) -> Option<&Library> {
        match self.owner {
            Owner::Component(m) => Some(m.class.unit()),
            Owner::Global { .. } => None,
        }
    }

    fn error(&self, message: String) -> Problem {
        match self.owner {
            Owner::Component(m) => Problem::error(m.class.unit(), m.class.info().offset, message),
            Owner::Global { path, text } => Problem::at(path, text, 0, message, false),
        }
    }

    fn unsupported(&self, feature: &str) -> Problem {
        match self.owner {
            Owner::Component(m) => {
                Problem::unsupported(m.class.unit(), m.class.info().offset, feature)
            }
            Owner::Global { path, text } => Problem::at(path, text, 0, feature.to_string(), true),
        }
    }

    /// The CSS of a sheet, with its URLs resolved and the map of a component
    /// sheet in it. Refuses Sass when the compiler does not allow it.
    fn sheet(&mut self, sheet: Sheet) -> Result<String, Problem> {
        let compiled = self.compile(sheet)?;
        // The map goes in the sheet, as a `data:` URL; the CLI links a file.
        Ok(match compiled.map {
            Some(map) => format!(
                "{}/*# sourceMappingURL=data:application/json;base64,{} */\n",
                compiled.css,
                css::base64_encoded(map.as_bytes())
            ),
            None => compiled.css,
        })
    }

    /// The CSS of a sheet, with its URLs resolved, and its source map.
    fn compile(&mut self, sheet: Sheet) -> Result<CompiledSheet, Problem> {
        let c = self.c;
        let global = self.global();
        let maps = maps(c, global);
        let is_css = sheet.language == Language::Css;
        let mut input_map = None;
        let css = if is_css {
            Cow::Borrowed(&sheet.source)
        } else if sheet.language == Language::Less {
            match less::compile(c, &sheet.source, sheet.file, maps) {
                Ok(compiled) => {
                    input_map = compiled.map;
                    Cow::Owned(compiled.css)
                }
                Err(less::Failure::Unsupported(feature)) => return Err(self.unsupported(&feature)),
                Err(less::Failure::Error {
                    message,
                    path,
                    line,
                    column,
                }) => {
                    return Err(self.less_error(&sheet, message, path, line, column));
                }
            }
        } else if c.sass && !c.include_paths.is_empty() {
            return Err(self.unsupported("Sass with stylePreprocessorOptions.includePaths"));
        } else if c.sass {
            let file = Path::new(sheet.file);
            let compiled = sass::compile(&sheet.source, file, sheet.language, maps);
            let compiled = compiled.map_err(|f| match f {
                Failure::Unsupported(feature) => self.unsupported(feature),
                Failure::Error(message) => self.error(message),
            })?;
            input_map = compiled.map;
            Cow::Owned(compiled.css)
        } else {
            return Err(self.unsupported(sheet.feature));
        };
        let css = css.into_owned();
        let lowers = c.lowering.matches(&css)
            && css::lowered(&css, Some(&c.targets)) != css::lowered(&css, None);
        let contains = |text: &[u8]| {
            let mut windows = css.as_bytes().windows(text.len());
            windows.any(|w| w.eq_ignore_ascii_case(text))
        };
        let has_imports = contains(b"@import");
        let processes = if global {
            c.styles.minify || c.styles.source_map
        } else {
            c.styles.processes()
        };
        if !lowers && !processes && !has_imports && !contains(b"url(") {
            return Ok(CompiledSheet { css, map: None });
        }
        c.resources.record_web();
        let directory = parent(sheet.file);
        let mut sheets = Sheets {
            c,
            global,
            resolver: Resolver {
                resources: &c.resources,
                urls: &c.media_urls,
                packages: &c.program.packages,
                directory,
                global,
                media: Vec::new(),
            },
            entry: &sheet,
            files: Vec::new(),
            sources: Vec::new(),
            by_path: FxHashMap::default(),
            failure: None,
            inline_suffix: None,
            failure_at: None,
        };
        let class = match self.owner {
            Owner::Component(m) => m.name(),
            Owner::Global { .. } => "",
        };
        sheets.add_entry(&css, class);
        sheets.files[0].input_map = input_map;
        let bundles = lowers
            || processes
            || has_imports
                && css::imports(&css)
                    .iter()
                    .any(|(url, at)| sheets.resolve(0, url, *at).is_some());
        let mut map = None;
        let out = if bundles {
            sheets.sources[0].messages.clear();
            // The global styles bundle of the CLI sets `legalComments`; the
            // bundles of component sheets have the default of esbuild.
            let legal_comments = match (global, c.styles.remove_special_comments) {
                (false, _) => css::LegalComments::EndOfFile,
                (true, false) => css::LegalComments::Inline,
                (true, true) => css::LegalComments::None,
            };
            let options = css::BundleOptions {
                targets: Some(&c.targets),
                minify: c.styles.minify,
                legal_comments,
                source_map: maps,
            };
            let bundle = css::bundle(&mut sheets, 0, options);
            map = bundle
                .mappings
                .as_ref()
                .map(|mappings| sheets.source_map(&bundle, mappings));
            for source in &mut sheets.sources {
                std::mem::swap(&mut source.url_messages, &mut source.messages);
                source.messages.clear();
            }
            for (i, message) in bundle.messages {
                sheets.sources[i].messages.push(message);
            }
            bundle.css
        } else {
            let source = &mut sheets.sources[0];
            let (resolver, base) = (&mut sheets.resolver, &source.base);
            let messages = &mut source.messages;
            css::rewrite_urls(&css, |url, at, kind| {
                resolver.rewrite(base, url, kind, |text| messages.push(warning(at, text)))
            })
            .unwrap_or(css)
        };
        let Sheets {
            resolver,
            files,
            sources,
            failure,
            failure_at,
            ..
        } = sheets;
        if let Some(problem) = failure_at {
            return Err(problem);
        }
        if let Some((feature, message)) = failure {
            return Err(match feature {
                Some(feature) => self.unsupported(&feature),
                None => self.error(message),
            });
        }
        self.media.extend(resolver.media);
        for (i, (file, source)) in files.iter().zip(&sources).enumerate() {
            for message in source.messages.iter().chain(&source.url_messages) {
                let problem = if i == 0 {
                    self.problem_of_entry(&sheet, file, message)
                } else {
                    self.problem_of_import(&file.css, source, message)
                };
                if message.is_error {
                    return Err(problem);
                }
                self.warnings.push(Problem {
                    is_warning: true,
                    ..problem
                });
            }
        }
        Ok(CompiledSheet { css: out, map })
    }

    /// The error of the Less compilation of `sheet`, where the official
    /// compiler reports it: in the sheet, or in the file it names.
    fn less_error(
        &self,
        sheet: &Sheet,
        message: String,
        path: Option<String>,
        line: usize,
        column: usize,
    ) -> Problem {
        let in_entry = match &path {
            None => true,
            Some(p) => p == sheet.file,
        };
        if !in_entry {
            let path = path.unwrap_or_default();
            let text = read_resource(&path).unwrap_or_default();
            let at = less::offset_of(&text, line, column);
            return Problem::at(&path, &text, at, message, false);
        }
        let at = less::offset_of(&sheet.source, line, column);
        match (sheet.place, self.unit()) {
            (Place::File, _) => Problem::at(sheet.file, &sheet.source, at, message, false),
            (Place::After(start), Some(unit)) => Problem::error(
                unit,
                after(&unit.source, start, units(&sheet.source[..at])),
                message,
            ),
            _ => self.error(message),
        }
    }

    /// Where a message about the CSS of `sheet` is in what the author wrote.
    fn problem_of_entry(&self, sheet: &Sheet, file: &css::File, message: &Message) -> Problem {
        let css = &file.css;
        let is_css = sheet.language == Language::Css;
        let mut text = message.text.clone();
        if !is_css {
            // Through the map of the compiler, when there is one. The crate
            // does it for the global sheets only: no component sheet of the
            // corpora has a warning with a map, to prove the other way.
            if self.global()
                && let Some((path, line, column)) = mapped(file, message.offset)
            {
                let source = read_resource(&path).unwrap_or_default();
                let at = less::offset_of(&source, line, column);
                return Problem::at(&path, &source, at, text, false);
            }
            text += &compiled_from(sheet.file, css, message.offset);
        }
        match (sheet.place, self.unit()) {
            (Place::File, _) => {
                let at = if is_css { message.offset } else { 0 };
                Problem::at(sheet.file, &sheet.source, at, text, false)
            }
            (Place::After(start), Some(unit)) if is_css => {
                let at = after(&unit.source, start, units(&css[..message.offset]));
                Problem::error(unit, at, text)
            }
            _ => self.error(text),
        }
    }

    fn problem_of_import(&self, css: &str, source: &Source, message: &Message) -> Problem {
        let mut text = message.text.clone();
        match &source.origin {
            Origin::File(path) => Problem::at(path, css, message.offset, text, false),
            Origin::Data(url) => {
                let name = css::data_url_name(url);
                text += &format!(" (in the imported stylesheet {name})");
                self.error(text)
            }
            Origin::Compiled(path) => {
                text += &compiled_from(path, css, message.offset);
                self.error(text)
            }
        }
    }

    fn file(&mut self, m: &DirectiveMeta, url: &str) -> Result<String, Problem> {
        let missing = self.error(format!("Could not read style '{url}' of {}", m.name()));
        let packages = &self.c.program.packages;
        let Some(path) = packages.resource_path(m.class.unit(), url) else {
            return Err(missing);
        };
        let sheet = |source, file, language| Sheet {
            source,
            file,
            language,
            place: Place::File,
            order: None,
            feature: "Sass or Less style file",
        };
        let language = Language::of_path(&path);
        let text = read_resource(&path);
        if language != Language::Css {
            return self.sheet(sheet(text.ok_or(missing)?, &path, language));
        }
        if let Some(text) = text
            && !text.starts_with(GENERATED_CSS_MARKER)
        {
            return self.sheet(sheet(text, &path, language));
        }
        // A CSS file that does not exist, or that a build wrote, stands for the
        // Sass or Less file next to it.
        let base = match path.len().checked_sub(".css".len()) {
            Some(end) if path.as_bytes()[end..].eq_ignore_ascii_case(b".css") => &path[..end],
            _ => &path,
        };
        for (extension, language) in [
            ("scss", Language::Scss),
            ("sass", Language::Sass),
            ("less", Language::Less),
        ] {
            let file = format!("{base}.{extension}");
            if let Some(text) = read_resource(&file) {
                return self.sheet(sheet(text, &file, language));
            }
        }
        Err(missing)
    }
}

/// Compiles the global style sheet at `path` (`.scss`, `.sass` or `.less`),
/// whose text is `text`, as `ngx build` compiles the global styles of `web/`:
/// its URLs relative to its own directory, the legal comments and the source
/// map of the global styles bundle of the CLI. The warnings go to `warnings`,
/// and the files that the URLs name to `media`.
pub(crate) fn compile_global(
    c: &Compiler,
    path: &str,
    text: &str,
    warnings: &mut Vec<Problem>,
    media: &mut Vec<Media>,
) -> Result<CompiledSheet, Problem> {
    let mut compilation = Compilation {
        c,
        owner: Owner::Global { path, text },
        media: Vec::new(),
        warnings,
    };
    let compiled = compilation.compile(Sheet {
        source: text.to_string(),
        file: path,
        language: Language::of_path(path),
        place: Place::File,
        order: None,
        feature: "Sass style sheet",
    })?;
    media.append(&mut compilation.media);
    Ok(compiled)
}

/// The style sheets of a component and the encapsulation they need.
pub(super) fn compile(
    c: &Compiler,
    m: &DirectiveMeta,
    info: &TemplateInfo,
    template: &Template,
    (problems, warnings): (&mut Vec<Problem>, &mut Vec<Problem>),
) -> Styles {
    let mut styles = Styles {
        sheets: Vec::new(),
        encapsulation: Encapsulation::None,
        media: Vec::new(),
    };
    let Some(component) = &m.component else {
        return styles;
    };
    let (unit, at) = (m.class.unit(), m.class.info().offset);
    let mut compilation = Compilation {
        c,
        owner: Owner::Component(m),
        media: Vec::new(),
        warnings,
    };
    let mut sheets = Vec::new();
    for url in component.style_urls.iter().chain(&template.style_urls) {
        match compilation.file(m, url) {
            Ok(css) => sheets.push(css),
            Err(p) => problems.push(p),
        }
    }
    let content = |literal: usize| literal + locations::content_offset(&unit.source[literal..]);
    let inline = |source: &str, language, place| Sheet {
        source: source.to_string(),
        file: &unit.path,
        language,
        place,
        order: None,
        feature: "inline styles in a language other than CSS",
    };
    let mut sources: Vec<Sheet> = component
        .styles
        .iter()
        .map(|s| {
            let place = s.literal.map(content).map_or(Place::Unknown, Place::After);
            inline(&s.text, c.inline_language, place)
        })
        .collect();
    let literal = component.template.as_ref().map(|t| content(t.offset));
    let mut cursor = 0;
    for source in &template.styles {
        sources.push(match (literal, &info.path) {
            (Some(start), _) => {
                // The text of the element, as it is in the template.
                let found = info.text[cursor..]
                    .find(source.as_str())
                    .map(|i| cursor + i);
                let place = found.map_or(Place::Unknown, |at| {
                    cursor = at + source.len();
                    Place::After(after(&unit.source, start, units(&info.text[..at])))
                });
                inline(source, c.inline_language, place)
            }
            // Those of an external template are always CSS.
            (None, file) => Sheet {
                file: file.as_deref().unwrap_or(&unit.path),
                ..inline(source, Language::Css, Place::Unknown)
            },
        });
    }
    let mut refused = false;
    for (i, sheet) in sources.into_iter().enumerate() {
        let order = Some(i);
        match compilation.sheet(Sheet { order, ..sheet }) {
            Ok(css) => sheets.push(css),
            Err(p) if !refused => {
                refused = true;
                problems.push(p);
            }
            Err(_) => {}
        }
    }
    styles.media = compilation.media;
    let encapsulation = component.encapsulation;
    if encapsulation.is_shadow()
        && let Some(e) = m.selector.as_deref().and_then(shadow_selector_error)
    {
        problems.push(Problem::error(unit, at, e));
    }
    let mut shadow = ShadowCss::new(m.is_compat);
    styles.sheets = sheets
        .iter()
        .map(|s| namespace_css_variables(s))
        .map(|s| {
            if encapsulation == Encapsulation::Emulated {
                shadow.shim(&s)
            } else {
                s
            }
        })
        .filter(|s| !trim(s).is_empty())
        .collect();
    if !styles.sheets.is_empty() || encapsulation != Encapsulation::Emulated {
        styles.encapsulation = encapsulation;
    }
    styles
}

/// The path of a `file:` URL.
fn file_path(url: &str) -> Option<String> {
    crate::paths::file_path(url)
}

/// `reference`, a path relative to the file `path` or a `file:` URL; `None` for
/// another kind of URL, or one with a query or a fragment.
fn resolve_relative(path: &str, reference: &str) -> Option<String> {
    if reference.contains(['?', '#', '%']) {
        return None;
    }
    if reference.starts_with("file:") {
        return file_path(reference);
    }
    let scheme = reference.split_once(':').map(|(s, _)| s);
    if scheme.is_some_and(|s| {
        s.len() > 1
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    }) {
        return None;
    }
    let base = crate::paths::file_uri(Path::new(path));
    file_path(&resolve_uri(&base, reference))
}

/// `reference` resolved against the URL `base`, as `Uri.resolve` of Dart does
/// for paths.
fn resolve_uri(base: &str, reference: &str) -> String {
    let has_scheme = reference.split_once(':').is_some_and(|(s, _)| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
            && !s.contains('/')
    });
    if has_scheme {
        return reference.to_string();
    }
    let (origin, path) = match base.find("://") {
        Some(i) => {
            let after = &base[i + 3..];
            let end = after.find('/').map_or(base.len(), |j| i + 3 + j);
            (&base[..end], &base[end..])
        }
        None => ("", base),
    };
    let merged = if reference.starts_with('/') {
        reference.to_string()
    } else {
        let directory = &path[..path.rfind('/').map_or(0, |i| i + 1)];
        format!("{directory}{reference}")
    };
    // Removes the dot segments.
    let mut out: Vec<&str> = Vec::new();
    let segments: Vec<&str> = merged.split('/').collect();
    for (i, segment) in segments.iter().enumerate() {
        match *segment {
            "." => {
                if i + 1 == segments.len() {
                    out.push("");
                }
            }
            ".." => {
                if out.len() > 1 {
                    out.pop();
                }
                if i + 1 == segments.len() {
                    out.push("");
                }
            }
            s => out.push(s),
        }
    }
    format!("{origin}{}", out.join("/"))
}

/// The text of the data of a `data:` URL, as `Uri.data` of Dart reads it.
fn data_url_text(data: &str) -> Option<String> {
    let (kind, payload) = data.split_once(',')?;
    let bytes = if kind.ends_with(";base64") {
        css::base64_decoded(payload).ok()?
    } else {
        css::percent_decoded(payload).ok()?
    };
    String::from_utf8(bytes).ok()
}
