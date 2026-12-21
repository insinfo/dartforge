//! The global style sheets of `web/`, as `ngx build` writes them
//! (`lib/src/cli/global_styles.dart` of ngx_next).
//!
//! Every `.scss`, `.sass` and `.less` file of `web/` whose name does not start
//! with `_` is compiled to the `.css` file next to it, which starts with
//! [`GENERATED_CSS_MARKER`]. With source maps (`sourceMap.styles`), the map is a
//! file next to it (`styles.css.map`), named by a comment at the end of the CSS
//! unless `sourceMap.hidden`. A generated CSS file whose style sheet is gone is
//! deleted, and so is the map of a generated CSS file that the build did not
//! write.
//!
//! [`crate::incremental`] treats each global style sheet as a source whose files
//! are its CSS and its map. `ngx serve` compiles them itself:
//! [`crate::incremental::Options::global_styles`] turns them off, as
//! `globalStyles: false` of the `BuildOptions` of ngx_next.

use std::io;
use std::path::{Path, PathBuf};

use crate::codegen::style_resources::Media;
use crate::codegen::{read_resource, record_resource, styles};
use crate::diagnostics::Problem;
use crate::emit::{Compiler, Outcome};
use crate::fingerprint::{self, FileState};

/// The first line of the CSS files that ngx writes from Sass and Less.
pub(crate) const GENERATED_CSS_MARKER: &str = "/* GENERATED CODE - DO NOT MODIFY BY HAND.";

/// The extensions of the languages that are compiled to CSS, in the order in
/// which they win the same `.css` file.
const EXTENSIONS: [&str; 3] = [".scss", ".sass", ".less"];

fn name_of(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("")
}

/// Whether the file at `path` is a global style sheet: a Sass or Less file (with
/// the extension in lower case) whose name does not start with `_`.
pub(crate) fn is_global_stylesheet(path: &Path) -> bool {
    let name = name_of(path);
    EXTENSIONS.iter().any(|e| name.ends_with(e)) && !name.starts_with('_')
}

/// The extension of a global style sheet, by its rank in [`EXTENSIONS`].
fn precedence(path: &Path) -> usize {
    let name = name_of(path);
    EXTENSIONS
        .iter()
        .position(|e| name.ends_with(e))
        .unwrap_or(EXTENSIONS.len())
}

/// The `.css` file compiled from the style sheet at `source`: its name up to the
/// last `.`, then `.css`.
pub(crate) fn css_path(source: &Path) -> PathBuf {
    let name = name_of(source);
    let stem = name.rfind('.').map_or(name, |dot| &name[..dot]);
    source.with_file_name(format!("{stem}.css"))
}

/// The source map file of the generated CSS file at `css`.
pub(crate) fn map_path(css: &Path) -> PathBuf {
    let mut name = css.file_name().unwrap_or_default().to_os_string();
    name.push(".map");
    css.with_file_name(name)
}

/// What a listing of `web/` found.
#[derive(Default)]
pub(crate) struct Listing {
    /// The global style sheets, by path.
    pub sources: Vec<PathBuf>,
    /// The directories that were listed, with their state then.
    pub directories: Vec<(PathBuf, FileState)>,
    /// The generated CSS files whose style sheet is gone, and every `.css.map`
    /// file whose CSS file was generated: those that the build does not write
    /// are deleted.
    pub stale: Vec<PathBuf>,
}

/// Lists `web/` of the package at `root` without following links, as
/// `globalStylesheets` and `deleteStaleGeneratedCss` of ngx_next.
///
/// # Errors
///
/// Returns the error of a directory that cannot be listed.
pub(crate) fn list(root: &Path) -> io::Result<Listing> {
    fn walk(dir: &Path, found: &mut Listing) -> io::Result<()> {
        let state = FileState::listing(dir);
        found.directories.push((dir.to_path_buf(), state));
        if !dir.is_dir() {
            return Ok(());
        }
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let (path, ty) = (e.path(), e.file_type()?);
            if ty.is_dir() {
                walk(&path, found)?;
            } else if !ty.is_file() {
                continue;
            } else if is_global_stylesheet(&path) {
                found.sources.push(path);
            } else if is_stale(&path) {
                found.stale.push(path);
            }
        }
        Ok(())
    }
    let mut found = Listing::default();
    walk(&root.join("web"), &mut found)?;
    found.sources.sort_by(|a, b| {
        let by_output = css_path(a).as_os_str().cmp(css_path(b).as_os_str());
        by_output.then_with(|| precedence(a).cmp(&precedence(b)))
    });
    found.stale.sort();
    Ok(found)
}

