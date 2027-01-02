//! The text of a `package_config.json`, read with the rules of `package:package_config`
//! (`parsePackageConfigJson`, `SimplePackage.validate`, `TriePackageTree.add` and
//! `parseLanguageVersion`), which the official tools read it with.
use crate::config::PackageInfo;
use dartforge_frontend::LanguageVersion;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use url::Url;

/// What the file declares.
pub(crate) struct PackageList {
    /// `configVersion`, 0 to 2.
    pub version: u8,
    /// The entries that can be used, by the address of their roots.
    pub packages: Vec<PackageInfo>,
    /// What is wrong in the entries.
    pub errors: Vec<String>,
}

/// Reads `text`, the file in the folder `base`.
///
/// # Errors
/// Why the file has no list of packages.
pub(crate) fn read(text: &str, base: &Url) -> Result<PackageList, String> {
    let json = crate::config::package_config_json(text).map_err(|e| e.to_string())?;
    let file = json.as_object().ok_or("value is not a JSON object")?;
    let version = file
        .get("configVersion")
        .ok_or("Missing configVersion entry")?;
    if !version.is_i64() && !version.is_u64() {
        return Err("configVersion is not a JSON int".to_string());
    }
    let version = match version.as_u64() {
        Some(0) => 0,
        Some(1) => 1,
        Some(2) => 2,
        _ => return Err(format!("configVersion {version} must be 2")),
    };
    let entries = file
        .get("packages")
        .ok_or("Missing packages list")?
        .as_array()
        .ok_or("packages is not a JSON array")?;
    let mut errors = Vec::new();
    let mut packages = Vec::with_capacity(entries.len());
    for entry in entries {
        packages.extend(package(entry, base, &mut errors)?);
    }
    Ok(PackageList {
        version,
        packages: without_conflicts(packages, &mut errors),
        errors,
    })
}

/// One entry of the list, or `None` when nothing of it can be used.
///
/// # Errors
/// An address that is no URI: the official reader stops at it.
fn package(
    entry: &Value,
    base: &Url,
    errors: &mut Vec<String>,
) -> Result<Option<PackageInfo>, String> {
    let Some(entry) = entry.as_object() else {
        errors.push("package entry is not a JSON object".to_string());
        return Ok(None);
    };
    let name = entry.get("name").and_then(Value::as_str);
    let mut string = |key: &str| {
        let value = entry.get(key)?;
        if value.as_str().is_none() {
            let of = name.map_or(String::new(), |n| format!(" of package {n}"));
            errors.push(format!("{key}{of} is not a JSON string"));
        }
        value.as_str()
    };
    string("name");
    let root = string("rootUri");
    let public = string("packageUri");
    let version = string("languageVersion");
    for key in ["name", "rootUri"] {
        if !entry.contains_key(key) {
            errors.push(format!("Missing {key} entry"));
        }
    }
    let (Some(name), Some(root)) = (name, root) else {
        return Ok(None);
    };
    let language_version = version.and_then(|text| {
        let read = language_version(text);
        if let Err(e) = &read {
            errors.push(format!("In package {name}: {e}: '{text}'"));
        }
        read.ok()
    });
    let language_version_text = entry.get("languageVersion").map(|value| {
        let text = value.as_str().map(str::to_string);
        text.unwrap_or_else(|| value.to_string())
    });
    let root_uri = resolve(base, root, name)?;
    let package_uri = match public {
        Some(public) => resolve(&root_uri, public, name)?,
        None => root_uri.clone(),
    };
    if !is_package_name(name) {
        errors.push(format!("Not a valid package name: '{name}'"));
        return Ok(None);
    }
    if root_uri.scheme() == "package" {
        errors.push(format!("In package {name}: Must not be a package URI"));
        return Ok(None);
    }
    let root_uri = without_tail(root_uri, name, errors);
    let mut package_uri = without_tail(package_uri, name, errors);
    if !package_uri.as_str().starts_with(root_uri.as_str()) {
        errors.push(format!(
            "In package {name}: The package URI root is not below the package root"
        ));
        package_uri = root_uri.clone();
    }
    Ok(Some(PackageInfo {
        name: name.to_string(),
        root_uri,
        package_uri,
        language_version,
        language_version_text,
    }))
}

