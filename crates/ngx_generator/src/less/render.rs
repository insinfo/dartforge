//! The entry point: port of `less.dart` (`render`, `LessOptions`).

use std::rc::Rc;

use rustc_hash::FxHashMap;

use super::context::{Context, ParseContext, math, rewrite_urls};
use super::error::LessError;
use super::gen_css::gen_css;
use super::imports::ImportManager;
use super::parser::Parser;
use super::source_map::SourceMapOutput;
pub(crate) use super::source_map::{SourceMapGenerator, SourceMapOptions};
use super::tree::{FileInfo, Tree};
use super::visitors::transform_tree;
use super::{ExtraFunction, Fail, LessFiles, LogMessage, Session};

/// The options of a compilation (`LessOptions`).
#[derive(Clone, Debug)]
pub(crate) struct LessOptions {
    pub filename: Option<String>,
    pub paths: Vec<String>,
    pub math: i32,
    pub strict_units: bool,
    pub rewrite_urls: i32,
    pub rootpath: String,
    pub url_args: String,
    pub compress: bool,
    pub dump_line_numbers: Option<String>,
    pub strict_imports: bool,
    pub process_imports: bool,
    pub javascript_enabled: bool,
    pub disable_plugin_rule: bool,
    pub global_vars: Option<Vec<(String, String)>>,
    pub modify_vars: Option<Vec<(String, String)>>,
    pub banner: Option<String>,
    pub quiet: bool,
    pub quiet_deprecations: bool,
    pub source_map: Option<SourceMapOptions>,
}

impl Default for LessOptions {
    fn default() -> Self {
        LessOptions {
            filename: None,
            paths: Vec::new(),
            math: math::PARENS_DIVISION,
            strict_units: false,
            rewrite_urls: rewrite_urls::OFF,
            rootpath: String::new(),
            url_args: String::new(),
            compress: false,
            dump_line_numbers: None,
            strict_imports: false,
            process_imports: true,
            javascript_enabled: false,
            disable_plugin_rule: false,
            global_vars: None,
            modify_vars: None,
            banner: None,
            quiet: false,
            quiet_deprecations: false,
            source_map: None,
        }
    }
}

/// The result of a compilation.
#[derive(Debug)]
pub(crate) struct LessResult {
    pub css: String,
    pub map: Option<SourceMapGenerator>,
    /// The imported files.
    #[allow(dead_code)]
    pub imports: Vec<String>,
}

/// What a compilation logs, when asked for.
pub(crate) type Log = Option<Vec<LogMessage>>;

/// `render`: the CSS of `input` (and its source map), or the error. With
/// `log`, the warnings are collected there.
pub(crate) fn render(
    input: &str,
    options: &LessOptions,
    files: Option<&dyn LessFiles>,
    log: &mut Log,
    extra_functions: &FxHashMap<String, ExtraFunction>,
) -> Result<LessResult, Fail> {
    let parse_cx = ParseContext {
        rewrite_urls: options.rewrite_urls,
        rootpath: options.rootpath.clone(),
        strict_imports: options.strict_imports,
        dump_line_numbers: options.dump_line_numbers.clone(),
        process_imports: options.process_imports,
        disable_plugin_rule: options.disable_plugin_rule,
        quiet: options.quiet,
        quiet_deprecations: options.quiet_deprecations,
        has_logger: log.is_some(),
    };
    let filename = options.filename.clone().unwrap_or_else(|| "input".into());
    let entry_path = match filename.rfind(['/', '\\']) {
        Some(p) => filename[..p + 1].to_string(),
        None => String::new(),
    };
    let rootpath = &options.rootpath;
    let root_info = Rc::new(FileInfo {
        filename: Some(filename.clone()),
        rewrite_urls: options.rewrite_urls,
        // add in a missing trailing slash
        rootpath: Some(if rootpath.is_empty() || rootpath.ends_with('/') {
            rootpath.clone()
        } else {
            format!("{rootpath}/")
        }),
        current_directory: entry_path.clone(),
        entry_path,
        root_filename: Some(filename.clone()),
        reference: false,
    });
    let mut s = Session {
        t: Tree::new(),
        imports: ImportManager::new(&filename),
        files,
        paths: options.paths.clone(),
        log: log.take(),
        extra_functions: extra_functions.clone(),
        depth: 0,
    };
    let result = compile(&mut s, input, options, &parse_cx, root_info);
    *log = s.log.take();
    result
}

