//! The tests of the official port of browserslist, and what it answers to many
//! queries (`tests/browserslist/queries.json`).

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use super::config::Config;
use super::query::Browserslist;
use super::{ANGULAR, Browsers, find, option};
use crate::css::Targets;
use crate::paths::canonical;

/// 2026-12-01.
const NOW: i64 = 1_796_083_200;

type Variables<'a> = &'a [(&'a str, &'a str)];

fn variable<'a>(variables: Variables<'a>) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        let found = variables.iter().find(|(n, _)| *n == name);
        found.map(|(_, value)| value.to_string())
    }
}

#[test]
fn selects_what_browserslist_selects() {
    let cases = include_str!("../../tests/browserslist/queries.json");
    let cases: Vec<(Vec<String>, String)> = serde_json::from_str(cases).unwrap();
    assert!(cases.len() > 200);
    let environment = [("BROWSERSLIST", "chrome 119")];
    let config = Config {
        root: Path::new("/"),
        variable: &variable(&environment),
        warnings: RefCell::default(),
    };
    let browserslist = Browserslist {
        config: &config,
        defaults: &[ANGULAR.to_string()],
        now: NOW,
    };
    let mut wrong = Vec::new();
    for (queries, expected) in &cases {
        let actual = match browserslist.resolve(queries) {
            Ok(found) => {
                let mut out = String::new();
                let mut last = "";
                for browser in &found {
                    let (name, version) = browser.split_once(' ').unwrap();
                    if name != last {
                        out += if last.is_empty() { "" } else { ", " };
                        out += name;
                        last = name;
                    }
                    out += " ";
                    out += version;
                }
                out
            }
            Err(message) => format!("error: {message}"),
        };
        if actual != *expected {
            wrong.push(format!(
                "{queries:?}\n  expected {expected}\n  actual   {actual}"
            ));
        }
    }
    let count = wrong.len();
    assert!(wrong.is_empty(), "{count} different:\n{}", wrong.join("\n"));
}

struct Project {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Project {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path()).unwrap();
        Project { _dir: dir, root }
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.root.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn path(&self, name: &str) -> String {
        self.root.join(name).to_str().unwrap().to_string()
    }

    /// Calls `then` with the configuration seen from `directory`, where nothing is
    /// searched above the project.
    fn with<T>(
        &self,
        directory: &str,
        variables: Variables,
        then: impl FnOnce(&Config) -> T,
    ) -> (T, Vec<String>) {
        let root = self.path("");
        let mut all = variables.to_vec();
        all.push(("BROWSERSLIST_ROOT_PATH", &root));
        let config = Config {
            root: &self.root.join(directory),
            variable: &variable(&all),
            warnings: RefCell::default(),
        };
        let found = then(&config);
        (found, config.warnings.take())
    }

    fn load_with(&self, directory: &str, variables: Variables) -> Option<String> {
        let (found, _) = self.with(directory, variables, |config| config.load());
        found.unwrap().map(|queries| queries.join(" | "))
    }

    fn load(&self, directory: &str) -> Option<String> {
        self.load_with(directory, &[])
    }

    fn error(&self, directory: &str) -> String {
        self.with(directory, &[], |config| config.load())
            .0
            .unwrap_err()
    }

    fn select(&self, query: &str, variables: Variables) -> Result<String, String> {
        let select = |config: &Config| {
            let browserslist = Browserslist {
                config,
                defaults: &[ANGULAR.to_string()],
                now: NOW,
            };
            browserslist.resolve(&[query.to_string()])
        };
        let (found, _) = self.with("", variables, select);
        found.map(|browsers| browsers.join(", "))
    }

    /// The targets of the project, and the warnings.
    fn targets(&self, queries: Option<&[&str]>, variables: Variables) -> (String, Vec<String>) {
        let root = self.path("");
        let mut all = variables.to_vec();
        all.push(("BROWSERSLIST_ROOT_PATH", &root));
        let queries: Option<Vec<String>> =
            queries.map(|list| list.iter().map(|q| q.to_string()).collect());
        let found = find(&self.root, queries.as_deref(), NOW, &variable(&all));
        let Browsers { targets, warnings } = found.unwrap();
        (targets.to_string(), warnings)
    }
}

#[test]
fn the_syntax_of_the_configuration() {
    let project = Project::new();
    for (text, expected) in [
        ("ie 10\n> 1%", "ie 10 | > 1%"),
        ("ie 10, > 1%", "ie 10 | > 1%"),
        ("# support list\r\nie 10#bad\r\n> 1%", "ie 10 | > 1%"),
        ("ie 9\n\n [ production] \n \n  > 1%\n", "> 1%"),
        ("ie 9\n\n[test]\n> 1%\n", "ie 9"),
        ("[]\nie 9", "[] | ie 9"),
    ] {
        project.write("browserslist", text);
        assert_eq!(project.load("").as_deref(), Some(expected), "{text}");
    }
    project.write("browserslist", "[test]\nie 10\n[production test]\nie 11");
    let error = project.error("");
    assert!(error.contains("Duplicate section test"), "{error}");
}