/// `text` from `base`, as a directory: pub writes `rootUri` without the `/` at the end
/// (`.../collection-1.19.1`).
///
/// # Errors
/// `text` is no URI.
pub(crate) fn resolve(base: &Url, text: &str, name: &str) -> Result<Url, String> {
    let error = |e: &str| format!("In package {name}: {e}: '{text}'");
    // A `:` before any `/`, `?` and `#` ends a scheme. `Url` takes a text that is no
    // scheme there for a path.
    if crate::load::has_scheme(text) {
        let scheme = text.split(':').next().unwrap_or("").as_bytes();
        let plain = |c: &u8| c.is_ascii_alphanumeric() || b"+-.".contains(c);
        if !scheme.first().is_some_and(u8::is_ascii_alphabetic) || !scheme.iter().all(plain) {
            return Err(error("Invalid scheme"));
        }
    }
    // `file:dep` is `file:///dep`: for `Url` it would start at `base`.
    let from_root = match text.split_once(':') {
        Some((scheme, path)) if scheme.eq_ignore_ascii_case("file") && !path.starts_with('/') => {
            Some(format!("file:/{path}"))
        }
        _ => None,
    };
    let text = from_root.as_deref().unwrap_or(text);
    // `Url` drops spaces and control characters at the ends, and some inside.
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if c <= ' ' {
            escaped.push_str(&format!("%{:02X}", u32::from(c)));
        } else {
            escaped.push(c);
        }
    }
    let mut uri = base
        .join(&crate::address::plain_escapes(&escaped))
        .map_err(|e| error(&e.to_string()))?;
    if !uri.path().ends_with('/') {
        let path = format!("{}/", uri.path());
        uri.set_path(&path);
    }
    Ok(uri)
}

/// `uri`, which is an error with a query or a fragment, without them.
fn without_tail(mut uri: Url, name: &str, errors: &mut Vec<String>) -> Url {
    if uri.query().is_some() || uri.fragment().is_some() {
        errors.push(format!(
            "In package {name}: Not an absolute URI with no query or fragment: '{uri}'"
        ));
        uri.set_query(None);
        uri.set_fragment(None);
    }
    uri
}

/// `checkPackageName`: the characters that a segment of a path has without escapes, and
/// one at least that is not a dot.
fn is_package_name(name: &str) -> bool {
    let plain = |c: u8| c.is_ascii_alphanumeric() || b"!$&'()*+,-.;=@_~".contains(&c);
    name.bytes().all(plain) && name.bytes().any(|c| c != b'.')
}

/// `parseLanguageVersion`: two numerals of up to 31 bits, without a sign, spaces or zeros
/// in front, with a dot between them. What a [`LanguageVersion`] does not hold is the
/// highest number that it does.
fn language_version(text: &str) -> Result<LanguageVersion, &'static str> {
    let numeral = |text: &str| {
        if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) {
            return Err("Not a language version 'x.y'");
        }
        if text.len() > 1 && text.starts_with('0') {
            return Err("Leading zero not allowed");
        }
        match text.parse::<u32>() {
            Ok(n) if n <= 0x7FFF_FFFF => Ok(u16::try_from(n).unwrap_or(u16::MAX)),
            _ => Err("Number too large"),
        }
    };
    let (major, minor) = text.split_once('.').ok_or("Missing '.'")?;
    Ok(LanguageVersion::new(numeral(major)?, numeral(minor)?))
}

/// `packages` by the address of their roots, without those that `TriePackageTree` refuses:
/// a name or a root that another one has, and one between the root and the public
/// directory of another.
fn without_conflicts(mut packages: Vec<PackageInfo>, errors: &mut Vec<String>) -> Vec<PackageInfo> {
    packages.sort_by(|a, b| a.root_uri.as_str().cmp(b.root_uri.as_str()));
    let mut names: HashSet<String> = HashSet::new();
    let mut kept: Vec<PackageInfo> = Vec::with_capacity(packages.len());
    // The places in `kept`, by the scheme and the path of the root, which ends in `/`.
    let mut roots: HashMap<(String, String), usize> = HashMap::new();
    for p in packages {
        if !names.insert(p.name.clone()) {
            errors.push(format!("Duplicate package name '{}'", p.name));
            continue;
        }
        let scheme = p.root_uri.scheme().to_string();
        let path = p.root_uri.path();
        let conflict = path.match_indices('/').find_map(|(end, _)| {
            let above = (scheme.clone(), path[..=end].to_string());
            let other = &kept[*roots.get(&above)?];
            if end + 1 == path.len() {
                return Some(format!(
                    "Packages {} and {} have the same root directory: {}",
                    p.name, other.name, p.root_uri
                ));
            }
            let between = other.package_uri.as_str().starts_with(p.root_uri.as_str());
            between.then(|| {
                format!(
                    "Package {} is inside the root of package {1}, and the package root of {1} is inside the root of {0}",
                    p.name, other.name
                )
            })
        });
        if let Some(conflict) = conflict {
            errors.push(conflict);
            continue;
        }
        roots.insert((scheme, path.to_string()), kept.len());
        kept.push(p);
    }
    kept
}
