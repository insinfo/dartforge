//! The styles of a component.

use std::borrow::Cow;
use std::path::Path;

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
use crate::program::location_in;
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
    resolver: Resolver<'a>,
    entry: &'a Sheet<'s>,
    files: Vec<css::File>,
    sources: Vec<Source>,
    by_path: FxHashMap<String, usize>,
    /// Why an imported style sheet cannot be compiled: the unsupported feature, or
    /// the error.
    failure: Option<(Option<String>, String)>,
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
        self.files.push(css::File { css, name, package });
        self.sources.push(Source {
            base,
            origin,
            messages: Vec::new(),
            url_messages: Vec::new(),
        });
        self.files.len() - 1
    }

    fn add_entry(&mut self, css: &str, m: &DirectiveMeta) {
        let file = self.entry.file;
        let mut name = self.name_of(file);
        match self.entry.order {
            Some(order) => name += &format!("?class={}&order={order}", m.name()),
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
                let compiled = if language == Language::Css {
                    Ok(source)
                } else if self.c.sass {
                    sass::compile(&source, Path::new(&path), language).map_err(|f| match f {
                        Failure::Unsupported(feature) => (Some(feature.to_string()), String::new()),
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
                self.add(css, Some(name), package, base, origin)
            }
        };
        self.by_path.insert(key, index);
        Some(index)
    }
}

struct Compilation<'a> {
    c: &'a Compiler,
    m: &'a DirectiveMeta,
    media: Vec<Media>,
    warnings: &'a mut Vec<Problem>,
}

impl Compilation<'_> {
    fn error(&self, message: String) -> Problem {
        Problem::error(self.m.class.unit(), self.m.class.info().offset, message)
    }

    fn unsupported(&self, feature: &str) -> Problem {
        Problem::unsupported(self.m.class.unit(), self.m.class.info().offset, feature)
    }

    /// The CSS of a sheet, with its URLs resolved. Refuses Sass when the compiler
    /// does not allow it.
    fn sheet(&mut self, sheet: Sheet) -> Result<String, Problem> {
        let c = self.c;
        let is_css = sheet.language == Language::Css;
        let css = if is_css {
            Cow::Borrowed(&sheet.source)
        } else if c.sass {
            let file = Path::new(sheet.file);
            let css = sass::compile(&sheet.source, file, sheet.language);
            Cow::Owned(css.map_err(|f| match f {
                Failure::Unsupported(feature) => self.unsupported(feature),
                Failure::Error(message) => self.error(message),
            })?)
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
        if !lowers && !has_imports && !contains(b"url(") {
            return Ok(css);
        }
        c.resources.record_web();
        let directory = parent(sheet.file);
        let mut sheets = Sheets {
            c,
            resolver: Resolver {
                resources: &c.resources,
                packages: &c.program.packages,
                directory,
                media: Vec::new(),
            },
            entry: &sheet,
            files: Vec::new(),
            sources: Vec::new(),
            by_path: FxHashMap::default(),
            failure: None,
        };
        sheets.add_entry(&css, self.m);
        let bundles = lowers
            || has_imports
                && css::imports(&css)
                    .iter()
                    .any(|(url, at)| sheets.resolve(0, url, *at).is_some());
        let out = if bundles {
            sheets.sources[0].messages.clear();
            let bundle = css::bundle(&mut sheets, 0, Some(&c.targets));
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
            ..
        } = sheets;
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
                    self.problem_of_entry(&sheet, &file.css, message)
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
        Ok(out)
    }

    /// Where a message about the CSS of `sheet` is in what the author wrote.
    fn problem_of_entry(&self, sheet: &Sheet, css: &str, message: &Message) -> Problem {
        let is_css = sheet.language == Language::Css;
        let mut text = message.text.clone();
        if !is_css {
            text += &compiled_from(sheet.file, css, message.offset);
        }
        let unit = self.m.class.unit();
        match sheet.place {
            Place::File => {
                let at = if is_css { message.offset } else { 0 };
                Problem::at(sheet.file, &sheet.source, at, text, false)
            }
            Place::After(start) if is_css => {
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

    fn file(&mut self, url: &str) -> Result<String, Problem> {
        let missing = self.error(format!("Could not read style '{url}' of {}", self.m.name()));
        let packages = &self.c.program.packages;
        let Some(path) = packages.resource_path(self.m.class.unit(), url) else {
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
        m,
        media: Vec::new(),
        warnings,
    };
    let mut sheets = Vec::new();
    for url in component.style_urls.iter().chain(&template.style_urls) {
        match compilation.file(url) {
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
    if let Some(option) = c.style_option
        && !sheets.is_empty()
    {
        problems.push(Problem::unsupported(
            unit,
            at,
            format!("styles with the ngx.json option '{option}'"),
        ));
    }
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