/// Whether the file at `path` may have to be deleted: a generated `.css` file
/// without a Sass or Less file of the same name, or a map of a generated one.
fn is_stale(path: &Path) -> bool {
    let name = name_of(path);
    if let Some(css) = name.strip_suffix(".map")
        && css.ends_with(".css")
    {
        return is_generated_css(&path.with_file_name(css));
    }
    let Some(stem) = name.strip_suffix(".css") else {
        return false;
    };
    let has_source = EXTENSIONS
        .iter()
        .any(|e| path.with_file_name(format!("{stem}{e}")).exists());
    !has_source && is_generated_css(path)
}

/// Whether the file at `path` starts with [`GENERATED_CSS_MARKER`].
pub(crate) fn is_generated_css(path: &Path) -> bool {
    use std::io::Read;
    let mut start = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| {
            let length = GENERATED_CSS_MARKER.len() as u64;
            f.take(length).read_to_end(&mut start)
        })
        .is_ok_and(|_| start == GENERATED_CSS_MARKER.as_bytes())
}

/// Whether `ngx build` deletes the file at `path` when it does not write it: a
/// generated CSS file, or the map of one.
pub(crate) fn is_generated(path: &Path) -> bool {
    let name = name_of(path);
    match name.strip_suffix(".map") {
        Some(css) if css.ends_with(".css") => is_generated_css(&path.with_file_name(css)),
        _ => is_generated_css(path),
    }
}

/// The style sheet that wins the CSS file of `source` over it (`x.scss` over
/// `x.sass`), if there is one. The answer depends on those files.
fn earlier(source: &Path) -> Option<PathBuf> {
    let name = name_of(source);
    let rank = precedence(source);
    let stem = &name[..name.len() - EXTENSIONS[rank].len()];
    EXTENSIONS[..rank].iter().find_map(|e| {
        let other = source.with_file_name(format!("{stem}{e}"));
        record_resource(&other.to_string_lossy(), FileState::entry(&other));
        let is_file = std::fs::symlink_metadata(&other).is_ok_and(|m| m.is_file());
        is_file.then_some(other)
    })
}

/// The text of the generated CSS file of `source`: the marker line, then `css`,
/// which ends with a line break (`generatedCss`).
fn generated_css(source: &Path, css: &str) -> String {
    let line_break = if css.ends_with('\n') { "" } else { "\n" };
    format!(
        "{GENERATED_CSS_MARKER} Compiled by ngx from {}. */\n{css}{line_break}",
        name_of(source)
    )
}

/// The text of the map file of a generated CSS file: its mappings start one line
/// down, after the marker line (`generatedSourceMap`).
fn generated_source_map(map: &str) -> String {
    const KEY: &str = "\"mappings\": \"";
    match map.find(KEY) {
        Some(at) => {
            let end = at + KEY.len();
            format!("{};{}", &map[..end], &map[end..])
        }
        None => map.to_string(),
    }
}

