//! The application output of `ngx build` (`"browser"` in `ngx.json`), as far
//! as the generated code depends on it: the configuration a build uses by
//! default (`defaultConfiguration`, else `production`), the validation of the
//! options (`normalizeApplicationOptions` of
//! `lib/src/cli/application/options.dart`, whose errors stop the build before
//! anything is generated), and the URLs of the files the stylesheets name
//! (`deployUrl`, `outputPath.media` and `outputHashing`). Compiling the
//! application and writing `dist/` is the ngx_next command's, not this crate's.

use std::path::Path;

use serde_json::{Map, Value};

use crate::codegen::style_resources::{is_within, join, relative};
use crate::project;

/// How the URLs of the files that the stylesheets name are written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MediaUrls {
    /// The `deployUrl` the URLs start with, instead of being relative.
    pub deploy_url: Option<String>,
    /// The directory of the output the files are copied to (`outputPath.media`).
    pub directory: String,
    /// Whether the names have their hash (`outputHashing` `all` or `media`).
    pub hashing: bool,
}

impl Default for MediaUrls {
    fn default() -> Self {
        MediaUrls {
            deploy_url: None,
            directory: "media".to_string(),
            hashing: true,
        }
    }
}

/// The configurations a build applies, and whether the package is an
/// application. With `codegen_only` (`ngx build --codegen-only`), those named.
///
/// # Errors
///
/// The message of the official command for options that are not valid.
pub(crate) fn configurations(
    root: &Path,
    named: &[String],
    codegen_only: bool,
) -> Result<(Vec<String>, bool), String> {
    let raw = project::options(root, named)?;
    if codegen_only || raw.get("browser").is_none_or(Value::is_null) {
        return Ok((named.to_vec(), false));
    }
    let default = match raw.get("defaultConfiguration") {
        None | Some(Value::Null) => "production".to_string(),
        Some(Value::String(name)) => name.clone(),
        Some(_) => {
            return Err(
                "ngx.json: \"defaultConfiguration\" must be a configuration name.".to_string(),
            );
        }
    };
    Ok((
        if named.is_empty() {
            vec![default]
        } else {
            named.to_vec()
        },
        true,
    ))
}

fn fail<T>(message: impl AsRef<str>) -> Result<T, String> {
    Err(format!("ngx.json: {}", message.as_ref()))
}

