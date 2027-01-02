//! An SDK file with some of its declarations taken from another file: how one
//! overlay of the native backend (`native_sdk/`) serves more than one SDK
//! version. The file of the overlay is written against one version; for another,
//! `libraries.json` names the declarations that are ours and the rest is the
//! text of that SDK, with its new API.
//!
//! A declaration is named as `name` (a class, function, variable…), `Class.name`
//! (a member), `Class.name=` (a setter) and `Class.new` (the unnamed
//! constructor). Text that is not a declaration (directives, comments) is always
//! the SDK's.

use dartforge_frontend::LibraryFeatures;
use dartforge_frontend::ast::{self, DeclKind, FunctionKind, MemberKind};
use dartforge_intern::Interner;
use std::collections::HashMap;

/// Where a declaration is: its text and, for one with members, the `}`.
#[derive(Debug, Clone, Copy)]
struct Place {
    start: usize,
    end: usize,
    /// The offset of the `}` that closes its members.
    close: Option<usize>,
}

/// `sdk` with the declarations `take` replaced by those of `overlay` and those of
/// `remove` left out. One that `sdk` does not have is added: a member at the end
/// of its class, the others at the end of the file.
///
/// # Errors
/// A file that does not parse, and a name that is not where it must be: a taken
/// one in `overlay`, a removed one in `sdk`, the class of an added member.
pub fn with_declarations(
    sdk: &str,
    overlay: &str,
    take: &[String],
    remove: &[String],
    features: LibraryFeatures,
) -> Result<String, String> {
    let there = declarations(sdk, features).map_err(|e| format!("the SDK file: {e}"))?;
    let ours = declarations(overlay, features).map_err(|e| format!("the overlay file: {e}"))?;
    // (start, end, text), applied from the end of the file.
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for name in take {
        let from = (ours.get(name)).ok_or_else(|| format!("the overlay does not have {name}"))?;
        let text = &overlay[from.start..from.end];
        if let Some(to) = there.get(name) {
            edits.push((to.start, to.end, text.to_owned()));
            continue;
        }
        let at = match name.split_once('.') {
            Some((class, _)) => (there.get(class).and_then(|c| c.close))
                .ok_or_else(|| format!("the SDK does not have the class of {name}"))?,
            None => sdk.len(),
        };
        edits.push((at, at, format!("\n{text}\n")));
    }
    for name in remove {
        let at = (there.get(name)).ok_or_else(|| format!("the SDK does not have {name}"))?;
        edits.push((at.start, at.end, String::new()));
    }
    // Stable: what is added at one place stays in the order of `take`.
    edits.sort_by_key(|e| e.0);
    if let Some(w) = edits.windows(2).find(|w| w[1].0 < w[0].1) {
        return Err(format!("two declarations overlap at {}", w[1].0));
    }
    let mut out = String::with_capacity(sdk.len() + overlay.len());
    let mut last = 0;
    for (start, end, text) in &edits {
        out.push_str(&sdk[last..*start]);
        out.push_str(text);
        last = *end;
    }
    out.push_str(&sdk[last..]);
    Ok(out)
}

/// `text` with more `import` directives, after the ones it has (before its
/// parts): what the declarations taken from the overlay use and the SDK file
/// does not import.
///
/// # Errors
/// A file that does not parse.
pub fn with_imports(
    text: &str,
    imports: &[String],
    features: LibraryFeatures,
) -> Result<String, String> {
    if imports.is_empty() {
        return Ok(text.to_owned());
    }
    let parsed = dartforge_frontend::parser::parse_with(text, &mut Interner::new(), features);
    if let Some(d) = parsed.diagnostics.first() {
        return Err(format!("{}: {}", d.span.start, d.message));
    }
    let directives = parsed.unit.directives.iter();
    let at = directives
        .take_while(|d| !matches!(d.kind, ast::DirectiveKind::Part { .. }))
        .last()
        .map_or(0, |d| d.span.end);
    Ok(format!(
        "{}\n{}\n{}",
        &text[..at],
        imports.join("\n"),
        &text[at..]
    ))
}

