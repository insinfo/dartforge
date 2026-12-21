//! The options of `ngx.json`, with the configurations that the command line
//! names applied in order (`_loadOptions` of `lib/src/cli/project_config.dart`).

use std::path::Path;

use serde_json::{Map, Value, json};

/// The configurations that every project has, unless its `ngx.json` defines one
/// with the same name.
fn built_in(name: &str) -> Option<Value> {
    match name {
        "production" => {
            Some(json!({"optimization": true, "sourceMap": false, "outputHashing": "all"}))
        }
        "development" => {
            Some(json!({"optimization": false, "sourceMap": true, "extractLicenses": false}))
        }
        _ => None,
    }
}

/// Splits the values of `-c` (`-c production,local`, which may be repeated).
pub(crate) fn configurations<'a>(values: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let names = values.into_iter().flat_map(|v| v.split(','));
    names
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect()
}

/// The options of the package at `root`; empty without an `ngx.json`.
///
/// # Errors
///
/// Returns the message of the official compiler for a file or a configuration
/// that is not valid.
pub(crate) fn options(
    root: &Path,
    configurations: &[String],
) -> Result<Map<String, Value>, String> {
    let file = root.join("ngx.json");
    let mut json = Map::new();
    if file.is_file() {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let value: Value =
            serde_json::from_str(&text).map_err(|e| format!("ngx.json: invalid JSON: {e}"))?;
        let Value::Object(map) = value else {
            return Err("ngx.json: expected a JSON object.".to_string());
        };
        json = map;
    }
    let defined = json.remove("configurations");
    let defined = match defined {
        None | Some(Value::Null) => None,
        Some(Value::Object(map)) => Some(map),
        Some(_) => return Err("ngx.json: \"configurations\" must be an object.".to_string()),
    };
    for name in configurations {
        let configuration = defined
            .as_ref()
            .and_then(|d| d.get(name).filter(|v| !v.is_null()).cloned())
            .or_else(|| built_in(name));
        let Some(configuration) = configuration else {
            return Err(format!(
                "Unknown configuration \"{name}\" (not in ngx.json \"configurations\"; built in: \
                 production, development)."
            ));
        };
        let Value::Object(configuration) = configuration else {
            return Err(format!(
                "ngx.json: configuration \"{name}\" must be an object."
            ));
        };
        let serve = serve(&json)?.cloned();
        let override_serve = serve_of(&configuration)?.cloned();
        json.extend(configuration);
        if let Some(over) = override_serve {
            let mut merged = serve.unwrap_or_default();
            merged.extend(over);
            json.insert("serve".to_string(), Value::Object(merged));
        }
    }
    serve(&json)?;
    Ok(json)
}

fn serve(options: &Map<String, Value>) -> Result<Option<&Map<String, Value>>, String> {
    serve_of(options)
}

fn serve_of(options: &Map<String, Value>) -> Result<Option<&Map<String, Value>>, String> {
    match options.get("serve") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(map)) => Ok(Some(map)),
        Some(_) => Err("ngx.json: \"serve\" must be an object.".to_string()),
    }
}

/// How the styles are written: the style part of `normalizeOptimization` and
/// `normalizeSourceMaps` of the Angular CLI.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StyleOptions {
    pub minify: bool,
    /// `optimization.styles.removeSpecialComments`: the legal comments of the
    /// global style sheets are dropped.
    pub remove_special_comments: bool,
    pub source_map: bool,
    pub source_map_hidden: bool,
    pub source_map_vendor: bool,
    pub sources_content: bool,
}

impl StyleOptions {
    /// Whether the source maps of the styles of components are made.
    pub fn maps(&self) -> bool {
        self.source_map && !self.source_map_hidden
    }

    /// Whether every style sheet of a component goes through the processor.
    pub fn processes(&self) -> bool {
        self.minify || self.maps()
    }

    pub fn read(options: &Map<String, Value>) -> Result<Self, String> {
        let (minify, remove_special_comments) = optimization(options.get("optimization"))?;
        let mut styles = source_map(options.get("sourceMap"))?;
        styles.minify = minify;
        styles.remove_special_comments = remove_special_comments;
        Ok(styles)
    }
}

fn boolean(value: Option<&Value>, what: &str) -> Result<bool, String> {
    match value {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("ngx.json: \"{what}\" must be a boolean.")),
    }
}

fn keys(map: &Map<String, Value>, allowed: &[&str], what: &str) -> Result<(), String> {
    match map.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(key) => Err(format!(
            "ngx.json: unknown option \"{what}.{key}\" (expected {}).",
            allowed.join(", ")
        )),
        None => Ok(()),
    }
}