#[test]
fn the_configuration_is_in_the_project_or_above_it() {
    let project = Project::new();
    project.write("a/b/c.css", "");
    assert_eq!(project.load("a/b"), None);
    project.write("browserslist", "# File for test\nie 11\nie 10");
    assert_eq!(project.load("a/b").as_deref(), Some("ie 11 | ie 10"));
    let only_below = project.path("a");
    let variables = [("BROWSERSLIST_ROOT_PATH", only_below.as_str())];
    assert_eq!(project.load_with("a/b", &variables), None);
    project.write("a/package.json", r#"{"browserslist": ["ie 9", "ie 10"]}"#);
    assert_eq!(project.load("a/b").as_deref(), Some("ie 9 | ie 10"));
    project.write("a/b/.browserslistrc", "ie 8");
    assert_eq!(project.load("a/b").as_deref(), Some("ie 8"));
    let found = project.load_with("a/b", &[("BROWSERSLIST", "ie 7")]);
    assert_eq!(found.as_deref(), Some("ie 7"));
    let file = project.path("browserslist");
    let found = project.load_with("a/b", &[("BROWSERSLIST_CONFIG", &file)]);
    assert_eq!(found.as_deref(), Some("ie 11 | ie 10"));
    let file = project.path("none");
    let variables = [("BROWSERSLIST_CONFIG", file.as_str())];
    let (found, _) = project.with("a/b", &variables, |config| config.load());
    assert!(found.unwrap_err().contains("Can't read"));
}

#[test]
fn the_configuration_of_an_environment() {
    let project = Project::new();
    let text =
        "ie 11\nie 10\n\n[development]\nff 50\nchrome 55\n\n[production staging]\nie 9\nopera 41\n";
    project.write("file/browserslist", text);
    assert_eq!(project.load("file").as_deref(), Some("ie 9 | opera 41"));
    let text = r#"{"browserslist": {"development": ["chrome 55", "firefox 50"], "production": "ie 9, opera 41"}}"#;
    project.write("package/package.json", text);
    assert_eq!(project.load("package").as_deref(), Some("ie 9, opera 41"));
    let cases: [(&str, Variables, Option<&str>); 6] = [
        ("file", &[("NODE_ENV", "staging")], Some("ie 9 | opera 41")),
        ("file", &[("NODE_ENV", "test")], Some("ie 11 | ie 10")),
        (
            "file",
            &[("NODE_ENV", "test"), ("BROWSERSLIST_ENV", "development")],
            Some("ff 50 | chrome 55"),
        ),
        ("file", &[("NODE_ENV", "")], Some("ie 9 | opera 41")),
        (
            "package",
            &[("NODE_ENV", "development")],
            Some("chrome 55 | firefox 50"),
        ),
        ("package", &[("NODE_ENV", "test")], None),
    ];
    for (directory, variables, expected) in cases {
        let found = project.load_with(directory, variables);
        assert_eq!(found.as_deref(), expected, "{variables:?}");
    }
}

#[test]
fn the_configuration_of_a_package() {
    let project = Project::new();
    for (text, expected) in [
        (r#"{"browserslist": "ie 9, ie 8"}"#, Some("ie 9, ie 8")),
        (r#"{"browserslist": "", "browserlist": "ie 9"}"#, None),
        (r#"{"browserslist": []}"#, Some("")),
        (r#"{"devDependencies": {"browserslist": "*"}}"#, None),
        ("{\"browserslist\": null}", None),
        ("[\"browserslist\"]", None),
    ] {
        project.write("package.json", text);
        assert_eq!(project.load("").as_deref(), expected, "{text}");
    }
    for wrong in ["{\"ie\": 10}", "[1]", "5"] {
        project.write("package.json", &format!("{{\"browserslist\": {wrong}}}"));
        let error = project.error("");
        assert!(error.contains("Browserslist config should"), "{error}");
    }
    project.write(
        "package.json",
        r#"{"browserlist": ["ie 9"], "devDependencies": {"browserslist": "*"}}"#,
    );
    let error = project.error("");
    assert!(
        error.contains("`browserlist` key instead of `browserslist`"),
        "{error}"
    );
    fs::remove_file(project.root.join("package.json")).unwrap();
    project.write("browserslist", "ie 11");
    project.write("broken/package.json", "{\n  \"browserslist\": [\n");
    let (found, warnings) = project.with("broken", &[], |config| config.load());
    assert_eq!(found, Ok(Some(vec!["ie 11".to_string()])));
    assert!(matches!(warnings.as_slice(), [only] if only.starts_with("Could not parse ")));
}

#[test]
fn a_configuration_with_a_typo_or_in_two_files() {
    let project = Project::new();
    for (typo, name) in [
        (".browserlistrc", ".browserslistrc"),
        ("browserlist", "browserslist"),
    ] {
        project.write(&format!("{name}.d/{typo}"), "ie 9");
        let error = project.error(&format!("{name}.d"));
        let expected = format!("`{typo}` instead of `{name}` in {}", project.path(name));
        assert!(error.contains(&format!("{expected}.d")), "{error}");
        project.write(&format!("{name}.d/{name}"), "ie 11");
        assert_eq!(project.load(&format!("{name}.d")).as_deref(), Some("ie 11"));
    }
    let package = "{\"browserslist\": \"ie 9\"}";
    for (files, expected) in [
        (
            [("browserslist", "ie 9"), ("package.json", package)],
            "contains both browserslist and package.json",
        ),
        (
            [(".browserslistrc", "ie 9"), ("package.json", package)],
            "contains both .browserslistrc and package.json",
        ),
        (
            [("browserslist", "ie 9"), (".browserslistrc", "ie 9")],
            "contains both .browserslistrc and browserslist",
        ),
    ] {
        let project = Project::new();
        for (name, text) in files {
            project.write(name, text);
        }
        let error = project.error("");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn the_configuration_and_the_statistics_in_a_query() {
    let project = Project::new();
    project.write("browserslist", "ie 11\n[development]\nff 50\nchrome 55");
    let select = |query| project.select(query, &[("BROWSERSLIST_ENV", "development")]);
    for query in [
        "browserslist config, not chrome >0",
        "browserslist  config, not chrome >0",
    ] {
        assert_eq!(select(query).as_deref(), Ok("firefox 50"));
    }
    project.write("browserslist", "browserslist config");
    let error = project.select("browserslist config", &[]).unwrap_err();
    assert!(error.contains("is in the configuration itself"), "{error}");
    let error = project.select("> 1% in my stats", &[]).unwrap_err();
    assert!(error.contains("statistics was not provided"), "{error}");
    let stats = r#"{"dataByBrowser": {
        "ie": {"8": 0.1, "9": 0.7, "10": 5.3, "11": 10.4},
        "chrome": {"34": 0.2, "35": 0.7, "36": 2.3, "37": 3.5, "999": null}
    }}"#;
    project.write("browserslist-stats.json", stats);
    for (query, expected) in [
        ("> 10% in my stats", "ie 11"),
        (">10% In My Stats", "ie 11"),
        (">= 5.3% in my stats", "ie 11, ie 10"),
        ("< 0.5% in my stats", "chrome 34, ie 8"),
        (
            "<= 2.3% in my stats",
            "chrome 36, chrome 35, chrome 34, ie 9, ie 8",
        ),
    ] {
        assert_eq!(project.select(query, &[]).as_deref(), Ok(expected));
    }
    for (query, expected) in [
        ("Cover 1% In My Stats", "ie 11"),
        (
            "cover 20% in my stats",
            "chrome 37, chrome 36, ie 11, ie 10",
        ),
        (
            "cover 30% in my stats",
            "chrome 37, chrome 36, chrome 35, chrome 34, ie 11, ie 10, ie 9, ie 8",
        ),
    ] {
        assert_eq!(project.select(query, &[]).as_deref(), Ok(expected));
    }
    project.write(
        "other.json",
        r#"{"ie": {"11": 10, "10": 0}, "and_chr": {"53": 30}}"#,
    );
    let file = project.path("other.json");
    let found = project.select("> 1% in my stats", &[("BROWSERSLIST_STATS", &file)]);
    assert_eq!(found.as_deref(), Ok("and_chr 159, ie 11"));
    let found = project.select("cover 90% in my stats", &[("BROWSERSLIST_STATS", &file)]);
    assert_eq!(found.as_deref(), Ok("and_chr 159, ie 11"));
    let file = project.path("no.json");
    let found = project.select("> 1% in my stats", &[("BROWSERSLIST_STATS", &file)]);
    assert!(found.unwrap_err().contains("Can't read"));
}

#[test]
fn the_oldest_version_of_each_browser_counts() {
    let project = Project::new();
    for (queries, expected) in [
        (&["chrome 120", "Safari 17.4"][..], "chrome120, safari17.4"),
        (
            &["ios_saf 17.6-17.7, ios_saf 18", "ff 125", "Firefox >=120"],
            "firefox120, ios17.6",
        ),
        (&[], ""),
        (&["safari TP"], "safari999"),
        // Browsers that esbuild does not know do not count.
        (&["samsung 24", "edge 119"], "edge119"),
    ] {
        assert_eq!(project.targets(Some(queries), &[]).0, expected);
    }
    let angular = (Targets::angular().to_string(), Vec::new());
    assert_eq!(angular.0, "chrome119, edge119, firefox119, ios17, safari17");
    assert_eq!(project.targets(None, &[]), angular);
    assert_eq!(project.targets(Some(&[ANGULAR]), &[]), angular);
    assert_eq!(
        project.targets(Some(&["defaults, chrome 121"]), &[]),
        angular
    );
    project.write(".browserslistrc", "chrome 120\n[staging]\nsafari 17.4\n");
    assert_eq!(project.targets(None, &[]).0, "chrome120");
    let staging = [("BROWSERSLIST_ENV", "staging")];
    assert_eq!(project.targets(None, &staging).0, "safari17.4");
    let edge = [("BROWSERSLIST", "edge 125")];
    assert_eq!(project.targets(None, &edge).0, "edge125");
    assert_eq!(project.targets(Some(&["safari 18.0"]), &[]).0, "safari18");
    let queries = ["ie 11, chrome 60, chrome 100-101, chrome 120"];
    let (targets, warnings) = project.targets(Some(&queries), &[]);
    assert_eq!(targets, "chrome100");
    let expected = [
        "are ignored, as they have no ES modules: chrome 60, ie 11.",
        "are not among those Angular 22 supports: chrome 101, chrome 100.",
    ];
    assert_eq!(warnings.len(), expected.len());
    for (warning, expected) in warnings.iter().zip(expected) {
        assert!(warning.ends_with(expected), "{warning}");
    }
}

#[test]
fn the_option_of_the_project() {
    let project = Project::new();
    // What `ngx.json` has; an invalid file is reported by who reads it.
    let read = |root: &std::path::Path| crate::project::options(root, &[]).unwrap_or_default();
    let option = |root: &std::path::Path| option(&read(root));
    assert_eq!(option(&project.root), Ok(None));
    for (text, expected) in [
        (
            "{\"browserslist\": \"chrome 120\"}",
            Some(&["chrome 120"][..]),
        ),
        (
            "{\"browsers\\u006cist\": [\"a\", \"b\"]}",
            Some(&["a", "b"]),
        ),
        ("{\"browserslist\": []}", Some(&[])),
        ("{\"browserslist\": null}", None),
        ("{\"browserslist\": ", None),
    ] {
        project.write("ngx.json", text);
        let expected = expected.map(|list| list.iter().map(|q| q.to_string()).collect());
        assert_eq!(option(&project.root), Ok(expected), "{text}");
    }
    for value in ["5", "[1]", "{}"] {
        project.write("ngx.json", &format!("{{\"browserslist\": {value}}}"));
        assert!(option(&project.root).is_err());
    }
    // An error in the option says where it is.
    let wrong = ["netscape 4".to_string()];
    let error = find(&project.root, Some(&wrong), NOW, &|_| None);
    let error = error.err().unwrap();
    assert!(
        error.starts_with("ngx.json: \"browserslist\": Unknown browser"),
        "{error}"
    );
}

#[test]
fn equal_usages_in_my_stats_are_covered_in_the_order_of_the_file() {
    let project = Project::new();
    let stats = r#"{"firefox": {"50": 0.5}, "ie": {"10": 2, "9": 0.5, "11": 0.5, "10": 3},
        "chrome": {"40": 0.5, "41": null, "38": -1}}"#;
    project.write("browserslist-stats.json", stats);
    for (query, expected) in [
        // The integer 3 of `ie 10` stays in the first place of the key.
        ("cover 3% in my stats", "ie 10"),
        ("cover 3.5% in my stats", "firefox 50, ie 10"),
        ("cover 4% in my stats", "firefox 50, ie 10, ie 9"),
        ("cover 4.5% in my stats", "firefox 50, ie 11, ie 10, ie 9"),
        // A null counts as 0 and stops before the negative usages.
        (
            "cover 99% in my stats",
            "chrome 40, firefox 50, ie 11, ie 10, ie 9",
        ),
    ] {
        assert_eq!(
            project.select(query, &[]).as_deref(),
            Ok(expected),
            "{query}"
        );
    }
    project.write(
        "browserslist-stats.json",
        r#"{"ie": {"11": 9007199254740993}}"#,
    );
    let error = project.select("cover 1% in my stats", &[]).unwrap_err();
    assert!(error.contains("beyond 2^53"), "{error}");
    let stats = r#"{"ie": {"11": 4503599627370496, "10": 4503599627370496}}"#;
    project.write("browserslist-stats.json", stats);
    let error = project.select("cover 5000000000000000% in my stats", &[]);
    let error = error.unwrap_err();
    assert!(error.contains("2^53 or more"), "{error}");
    project.write("browserslist-stats.json", r#"{"ie": {"11": "1"}}"#);
    let error = project.select("cover 1% in my stats", &[]).unwrap_err();
    assert!(error.contains("Can't read"), "{error}");
}