/// The text of each declaration of `source`, without spaces and comments, by
/// name; a class is there without its members.
///
/// # Errors
/// A file that does not parse.
pub fn declaration_texts(
    source: &str,
    features: LibraryFeatures,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    let all = declarations(source, features)?;
    let words = |text: &str| {
        let tokens = dartforge_frontend::lexer::lex(text).map_err(|_| "lexical error")?;
        let words = tokens.iter().map(|t| &text[t.span.start..t.span.end]);
        // The formatter adds and drops the comma before a closer.
        let text = words.collect::<Vec<_>>().join(" ");
        Ok::<_, String>([")", "]", "}"].iter().fold(text, |t, c| {
            t.replace(&format!(", {c}"), c).replace(&format!(" {c}"), c)
        }))
    };
    let mut out = std::collections::BTreeMap::new();
    for (name, place) in &all {
        let (mut text, mut last) = (String::new(), place.start);
        if place.close.is_some() {
            let prefix = format!("{name}.");
            let mut members: Vec<_> = (all.iter())
                .filter(|(n, _)| n.starts_with(&prefix))
                .map(|(_, p)| (p.start, p.end))
                .collect();
            members.sort_unstable();
            members.dedup();
            for (start, end) in members {
                text.push_str(&source[last..start]);
                last = end;
            }
        }
        text.push_str(&source[last..place.end]);
        out.insert(name.clone(), words(&text)?);
    }
    Ok(out)
}

/// The declarations of `source` by name. A list of variables has the place of the
/// whole list under each of its names.
fn declarations(source: &str, features: LibraryFeatures) -> Result<HashMap<String, Place>, String> {
    let mut names = Interner::new();
    let parsed = dartforge_frontend::parser::parse_with(source, &mut names, features);
    if let Some(d) = parsed.diagnostics.first() {
        return Err(format!("{}: {}", d.span.start, d.message));
    }
    let ast = &parsed.ast;
    let mut out = HashMap::new();
    for &id in &parsed.unit.declarations {
        let decl = ast.decl(id);
        let mut place = Place {
            start: start_with_metadata(&decl.metadata, decl.span.start),
            end: decl.span.end,
            close: None,
        };
        let (name, members): (_, &[ast::MemberId]) = match &decl.kind {
            DeclKind::Class(x) => (Some(x.name), &x.members),
            DeclKind::Mixin(x) => (Some(x.name), &x.members),
            DeclKind::Enum(x) => (Some(x.name), &x.members),
            DeclKind::Extension(x) => (x.name, &x.members),
            DeclKind::ExtensionType(x) => (Some(x.name), &x.members),
            DeclKind::Typedef(x) => (Some(x.name), &[]),
            DeclKind::Function(f) => {
                if let Some(name) = function_name(ast, *f, &names) {
                    out.insert(name, place);
                }
                continue;
            }
            DeclKind::Variables(list) => {
                for v in &list.variables {
                    out.insert(names.resolve(v.name.sym).to_owned(), place);
                }
                continue;
            }
        };
        let Some(name) = name else { continue };
        let class = names.resolve(name.sym).to_owned();
        if source[..place.end].ends_with('}') {
            place.close = Some(place.end - 1);
        }
        for &m in members {
            let member = ast.member(m);
            let at = Place {
                start: start_with_metadata(&member.metadata, member.span.start),
                end: member.span.end,
                close: None,
            };
            match &member.kind {
                MemberKind::Field(list) => {
                    for v in &list.variables {
                        out.insert(format!("{class}.{}", names.resolve(v.name.sym)), at);
                    }
                }
                MemberKind::Method(f) => {
                    if let Some(name) = function_name(ast, *f, &names) {
                        out.insert(format!("{class}.{name}"), at);
                    }
                }
                MemberKind::Constructor(k) => {
                    let name = k.name.map_or("new", |n| names.resolve(n.sym));
                    out.insert(format!("{class}.{name}"), at);
                }
            }
        }
        out.insert(class, place);
    }
    Ok(out)
}

fn start_with_metadata(metadata: &[ast::Annotation], start: usize) -> usize {
    metadata.first().map_or(start, |m| m.span.start.min(start))
}

/// The name of a function, with `=` for a setter.
fn function_name(ast: &ast::Ast, f: ast::FunctionId, names: &Interner) -> Option<String> {
    let f = ast.function(f);
    let name = names.resolve(f.name?.sym);
    Some(match f.kind {
        FunctionKind::Setter => format!("{name}="),
        _ => name.to_owned(),
    })
}

/// Writes `text` to `dir/<hash>/<file>` unless it is already there, and
/// returns the path. Concurrent compilations, in several processes or threads of
/// one, write the same bytes: each one has its own temporary file, and the
/// rename makes the write atomic. Where `dir` does not take the file, it goes to
/// the folder of this user among the temporary ones: without the text the program
/// would not be compiled, or would be compiled wrong.
pub fn write_by_content(
    dir: &std::path::Path,
    file: &str,
    text: &str,
) -> Option<std::path::PathBuf> {
    write_in(dir, file, text).or_else(|| {
        let private = crate::distribution::private_folder()?;
        write_in(&private.join(dir.file_name()?), file, text)
    })
}

