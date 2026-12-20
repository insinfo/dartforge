//! The search and the syntax of the configuration of browserslist (`node.js` of
//! browserslist 4.29.6).

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::paths;

const FORMAT: &str =
    "Browserslist config should be a string or an array of strings with browser queries";

/// The queries of a configuration, by environment. `defaults` is for the others.
type Sections = Vec<(String, Vec<String>)>;

/// Finds the configuration of a project: `.browserslistrc`, `browserslist` or the
/// `browserslist` key of `package.json`, in its directory or in the closest parent
/// that has one.
pub(super) struct Config<'a> {
    /// The directory of the project, without symbolic links.
    pub root: &'a Path,
    /// The variables of the environment.
    pub variable: &'a dyn Fn(&str) -> Option<String>,
    pub warnings: RefCell<Vec<String>>,
}

impl Config<'_> {
    fn variable(&self, name: &str) -> Option<String> {
        (self.variable)(name).filter(|value| !value.is_empty())
    }

    fn warn(&self, message: String) {
        self.warnings.borrow_mut().push(message);
    }

    /// The queries for the project. `None` when there are none.
    pub fn load(&self) -> Result<Option<Vec<String>>, String> {
        if let Some(queries) = self.variable("BROWSERSLIST") {
            return Ok(Some(vec![queries]));
        }
        let file = match self.variable("BROWSERSLIST_CONFIG") {
            Some(file) => Some(PathBuf::from(file)),
            None => self.find()?,
        };
        let Some(sections) = file.map(|f| read(&f)).transpose()?.flatten() else {
            return Ok(None);
        };
        let environment = self
            .variable("BROWSERSLIST_ENV")
            .or_else(|| self.variable("NODE_ENV"))
            .unwrap_or_else(|| "production".to_string());
        let section = |name: &str| sections.iter().rfind(|(n, _)| n == name);
        let queries = section(&environment).or_else(|| section("defaults"));
        let queries = queries.map(|(_, queries)| queries.clone());
        // An empty text is no configuration, but an empty list is one.
        Ok(queries.filter(|q| !matches!(q.as_slice(), [only] if only.is_empty())))
    }

    fn find(&self) -> Result<Option<PathBuf>, String> {
        self.each_parent(|directory| {
            let config = directory.join("browserslist");
            let rc = directory.join(".browserslistrc");
            let package = directory.join("package.json");
            let mut has_package = false;
            if package.is_file() {
                match read_package(&package) {
                    Ok(sections) => has_package = sections.is_some(),
                    Err(Failure::Configuration(message)) => return Err(message),
                    Err(Failure::Syntax) => {
                        self.warn(format!(
                            "Could not parse {}. Ignoring it.",
                            package.display()
                        ));
                    }
                    Err(Failure::File) => {
                        self.warn(format!(
                            "Could not read {}. Ignoring it.",
                            package.display()
                        ));
                    }
                }
            }
            let (has_config, has_rc) = (exists(&config)?, exists(&rc)?);
            let both = |a: &str, b: &str| {
                Err(format!("{} contains both {a} and {b}", directory.display()))
            };
            match (has_config, has_rc, has_package) {
                (true, _, true) => both("browserslist", "package.json with browsers"),
                (_, true, true) => both(".browserslistrc", "package.json with browsers"),
                (true, true, _) => both(".browserslistrc", "browserslist"),
                (true, ..) => Ok(Some(config)),
                (_, true, _) => Ok(Some(rc)),
                _ => Ok(has_package.then_some(package)),
            }
        })
    }

    fn each_parent(
        &self,
        mut find: impl FnMut(&Path) -> Result<Option<PathBuf>, String>,
    ) -> Result<Option<PathBuf>, String> {
        let last = self.variable("BROWSERSLIST_ROOT_PATH");
        let last = last.and_then(|path| std::path::absolute(path).ok());
        let last = last.map(|path| paths::canonical(&path).unwrap_or(path));
        let directories = self.root.ancestors();
        for directory in
            directories.take_while(|d| last.as_ref().is_none_or(|last| d.starts_with(last)))
        {
            if let Some(file) = find(directory)? {
                return Ok(Some(file));
            }
        }
        Ok(None)
    }

    /// The usage statistics of the project, by browser and version. `versions` gives
    /// those of a browser.
    pub fn stats(
        &self,
        versions: impl Fn(&str) -> Option<&'static [&'static str]>,
    ) -> Result<Option<Vec<(String, f64)>>, String> {
        let file = match self.variable("BROWSERSLIST_STATS") {
            Some(file) => Some(PathBuf::from(file)),
            None => self.each_parent(|directory| {
                let file = directory.join("browserslist-stats.json");
                Ok(file.is_file().then_some(file))
            })?,
        };
        let Some(file) = file else {
            return Ok(None);
        };
        let parsed = || -> Option<Vec<(String, f64)>> {
            let json: Value = serde_json::from_str(&std::fs::read_to_string(&file).ok()?).ok()?;
            let by_browser = json.get("dataByBrowser").filter(|v| !v.is_null());
            let mut out = Vec::new();
            for (name, usage) in by_browser.unwrap_or(&json).as_object()? {
                let usage = usage.as_object()?;
                let only = match versions(name) {
                    Some([only]) if usage.len() == 1 => Some(*only),
                    _ => None,
                };
                for (version, usage) in usage {
                    let version = only.unwrap_or(version);
                    match usage {
                        Value::Null => {}
                        usage => out.push((format!("{name} {version}"), usage.as_f64()?)),
                    }
                }
            }
            Some(out)
        };
        let stats = parsed().ok_or_else(|| format!("Can't read {}", file.display()))?;
        Ok(Some(stats))
    }
}

