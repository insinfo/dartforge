//! Finds the browserslist configuration of a project, which the official
//! compiler reads to know the browsers of the styles. Only its default browsers
//! are supported here, so a project with a configuration is refused.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::paths;

const KEY: &str = "\"browserslist\"";
/// The misspelling that browserslist reports.
const MISSPELLED_KEY: &str = "\"browserlist\"";

/// What selects the browsers of the package at `root`. `None` when nothing does.
fn source(root: &Path, variable: impl Fn(&str) -> Option<OsString>) -> Option<String> {
    let variable = |name: &str| variable(name).filter(|value| !value.is_empty());
    for name in ["BROWSERSLIST", "BROWSERSLIST_CONFIG"] {
        if variable(name).is_some() {
            return Some(format!("the environment variable {name}"));
        }
    }
    let last = variable("BROWSERSLIST_ROOT_PATH").map(PathBuf::from);
    let last = last.and_then(|path| std::path::absolute(path).ok());
    let last = last.map(|path| paths::canonical(&path).unwrap_or(path));
    let is_searched = |d: &&Path| last.as_ref().is_none_or(|last| d.starts_with(last));
    let file = root
        .ancestors()
        .take_while(is_searched)
        .find_map(in_directory)?;
    Some(file.display().to_string())
}

/// The configuration in `directory`, or a file that browserslist rejects.
fn in_directory(directory: &Path) -> Option<PathBuf> {
    let names = [
        "browserslist",
        ".browserslistrc",
        "browserlist",
        ".browserlistrc",
    ];
    let files = names.iter().map(|name| directory.join(name));
    if let Some(file) = files.into_iter().find(|file| file.is_file()) {
        return Some(file);
    }
    let package = directory.join("package.json");
    let has_key = match std::fs::read(&package) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            text.contains(KEY) || text.contains(MISSPELLED_KEY)
        }
        // The official compiler warns about a file that it cannot read.
        Err(e) => {
            !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) && package.is_file()
        }
    };
    has_key.then_some(package)
}

/// Checks that the package at `root` is for the default browsers. `options` are
/// those of its `ngx.json`.
pub(crate) fn check(root: &Path, options: Option<&Value>) -> Result<(), String> {
    let option = options.and_then(|o| o.get("browserslist"));
    let found = if option.is_some_and(|o| !o.is_null()) {
        "the option \"browserslist\" of ngx.json".to_string()
    } else {
        match source(root, |name| std::env::var_os(name)) {
            Some(found) => found,
            None => return Ok(()),
        }
    };
    Err(format!(
        "a browserslist configuration is not supported yet: {found}. Use `ngx build`, which reads it"
    ))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::source;
    use crate::paths::canonical;

    #[test]
    fn finds_what_the_official_compiler_reads() {
        let dir = tempfile::tempdir().unwrap();
        let top = canonical(dir.path()).unwrap();
        let root = top.join("a/app");
        fs::create_dir_all(&root).unwrap();
        let find = || source(&root, |_| None);
        assert_eq!(find(), None);
        // A directory and a package without the key are not configurations.
        fs::create_dir(root.join("browserslist")).unwrap();
        fs::write(root.join("package.json"), "{\"name\": \"a\"}").unwrap();
        assert_eq!(find(), None);
        let files = [
            ("a/app/.browserslistrc", "last 1 chrome version"),
            ("a/.browserlistrc", ""),
            ("a/browserslist", ""),
            ("package.json", "{\"browserslist\": []}"),
            ("a/package.json", "{\"browserlist\": "),
        ];
        for (name, text) in files {
            let file = top.join(name);
            fs::write(&file, text).unwrap();
            assert_eq!(find(), Some(file.display().to_string()));
            let only_below = |name: &str| {
                (name == "BROWSERSLIST_ROOT_PATH").then(|| root.clone().into_os_string())
            };
            let is_own = file.parent() == Some(&root);
            assert_eq!(source(&root, only_below).is_some(), is_own, "{name}");
            fs::remove_file(file).unwrap();
        }
        for name in ["BROWSERSLIST", "BROWSERSLIST_CONFIG"] {
            let set = |value: &'static str| move |n: &str| (n == name).then(|| value.into());
            assert_eq!(source(&root, set("")), None);
            assert!(source(&root, set("chrome 100")).is_some_and(|s| s.ends_with(name)));
        }
        // Nothing is searched above a root that is somewhere else.
        fs::write(root.join("browserlist"), "").unwrap();
        let elsewhere = |n: &str| {
            (n == "BROWSERSLIST_ROOT_PATH").then(|| PathBuf::from("/elsewhere").into_os_string())
        };
        assert_eq!(source(&root, elsewhere), None);
    }
}