/// The corrected files in the user's directory: some 50 for each version of the
/// compiler and of the SDK, and 5 MB. A compilation reads them after all were made, so
/// none of the last days goes. An entry was `<key>-<file>`, and now is `<key>/<file>`.
const IN_USER_CACHE: crate::user_cache::Kept = crate::user_cache::Kept {
    most: 512,
    rest: std::time::Duration::from_secs(7 * 24 * 60 * 60),
    name: |name| {
        let old = name
            .split_once('-')
            .filter(|(_, file)| file.ends_with(".dart"));
        let key = old.map_or(name, |(key, _)| key);
        crate::user_cache::is_key(key, 16).then_some(crate::user_cache::Entry::Whole)
    },
};

fn write_in(dir: &std::path::Path, file: &str, text: &str) -> Option<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    let path = dir.join(format!("{:016x}", h.finish())).join(file);
    let written = || std::fs::read_to_string(&path).is_ok_and(|t| t == text);
    if written() {
        crate::user_cache::used(&path);
        return Some(path);
    }
    std::fs::create_dir_all(path.parent()?).ok()?;
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp{}-{write}", std::process::id()));
    let moved = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, &path));
    if moved.is_err() {
        let _ = std::fs::remove_file(&tmp);
        // Windows does not replace a file that another writer has open.
        if !written() {
            return None;
        }
    }
    IN_USER_CACHE.limit_once(dir, &path);
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SDK: &str = r#"// The SDK.
part of "dart:core";

/// Documentation.
@patch
class A {
  @patch
  int get x => 1;
  set x(int v) {}

  factory A() => _a;
  A.named();
  static final int _old = 1, _two = 2;
}

@pragma("vm:entry-point")
int f() => 1;
int g() => 2;
"#;

    #[test]
    fn threads_that_write_the_same_file_all_get_it() {
        let dir = std::env::temp_dir().join(format!("dartforge-by-content-{}", std::process::id()));
        for round in 0..50 {
            let text = format!("// {round}\n").repeat(2000);
            let start = std::sync::Barrier::new(8);
            std::thread::scope(|s| {
                for _ in 0..8 {
                    s.spawn(|| {
                        start.wait();
                        let path = write_by_content(&dir, "a/b.dart", &text).expect("a path");
                        assert!(std::fs::read_to_string(path).unwrap() == text);
                    });
                }
            });
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn merge(overlay: &str, take: &[&str], remove: &[&str]) -> Result<String, String> {
        let owned = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        with_declarations(
            SDK,
            overlay,
            &owned(take),
            &owned(remove),
            LibraryFeatures::floor(),
        )
    }

    #[test]
    fn takes_replaces_adds_and_removes() {
        let overlay = r#"library x;
class A {
  // Ours.
  @patch
  @pragma("vm:prefer-inline")
  int get x => 42;
  set x(int v) { print(v); }
  factory A() { return _b; }
  int added(int a) => a;
  int ignored() => 0;
}
@pragma("ours")
int f() => 7;
const int added = 3;
"#;
        let take = ["A.x", "A.new", "A.added", "f", "added"];
        let text = merge(overlay, &take, &["g", "A._two"]).unwrap();
        assert_eq!(
            text,
            r#"// The SDK.
part of "dart:core";

/// Documentation.
@patch
class A {
  @patch
  @pragma("vm:prefer-inline")
  int get x => 42;
  set x(int v) {}

  factory A() { return _b; }
  A.named();
  

int added(int a) => a;
}

@pragma("ours")
int f() => 7;


const int added = 3;
"#
        );
        let text = merge(overlay, &["A.x="], &[]).unwrap();
        assert!(text.contains("int get x => 1;\n  set x(int v) { print(v); }"));
    }

    #[test]
    fn the_imports_go_before_the_parts() {
        let add = |text: &str| {
            let one = [r#"import "b";"#.to_owned()];
            with_imports(text, &one, LibraryFeatures::floor()).unwrap()
        };
        assert_eq!(
            add("library x;\nimport 'a';\npart 'c';\nint a = 1;\n"),
            "library x;\nimport 'a';\nimport \"b\";\n\npart 'c';\nint a = 1;\n"
        );
        assert_eq!(add("int a = 1;\n"), "\nimport \"b\";\nint a = 1;\n");
    }

    #[test]
    fn a_name_that_is_not_there_is_an_error() {
        let error = |overlay: &str, take: &[&str], remove: &[&str]| {
            merge(overlay, take, remove).unwrap_err()
        };
        assert!(error("int h() => 1;", &["f"], &[]).contains("overlay does not have f"));
        assert!(error("", &[], &["h"]).contains("SDK does not have h"));
        assert!(error("class B { int x = 1; }", &["B.x"], &[]).contains("class of B.x"));
        assert!(error("class A { int x = 1; }", &["A.x"], &["A"]).contains("overlap"));
        assert!(error("class {", &[], &[]).contains("the overlay file"));
    }
}