fn compile(
    s: &mut Session<'_>,
    input: &str,
    options: &LessOptions,
    parse_cx: &ParseContext,
    root_info: Rc<FileInfo>,
) -> Result<LessResult, Fail> {
    let root = Parser::new(s, parse_cx.clone(), root_info).parse(
        input,
        options.global_vars.as_deref(),
        options.modify_vars.as_deref(),
        options.banner.as_deref(),
    )?;
    let output = (|| -> Result<LessResult, Fail> {
        let mut cx = Context {
            compress: options.compress,
            math: Some(options.math),
            strict_units: options.strict_units,
            url_args: Rc::from(options.url_args.as_str()),
            javascript_enabled: options.javascript_enabled,
            rewrite_urls: Some(options.rewrite_urls),
            ..Context::new()
        };
        let evald = transform_tree(s, root, &mut cx)?;
        if options.compress {
            s.warn(
                "The compress option has been deprecated. \
                 We recommend you use a dedicated css minifier, for instance see less-plugin-clean-css."
                    .into(),
            );
        }
        let mut cx = Context {
            compress: options.compress,
            dump_line_numbers: options.dump_line_numbers.as_deref().map(Rc::from),
            strict_units: options.strict_units,
            num_precision: Some(8),
            ..Context::new()
        };
        let imports = s.imports.imports();
        let Some(map_options) = &options.source_map else {
            let mut out = super::context::StringOutput::new();
            gen_css(&mut s.t, &mut cx, evald, &mut out)?;
            return Ok(LessResult {
                css: out.out,
                map: None,
                imports,
            });
        };
        let (css, map) =
            gen_css_with_source_map(s, evald, &mut cx, map_options, options.filename.as_deref())?;
        Ok(LessResult { css, map, imports })
    })();
    match output {
        Err(Fail::Less(e)) => Err(LessError::wrap(&e, Some(&s.imports.contents), None).into()),
        other => other,
    }
}

/// `\.[^/.]+$` removed.
fn without_extension(name: &str) -> &str {
    match name.rfind('.') {
        Some(p) if p + 1 < name.len() && !name[p + 1..].contains('/') => &name[..p],
        _ => name,
    }
}

fn non_empty(text: &Option<String>) -> Option<String> {
    text.clone().filter(|t| !t.is_empty())
}

/// `genCSSWithSourceMap`.
fn gen_css_with_source_map(
    s: &mut Session<'_>,
    root: super::tree::Id,
    cx: &mut Context,
    options: &SourceMapOptions,
    input_filename: Option<&str>,
) -> Result<(String, Option<SourceMapGenerator>), Fail> {
    let mut basepath = options.basepath.clone();
    let mut output_filename = non_empty(&options.output_filename);
    let mut map_filename = non_empty(&options.filename);
    if let Some(input) = input_filename {
        // Default basepath to the input file's directory if not set
        let slash = input.rfind(['/', '\\']);
        if basepath.is_none() {
            basepath = Some(match slash {
                Some(p) => input[..p].to_string(),
                None => ".".into(),
            });
        }
        let basename = without_extension(&input[slash.map_or(0, |p| p + 1)..]).to_string();
        if map_filename.is_none() {
            map_filename = Some(format!(
                "{}.map",
                output_filename
                    .clone()
                    .unwrap_or_else(|| format!("{basename}.css"))
            ));
        }
        if output_filename.is_none() {
            output_filename = Some(format!("{basename}.css"));
        }
    } else if let Some(output) = &output_filename
        && map_filename.is_none()
    {
        map_filename = Some(format!("{output}.map"));
    }
    let output_filename = output_filename.unwrap_or_else(|| "output.css".into());
    let rootpath = match &options.rootpath {
        None => String::new(),
        Some(p) if p.is_empty() => String::new(),
        Some(p) => {
            let p = p.replace('\\', "/");
            if p.ends_with('/') { p } else { format!("{p}/") }
        }
    };
    let imports = std::mem::take(&mut s.imports);
    let mut output = SourceMapOutput::new(
        &imports,
        output_filename.replace('\\', "/"),
        basepath
            .as_deref()
            .map_or(String::new(), |b| b.replace('\\', "/")),
        rootpath,
        options.output_source_files,
    );
    let result = gen_css(&mut s.t, cx, root, &mut output);
    let css = std::mem::take(&mut output.css);
    let is_empty = css.is_empty();
    let generator = std::mem::take(&mut output.generator);
    let url_of = |output: &SourceMapOutput<'_>, url: String| -> String {
        if basepath.is_some() {
            output.remove_basepath(&url)
        } else {
            url
        }
    };
    let map = if is_empty { None } else { Some(generator) };
    let annotated = match &map {
        Some(map) if !options.disable_annotation => {
            let url = if options.is_file_inline {
                Some(format!(
                    "data:application/json;base64,{}",
                    base64(map.to_json().as_bytes())
                ))
            } else {
                let url = non_empty(&options.url)
                    .or_else(|| map_filename.as_deref().map(|m| m.replace('\\', "/")));
                url.map(|u| url_of(&output, u))
            };
            match url {
                Some(url) if !url.is_empty() => format!("{css}/*# sourceMappingURL={url} */"),
                _ => css.clone(),
            }
        }
        _ => css.clone(),
    };
    drop(output);
    s.imports = imports;
    result?;
    Ok((annotated, map))
}

fn base64(data: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(DIGITS[(n >> 18) as usize & 63] as char);
        out.push(DIGITS[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            DIGITS[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            DIGITS[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}
