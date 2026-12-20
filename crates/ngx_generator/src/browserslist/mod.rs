//! The browsers of a project, which its styles are written for. The Angular CLI
//! asks browserslist for them, and the official compiler has a port of it: this is
//! that port (browserslist 4.29.6, Copyright 2014 Andrey Sitnik and other
//! contributors, MIT license; see `lib/src/third_party/browserslist` in ngx_next).

mod config;
mod data;
mod query;

use std::cell::RefCell;
use std::path::Path;
use std::time::SystemTime;

use serde_json::Value;

use self::config::{Config, strings};
use self::query::Browserslist;
use crate::css::{Engine, Targets, Version};

/// The browsers that Angular 22 supports.
const ANGULAR: &str = "baseline widely available on 2026-05-07";

/// The browsers of a package.
pub(crate) struct Browsers {
    pub targets: Targets,
    /// What the official compiler says about the configuration.
    pub warnings: Vec<String>,
}

/// The browsers of the package at `root`, a path without symbolic links: those of
/// the option of its `ngx.json`, those of its browserslist configuration, or those
/// that Angular supports.
pub(crate) fn load(root: &Path) -> Result<Browsers, String> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let now = now.map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let variable =
        |name: &str| std::env::var_os(name).map(|value| value.to_string_lossy().into_owned());
    find(root, option(root)?.as_deref(), now, &variable)
}

/// The option `browserslist` of `ngx.json`.
fn option(root: &Path) -> Result<Option<Vec<String>>, String> {
    // The errors of the file are reported by who reads the other options.
    let text = std::fs::read_to_string(root.join("ngx.json")).unwrap_or_default();
    if !text.contains("browserslist") && !text.contains('\\') {
        return Ok(None);
    }
    let json: Option<Value> = serde_json::from_str(&text).ok();
    let value = json.as_ref().and_then(|j| j.get("browserslist"));
    let Some(value) = value.filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let queries = strings(value);
    queries.map(Some).ok_or_else(|| {
        "ngx.json: \"browserslist\" must be a string or a list of strings".to_string()
    })
}

fn find(
    root: &Path,
    option: Option<&[String]>,
    now: i64,
    variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Browsers, String> {
    let config = Config {
        root,
        variable,
        warnings: RefCell::default(),
    };
    let queries = match option {
        Some(queries) => Some(queries.to_vec()),
        None => config.load()?,
    };
    let Some(queries) = queries else {
        return Ok(Browsers {
            targets: Targets::angular(),
            warnings: config.warnings.take(),
        });
    };
    let defaults = [ANGULAR.to_string()];
    let browserslist = Browserslist {
        config: &config,
        defaults: &defaults,
        now,
    };
    let in_option = |message: String| match option {
        Some(_) => format!("ngx.json: \"browserslist\": {message}"),
        None => message,
    };
    let browsers = browserslist.resolve(&queries).map_err(in_option)?;
    let supported = browserslist.resolve(&defaults).map_err(in_option)?;
    let with_modules = ["supports es6-module".to_string()];
    let with_modules = browserslist.resolve(&with_modules).map_err(in_option)?;
    let (kept, ignored): (Vec<&String>, Vec<&String>) =
        browsers.iter().partition(|b| with_modules.contains(b));
    let names = |list: &[&String]| {
        let list: Vec<&str> = list.iter().map(|b| b.as_str()).collect();
        list.join(", ")
    };
    if !ignored.is_empty() {
        config.warnings.borrow_mut().push(format!(
            "these browsers of the browserslist configuration are ignored, as they have no ES modules: {}.",
            names(&ignored)
        ));
    }
    let unsupported: Vec<&String> = kept
        .iter()
        .copied()
        .filter(|b| !supported.contains(b))
        .collect();
    if !unsupported.is_empty() {
        config.warnings.borrow_mut().push(format!(
            "these browsers of the browserslist configuration are not among those Angular 22 supports: {}.",
            names(&unsupported)
        ));
    }
    Ok(Browsers {
        targets: targets_of(&kept),
        warnings: config.warnings.take(),
    })
}

/// The oldest version of each engine. Browsers that esbuild does not know have no
/// effect.
fn targets_of(browsers: &[&String]) -> Targets {
    let mut oldest: Vec<(Engine, Version)> = Vec::new();
    for browser in browsers {
        let (name, version) = browser.split_once(' ').unwrap_or((browser, ""));
        let engine = match name {
            "chrome" => Engine::Chrome,
            "edge" => Engine::Edge,
            "firefox" => Engine::Firefox,
            "ie" => Engine::Ie,
            "ios_saf" => Engine::Ios,
            "opera" => Engine::Opera,
            "safari" => Engine::Safari,
            _ => continue,
        };
        // The CLI supposes that a Technology Preview has everything.
        let mut parts = version.split('-').next().unwrap_or("").split('.');
        let mut part = || parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        let version = if version == "TP" {
            (999, 0, 0)
        } else {
            (part(), part(), part())
        };
        match oldest.iter_mut().find(|(e, _)| *e == engine) {
            Some((_, v)) => *v = version.min(*v),
            None => oldest.push((engine, version)),
        }
    }
    Targets::new(oldest)
}

#[cfg(test)]
mod tests;