/// Whether `file` is there. A misspelled one instead is an error.
fn exists(file: &Path) -> Result<bool, String> {
    if file.is_file() {
        return Ok(true);
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let typo = name.replacen("browserslist", "browserlist", 1);
    let directory = file.parent().unwrap_or(file);
    if directory.join(&typo).is_file() {
        return Err(format!(
            "`{typo}` instead of `{name}` in {}",
            directory.display()
        ));
    }
    Ok(false)
}

/// Why a `package.json` has no configuration.
enum Failure {
    Configuration(String),
    Syntax,
    File,
}

fn read(file: &Path) -> Result<Option<Sections>, String> {
    let unreadable = || format!("Can't read {} config", file.display());
    if file.file_name().is_some_and(|name| name == "package.json") {
        return read_package(file).map_err(|failure| match failure {
            Failure::Configuration(message) => message,
            Failure::Syntax | Failure::File => unreadable(),
        });
    }
    let text = std::fs::read_to_string(file).map_err(|_| unreadable())?;
    parse(&text).map(Some)
}

fn read_package(file: &Path) -> Result<Option<Sections>, Failure> {
    let text = std::fs::read_to_string(file).map_err(|_| Failure::File)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    if !text.contains("\"browserslist\"") && !text.contains("\"browserlist\"") {
        return Ok(None);
    }
    let json: Value = serde_json::from_str(text).map_err(|_| Failure::Syntax)?;
    let Some(json) = json.as_object() else {
        return Ok(None);
    };
    let get = |key: &str| json.get(key).filter(|v| !v.is_null());
    let Some(value) = get("browserslist") else {
        if get("browserlist").is_some() {
            return Err(Failure::Configuration(format!(
                "`browserlist` key instead of `browserslist` in {}",
                file.display()
            )));
        }
        return Ok(None);
    };
    let queries =
        |value: &Value| strings(value).ok_or_else(|| Failure::Configuration(FORMAT.to_string()));
    let Some(sections) = value.as_object() else {
        return Ok(Some(vec![("defaults".to_string(), queries(value)?)]));
    };
    let sections = sections
        .iter()
        .map(|(name, value)| Ok((name.clone(), queries(value)?)));
    sections.collect::<Result<_, _>>().map(Some)
}

/// A text, or a list of texts.
pub(super) fn strings(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::String(text) => Some(vec![text.clone()]),
        Value::Array(list) => list
            .iter()
            .map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => None,
    }
}

/// Reads a `.browserslistrc`: a query in each line, `#` comments, and sections for
/// environments, as `[production staging]`.
fn parse(text: &str) -> Result<Sections, String> {
    let mut out: Sections = vec![("defaults".to_string(), Vec::new())];
    let mut current = vec![0];
    for line in text.split('\n') {
        let line = line.split('#').next().unwrap_or("");
        for part in line.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let section = part.strip_prefix('[').and_then(|p| p.strip_suffix(']'));
            let Some(section) = section.filter(|s| !s.is_empty()) else {
                for i in &current {
                    out[*i].1.push(part.to_string());
                }
                continue;
            };
            current.clear();
            for name in section.trim().split(' ') {
                if out.iter().any(|(n, _)| n == name) {
                    return Err(format!("Duplicate section {name} in Browserslist config"));
                }
                current.push(out.len());
                out.push((name.to_string(), Vec::new()));
            }
        }
    }
    Ok(out)
}