/// The unknown key of an object (`_keys`). Several are refused: the official
/// message names the first in the order of the file, which is not kept here.
fn keys(map: &Map<String, Value>, allowed: &[&str], what: &str) -> Result<(), String> {
    let unknown: Vec<&String> = map
        .keys()
        .filter(|k| !allowed.contains(&k.as_str()))
        .collect();
    match unknown.as_slice() {
        [] => Ok(()),
        [key] => fail(format!(
            "unknown option \"{what}.{key}\" (expected {}).",
            allowed.join(", ")
        )),
        _ => Err(format!(
            "ngx.json: several unknown options in \"{what}\" ({}): refused, as the official message names the \
             first in the order of the file",
            unknown
                .iter()
                .map(|k| k.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn is_falsy(value: Option<&Value>) -> bool {
    matches!(value, None | Some(Value::Null) | Some(Value::Bool(false)))
}

/// `p.equals(a, b) || p.isWithin(a, b)`.
fn within(directory: &str, path: &str) -> bool {
    directory == path || is_within(directory, path)
}

/// The name of the package (`readProjectName`).
fn project_name(root: &str) -> Result<String, String> {
    let file = format!("{root}/pubspec.yaml");
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Err(format!("no pubspec.yaml in {root}."));
    };
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let Some(rest) = line.strip_prefix("name:") else {
            continue;
        };
        let rest = rest.trim_start_matches([' ', '\t']);
        let rest = rest.strip_prefix(['\'', '"']).unwrap_or(rest);
        let end = rest
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        let name = &rest[..end];
        if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
            continue;
        }
        let after = rest[end..]
            .strip_prefix(['\'', '"'])
            .unwrap_or(&rest[end..]);
        let after = after.trim_start_matches([' ', '\t']);
        if after.is_empty() || after.starts_with('#') {
            return Ok(name.to_string());
        }
    }
    Err(format!("{file} has no name."))
}

fn optimization(value: Option<&Value>) -> Result<(), String> {
    let Some(value) = value.filter(|v| !v.is_null() && !v.is_boolean()) else {
        return Ok(());
    };
    let Value::Object(map) = value else {
        return fail("\"optimization\" must be a boolean or an object.");
    };
    keys(map, &["scripts", "styles", "fonts"], "optimization")?;
    let flag = |v: Option<&Value>, what: &str| -> Result<(), String> {
        match v {
            None | Some(Value::Null) | Some(Value::Bool(_)) => Ok(()),
            Some(_) => fail(format!("\"{what}\" must be a boolean.")),
        }
    };
    match map.get("styles") {
        Some(Value::Object(styles)) => {
            flag(styles.get("minify"), "optimization.styles.minify")?;
            flag(
                styles.get("inlineCritical"),
                "optimization.styles.inlineCritical",
            )?;
        }
        other => flag(other, "optimization.styles")?,
    }
    match map.get("fonts") {
        Some(Value::Object(fonts)) => {
            keys(fonts, &["inline"], "optimization.fonts")?;
            flag(fonts.get("inline"), "optimization.fonts.inline")?;
        }
        other => flag(other, "optimization.fonts")?,
    }
    flag(map.get("scripts"), "optimization.scripts")
}

fn source_map(value: Option<&Value>) -> Result<(), String> {
    let Some(value) = value.filter(|v| !v.is_null() && !v.is_boolean()) else {
        return Ok(());
    };
    let Value::Object(map) = value else {
        return fail("\"sourceMap\" must be a boolean or an object.");
    };
    keys(
        map,
        &["scripts", "styles", "hidden", "vendor", "sourcesContent"],
        "sourceMap",
    )?;
    for name in ["scripts", "styles", "hidden", "vendor", "sourcesContent"] {
        if !matches!(
            map.get(name),
            None | Some(Value::Null) | Some(Value::Bool(_))
        ) {
            return fail(format!("\"sourceMap.{name}\" must be a boolean."));
        }
    }
    Ok(())
}

fn assets(value: &Value, root: &str, web: &str) -> Result<(), String> {
    let Value::Array(entries) = value else {
        return fail("\"assets\" must be an array.");
    };
    for entry in entries {
        let output = match entry {
            Value::String(text) => {
                let path = join(root, &text.replace('\\', "/"));
                let base = if within(web, &path) {
                    web
                } else if within(root, &path) {
                    root
                } else {
                    return fail(format!(
                        "the {text} asset path must be within the package root."
                    ));
                };
                let file = Path::new(&path);
                let is_directory = !file.exists() || file.is_dir();
                let input = if is_directory {
                    path.clone()
                } else {
                    parent(&path).to_string()
                };
                posix(&relative(&input, base))
            }
            Value::Object(map) => {
                keys(
                    map,
                    &["glob", "input", "output", "ignore", "followSymlinks"],
                    "assets[]",
                )?;
                if !matches!(map.get("glob"), Some(Value::String(_))) {
                    return fail("\"glob\" of an asset is required and must be a string.");
                }
                let Some(Value::String(input)) = map.get("input") else {
                    return fail("\"input\" of an asset is required and must be a path.");
                };
                if !within(root, &join(root, &input.replace('\\', "/"))) {
                    return fail(format!(
                        "the {input} asset path must be within the package root."
                    ));
                }
                let output = match map.get("output") {
                    None | Some(Value::Null) => String::new(),
                    Some(Value::String(o)) => o.clone(),
                    Some(_) => return fail("\"output\" of an asset must be a path."),
                };
                match map.get("ignore") {
                    None | Some(Value::Null) => {}
                    Some(Value::Array(list)) if list.iter().all(Value::is_string) => {}
                    Some(_) => return fail("\"ignore\" of an asset must be an array of globs."),
                }
                if !matches!(
                    map.get("followSymlinks"),
                    None | Some(Value::Null) | Some(Value::Bool(_))
                ) {
                    return fail("\"followSymlinks\" of an asset must be a boolean.");
                }
                let stripped = output.trim_start_matches(['/', '\\']).replace('\\', "/");
                posix(&normalize_relative(&stripped))
            }
            _ => return fail("an asset must be a path or an object."),
        };
        if output == ".." || output.starts_with("../") {
            return fail("an asset cannot be written to a location outside of the output path.");
        }
    }
    Ok(())
}

fn parent(path: &str) -> &str {
    match path.rfind('/') {
        Some(0) => "/",
        Some(i) => &path[..i],
        None => "",
    }
}

/// `_posix`: `.` is empty.
fn posix(path: &str) -> String {
    if path == "." {
        String::new()
    } else {
        path.to_string()
    }
}

/// `p.posix.normalize(p.join('.', path))` of a relative path.
fn normalize_relative(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// The URLs of the media of an application, after the validation of its
/// options (`normalizeApplicationOptions`); `root` has `/` separators.
///
/// # Errors
///
/// The message of the official command for options that are not valid.
pub(crate) fn media_urls(root: &str, options: &Map<String, Value>) -> Result<MediaUrls, String> {
    let string = |name: &str| -> Result<Option<String>, String> {
        match options.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.clone())),
            Some(_) => fail(format!("\"{name}\" must be a string.")),
        }
    };
    let boolean = |name: &str| -> Result<(), String> {
        match options.get(name) {
            None | Some(Value::Null) | Some(Value::Bool(_)) => Ok(()),
            Some(_) => fail(format!("\"{name}\" must be a boolean.")),
        }
    };
    for name in ["server", "prerender", "appShell", "outputMode", "ssr"] {
        if !is_falsy(options.get(name)) {
            return fail(format!("\"{name}\" is not supported by ngx build yet."));
        }
    }
    // `serviceWorker`: false, true (`ngsw-config.json`) or the path of the
    // configuration; the service worker is part of the output, not done here.
    match options.get("serviceWorker") {
        None | Some(Value::Null | Value::Bool(_) | Value::String(_)) => {}
        Some(_) => {
            return fail(
                "\"serviceWorker\" must be false, true or the path of the service worker configuration.",
            );
        }
    }
    match options.get("security") {
        None | Some(Value::Null) => {}
        Some(Value::Object(security)) => {
            keys(security, &["allowedHosts", "autoCsp"], "security")?;
            match security.get("autoCsp") {
                None | Some(Value::Null | Value::Bool(_)) => {}
                Some(Value::Object(auto_csp)) => {
                    keys(auto_csp, &["unsafeEval"], "security.autoCsp")?;
                    match auto_csp.get("unsafeEval") {
                        None | Some(Value::Null | Value::Bool(_)) => {}
                        Some(_) => {
                            return fail("\"security.autoCsp.unsafeEval\" must be a boolean.");
                        }
                    }
                }
                Some(_) => return fail("\"security.autoCsp\" must be a boolean or an object."),
            }
        }
        Some(_) => return fail("\"security\" must be an object."),
    }
    let Some(browser) = string("browser")? else {
        return fail("\"browser\" is required for the application output.");
    };
    if !browser.ends_with(".dart") {
        return fail(format!(
            "\"browser\" must be a Dart file, got \"{browser}\"."
        ));
    }
    if !Path::new(&join(root, &browser.replace('\\', "/"))).is_file() {
        return fail(format!(
            "the \"browser\" entry point \"{browser}\" does not exist."
        ));
    }
    let web = format!("{root}/web");
    let name = project_name(root)?;
    let mut base = format!("dist/{name}");
    let mut media = "media".to_string();
    match options.get("outputPath") {
        None | Some(Value::Null) => {}
        Some(Value::String(path)) => base = path.clone(),
        Some(Value::Object(path)) => {
            keys(path, &["base", "browser", "server", "media"], "outputPath")?;
            let Some(Value::String(b)) = path.get("base") else {
                return fail("\"outputPath.base\" is required and must be a string.");
            };
            base = b.clone();
            let directory = |name: &str, empty: bool| -> Result<String, String> {
                let value = path
                    .get(name)
                    .filter(|v| !v.is_null())
                    .cloned()
                    .unwrap_or(Value::String(name.into()));
                match value {
                    Value::String(v)
                        if (empty || !v.is_empty())
                            && v.bytes().all(|b| {
                                b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')
                            }) =>
                    {
                        Ok(v)
                    }
                    _ => fail(format!(
                        "\"outputPath.{name}\" must be a directory name (letters, digits, \"-\", \"_\" and \".\")."
                    )),
                }
            };
            directory("browser", true)?;
            directory("server", true)?;
            media = directory("media", false)?;
        }
        Some(_) => return fail("\"outputPath\" must be a string or an object."),
    }
    let output = join(root, &base.replace('\\', "/"));
    if within(&output, root) {
        return fail(
            "\"outputPath\" must not be the package root or one of its parent directories.",
        );
    }
    let hashing = string("outputHashing")?.unwrap_or_else(|| "none".into());
    if !matches!(hashing.as_str(), "none" | "all" | "media" | "bundles") {
        return fail(format!(
            "\"outputHashing\" must be none, all, media or bundles, got \"{hashing}\"."
        ));
    }
    let cross_origin = string("crossOrigin")?.unwrap_or_else(|| "none".into());
    if !matches!(
        cross_origin.as_str(),
        "none" | "anonymous" | "use-credentials"
    ) {
        return fail(format!(
            "\"crossOrigin\" must be none, anonymous or use-credentials, got \"{cross_origin}\"."
        ));
    }
    optimization(options.get("optimization"))?;
    source_map(options.get("sourceMap"))?;
    match options.get("index") {
        None | Some(Value::Null) | Some(Value::Bool(false)) | Some(Value::String(_)) => {}
        Some(Value::Object(index)) => {
            keys(index, &["input", "output", "preloadInitial"], "index")?;
            if !matches!(index.get("input"), Some(Value::String(s)) if !s.is_empty()) {
                return fail("\"index.input\" is required and must be a path.");
            }
            let output = match index.get("output") {
                None | Some(Value::Null) => "index.html".to_string(),
                Some(Value::String(s)) if !s.is_empty() => s.clone(),
                Some(_) => return fail("\"index.output\" must be a path."),
            };
            if !matches!(
                index.get("preloadInitial"),
                None | Some(Value::Null) | Some(Value::Bool(_))
            ) {
                return fail("\"index.preloadInitial\" must be a boolean.");
            }
            let relative = output.replace('\\', "/");
            let normalized = if relative.starts_with('/') {
                relative.clone()
            } else {
                normalize_relative(&relative)
            };
            if normalized.starts_with("../") || normalized == ".." || relative.starts_with('/') {
                return fail("\"index.output\" must be within the output path.");
            }
        }
        Some(_) => return fail("\"index\" must be a path, an object or false."),
    }
    if let Some(value) = options.get("assets").filter(|v| !v.is_null()) {
        assets(value, root, &web)?;
    }
    let compiler = string("compiler")?.unwrap_or_else(|| "dart2js".into());
    match compiler.as_str() {
        "dart2js" | "dart2wasm" => {}
        _ => {
            return fail(format!(
                "\"compiler\" must be dart2js or dart2wasm, got \"{compiler}\"."
            ));
        }
    }
    match options.get("compilerOptions") {
        None | Some(Value::Null) => {}
        Some(Value::Object(map)) => {
            keys(map, &["optimizationLevel"], "compilerOptions")?;
            match map.get("optimizationLevel") {
                None | Some(Value::Null) => {}
                Some(Value::Number(n)) if n.as_i64().is_some_and(|l| (0..=4).contains(&l)) => {}
                Some(_) => {
                    return fail(
                        "\"compilerOptions.optimizationLevel\" must be an integer from 0 to 4.",
                    );
                }
            }
        }
        Some(_) => return fail("\"compilerOptions\" must be an object."),
    }
    string("baseHref")?;
    let deploy_url = string("deployUrl")?;
    boolean("deleteOutputPath")?;
    boolean("subresourceIntegrity")?;
    boolean("extractLicenses")?;
    Ok(MediaUrls {
        deploy_url,
        directory: media,
        hashing: matches!(hashing.as_str(), "all" | "media"),
    })
}