/// Whether the styles are minified, and whether the legal comments of the global
/// ones are dropped.
fn optimization(value: Option<&Value>) -> Result<(bool, bool), String> {
    let map = match value {
        None | Some(Value::Null) => return Ok((false, false)),
        Some(Value::Bool(b)) => return Ok((*b, *b)),
        Some(Value::Object(map)) => map,
        Some(_) => {
            return Err("ngx.json: \"optimization\" must be a boolean or an object.".to_string());
        }
    };
    keys(map, &["scripts", "styles", "fonts"], "optimization")?;
    match map.get("styles") {
        None | Some(Value::Null) => Ok((false, false)),
        Some(Value::Bool(b)) => Ok((*b, *b)),
        Some(Value::Object(styles)) => {
            keys(
                styles,
                &["minify", "inlineCritical", "removeSpecialComments"],
                "optimization.styles",
            )?;
            let minify = boolean(styles.get("minify"), "optimization.styles.minify")?;
            let remove = boolean(
                styles.get("removeSpecialComments"),
                "optimization.styles.removeSpecialComments",
            )?;
            boolean(
                styles.get("inlineCritical"),
                "optimization.styles.inlineCritical",
            )?;
            Ok((minify, remove))
        }
        Some(_) => {
            Err("ngx.json: \"optimization.styles\" must be a boolean or an object.".to_string())
        }
    }
}

fn source_map(value: Option<&Value>) -> Result<StyleOptions, String> {
    let map = match value {
        None | Some(Value::Null) => {
            return Ok(StyleOptions {
                sources_content: true,
                ..StyleOptions::default()
            });
        }
        Some(Value::Bool(b)) => {
            return Ok(StyleOptions {
                source_map: *b,
                sources_content: true,
                ..StyleOptions::default()
            });
        }
        Some(Value::Object(map)) => map,
        Some(_) => {
            return Err("ngx.json: \"sourceMap\" must be a boolean or an object.".to_string());
        }
    };
    keys(
        map,
        &["scripts", "styles", "hidden", "vendor", "sourcesContent"],
        "sourceMap",
    )?;
    let content = map.get("sourcesContent");
    Ok(StyleOptions {
        minify: false,
        remove_special_comments: false,
        source_map: boolean(map.get("styles"), "sourceMap.styles")?,
        source_map_hidden: boolean(map.get("hidden"), "sourceMap.hidden")?,
        source_map_vendor: boolean(map.get("vendor"), "sourceMap.vendor")?,
        // esbuild takes a missing one as true.
        sources_content: content.is_none_or(Value::is_null)
            || boolean(content, "sourceMap.sourcesContent")?,
    })
}

#[cfg(test)]
mod tests {
    use super::{StyleOptions, configurations, options};

    #[test]
    fn configurations_override_the_options_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(options(root, &[]).map(|o| o.is_empty()), Ok(true));
        let production = configurations(["production"]);
        let json = options(root, &production).unwrap();
        assert_eq!(StyleOptions::read(&json).map(|s| s.minify), Ok(true));
        std::fs::write(
            root.join("ngx.json"),
            r#"{"sourceMap": {"styles": true}, "configurations": {"local": {"optimization": false}},
                "serve": {"port": 1}}"#,
        )
        .unwrap();
        let names = configurations(["production, local", ""]);
        assert_eq!(names, ["production", "local"]);
        let json = options(root, &names).unwrap();
        let styles = StyleOptions::read(&json).unwrap();
        assert!(!styles.minify && !styles.source_map && styles.sources_content);
        let error = options(root, &configurations(["nope"])).unwrap_err();
        assert!(
            error.starts_with("Unknown configuration \"nope\""),
            "{error}"
        );
        for (text, message) in [
            ("[]", "expected a JSON object"),
            (
                r#"{"configurations": 1}"#,
                "\"configurations\" must be an object",
            ),
            (r#"{"optimization": 1}"#, "must be a boolean or an object"),
            (
                r#"{"optimization": {"styles": {"x": true}}}"#,
                "unknown option \"optimization.styles.x\"",
            ),
            (
                r#"{"sourceMap": {"styles": 1}}"#,
                "\"sourceMap.styles\" must be a boolean",
            ),
        ] {
            std::fs::write(root.join("ngx.json"), text).unwrap();
            let error = options(root, &[]).and_then(|json| StyleOptions::read(&json));
            assert!(error.unwrap_err().contains(message), "{text}");
        }
    }
}