/// Compiles the global style sheet at `source`. The CSS is the main file of the
/// outcome, and its map the companion.
pub(crate) fn compile(c: &Compiler, source: &Path) -> Outcome {
    let path = source.to_string_lossy();
    let css_file = css_path(source);
    if let Some(other) = earlier(source) {
        let message = format!(
            "Both {} and {} compile to {}; this one is ignored.",
            name_of(&other),
            name_of(source),
            name_of(&css_file),
        );
        return Outcome::Refused(vec![Problem::at(&path, "", 0, message, false)]);
    }
    let Some(text) = read_resource(&path) else {
        // Gone since the listing: the next listing drops it.
        return Outcome::Nothing(Vec::new());
    };
    let name = name_of(source);
    if name.len() == EXTENSIONS[precedence(source)].len() {
        // `.scss`: the official compiler takes it for CSS.
        let feature = "a global style sheet whose name is only an extension";
        return Outcome::Refused(vec![Problem::at(&path, &text, 0, feature.into(), true)]);
    }
    let mut warnings = Vec::new();
    let mut media: Vec<Media> = Vec::new();
    let compiled = match styles::compile_global(c, &path, &text, &mut warnings, &mut media) {
        Ok(compiled) => compiled,
        Err(problem) => return Outcome::Refused(vec![problem]),
    };
    // A CSS file that ngx did not write is not overwritten. The outcome depends
    // on that file only then: one that ngx wrote changes with each write.
    let (state, existing) = fingerprint::read(&css_file);
    if let Some(existing) = existing
        && !existing.starts_with(GENERATED_CSS_MARKER.as_bytes())
    {
        record_resource(&css_file.to_string_lossy(), state);
        let css_name = name_of(&css_file);
        let message = format!(
            "{css_name} exists and was not generated by ngx: it is not overwritten with the CSS \
             compiled from {name} (remove or rename one of them)."
        );
        return Outcome::Refused(vec![Problem::at(&path, &text, 0, message, false)]);
    }
    let linked = compiled.map.is_some() && !c.styles.source_map_hidden;
    let css = if linked {
        let map_name = map_path(&css_file);
        format!(
            "{}/*# sourceMappingURL={} */\n",
            compiled.css,
            name_of(&map_name)
        )
    } else {
        compiled.css
    };
    Outcome::Generated {
        text: generated_css(source, &css),
        companion: compiled.map.as_deref().map(generated_source_map),
        warnings,
        media,
        template_map: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_style_sheets_are_named_as_in_the_official_command() {
        let web = Path::new("web");
        assert!(is_global_stylesheet(&web.join("styles.scss")));
        assert!(is_global_stylesheet(&web.join("a.b.less")));
        assert!(is_global_stylesheet(&web.join(".sass")));
        assert!(!is_global_stylesheet(&web.join("_partial.scss")));
        assert!(!is_global_stylesheet(&web.join("styles.SCSS")));
        assert!(!is_global_stylesheet(&web.join("styles.css")));
        assert_eq!(css_path(&web.join("a.b.less")), web.join("a.b.css"));
        assert_eq!(css_path(&web.join(".scss")), web.join(".css"));
        assert_eq!(map_path(&web.join("a.css")), web.join("a.css.map"));
    }

    #[test]
    fn the_map_file_starts_one_line_down() {
        let map = "{\n  \"version\": 3,\n  \"mappings\": \"AAAA\"\n}";
        let expected = "{\n  \"version\": 3,\n  \"mappings\": \";AAAA\"\n}";
        assert_eq!(generated_source_map(map), expected);
        assert_eq!(generated_source_map("{}"), "{}");
        let css = generated_css(Path::new("a.scss"), "b{}");
        assert_eq!(
            css,
            "/* GENERATED CODE - DO NOT MODIFY BY HAND. Compiled by ngx from a.scss. */\nb{}\n"
        );
    }

    #[test]
    fn the_listing_finds_sheets_and_stale_files() {
        let dir = tempfile::tempdir().unwrap();
        let web = dir.path().join("web");
        let sub = web.join(".sub");
        std::fs::create_dir_all(&sub).unwrap();
        let generated = format!("{GENERATED_CSS_MARKER} */\n");
        for (name, text) in [
            ("x.sass", ""),
            ("x.scss", ""),
            ("_p.scss", ""),
            ("gone.css", generated.as_str()),
            ("gone.css.map", "{}"),
            ("mine.css", "a{}"),
            ("mine.css.map", "{}"),
            ("x.css", generated.as_str()),
        ] {
            std::fs::write(web.join(name), text).unwrap();
        }
        std::fs::write(sub.join("y.less"), "").unwrap();
        let found = list(dir.path()).unwrap();
        let expected = [sub.join("y.less"), web.join("x.scss"), web.join("x.sass")];
        assert_eq!(found.sources, expected);
        assert_eq!(
            found.stale,
            [web.join("gone.css"), web.join("gone.css.map")]
        );
        assert_eq!(found.directories.len(), 2);
    }
}