/// What the command says after the generated code of an application: the
/// rest of `ngx build` is not done here.
pub(crate) const PUBLICATION_REFUSED: &str = "the application output (\"browser\" in ngx.json: compiling the application \
     with dart2js and writing its output path) is not done by this command: run ngx build of ngx_next for it; \
     the *.ngx.dart files are those of ngx build";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_are_checked_as_upstream() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let root = dir.path().to_string_lossy().replace('\\', "/");
        std::fs::write(dir.path().join("pubspec.yaml"), "name: 'app' # x\n").unwrap_or_default();
        std::fs::create_dir_all(dir.path().join("web")).unwrap_or_default();
        std::fs::write(dir.path().join("web").join("main.dart"), "").unwrap_or_default();
        let options = |json: &str| -> Map<String, Value> {
            serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"))
        };
        let urls =
            media_urls(&root, &options(r#"{"browser": "web/main.dart"}"#)).unwrap_or_default();
        assert_eq!(
            urls,
            MediaUrls {
                hashing: false,
                ..MediaUrls::default()
            }
        );
        let urls = media_urls(
            &root,
            &options(
                r#"{"browser": "web/main.dart", "outputHashing": "media", "deployUrl": "/cdn/",
                    "outputPath": {"base": "out", "media": "files"}}"#,
            ),
        )
        .unwrap_or_default();
        assert_eq!(
            urls,
            MediaUrls {
                deploy_url: Some("/cdn/".into()),
                directory: "files".into(),
                hashing: true
            }
        );
        let error = |json: &str| media_urls(&root, &options(json)).err().unwrap_or_default();
        assert_eq!(
            error(r#"{"browser": "web/none.dart"}"#),
            "ngx.json: the \"browser\" entry point \"web/none.dart\" does not exist."
        );
        assert_eq!(
            error(r#"{"browser": "web/main.dart", "outputPath": "."}"#),
            "ngx.json: \"outputPath\" must not be the package root or one of its parent directories."
        );
        assert_eq!(
            error(r#"{"browser": "web/main.dart", "outputHashing": "x"}"#),
            "ngx.json: \"outputHashing\" must be none, all, media or bundles, got \"x\"."
        );
        assert_eq!(
            error(r#"{"browser": "web/main.dart", "security": {"x": 1}}"#),
            "ngx.json: unknown option \"security.x\" (expected allowedHosts, autoCsp)."
        );
        assert_eq!(
            error(r#"{"browser": "web/main.dart", "serviceWorker": 1}"#),
            "ngx.json: \"serviceWorker\" must be false, true or the path of the service worker configuration."
        );
        assert_eq!(
            error(r#"{"browser": "web/main.dart", "security": {"autoCsp": {"unsafeEval": 1}}}"#),
            "ngx.json: \"security.autoCsp.unsafeEval\" must be a boolean."
        );
        assert_eq!(
            error(r#"{"browser": "web/main.dart", "security": {"autoCsp": "x"}}"#),
            "ngx.json: \"security.autoCsp\" must be a boolean or an object."
        );
        for accepted in [
            r#""serviceWorker": true, "localize": true"#,
            r#""serviceWorker": "ngsw.json", "security": {"autoCsp": {"unsafeEval": true}}"#,
            r#""compiler": "dart2wasm""#,
        ] {
            let json = format!(r#"{{"browser": "web/main.dart", {accepted}}}"#);
            assert!(media_urls(&root, &options(&json)).is_ok(), "{accepted}");
        }
        assert_eq!(
            project_name("/nowhere").err().unwrap_or_default(),
            "no pubspec.yaml in /nowhere."
        );
    }
}
