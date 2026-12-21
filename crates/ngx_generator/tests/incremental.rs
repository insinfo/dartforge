//! An incremental build must end in the same state as a build from nothing.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use dartforge_ngx_generator::incremental::{Generator, Options, Update};
use support::package;

mod support;

fn open(root: &Path) -> (Generator, Update) {
    Generator::open(root, Options::default()).unwrap()
}

fn names(paths: &[PathBuf]) -> Vec<&str> {
    paths
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap())
        .collect()
}

fn changed(update: &Update) -> Vec<String> {
    update
        .changes
        .iter()
        // The template maps change with their library.
        .filter(|c| generated_of(&c.path) == c.path)
        .map(|c| c.path.file_name().unwrap().to_str().unwrap().to_string())
        .collect()
}

fn outputs(g: &Generator) -> BTreeMap<PathBuf, Vec<u8>> {
    g.outputs().map(|(p, t)| (p, t.to_vec())).collect()
}

/// The generated library of a template map, or the path itself.
fn generated_of(path: &Path) -> PathBuf {
    let directory = path.ancestors().find(|a| {
        let names: Vec<_> = a
            .components()
            .rev()
            .take(3)
            .map(|c| c.as_os_str())
            .collect();
        names == ["template_maps", "ngx", ".dart_tool"]
    });
    let Some(directory) = directory else {
        return path.to_path_buf();
    };
    let root = directory
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let relative = path.strip_prefix(directory).unwrap();
    let generated = root.join(relative);
    let name = generated.file_name().unwrap().to_str().unwrap();
    generated.with_file_name(name.strip_suffix(".map").unwrap())
}

fn refusals(update: &Update) -> Vec<(PathBuf, Vec<String>)> {
    update
        .refused
        .iter()
        .map(|r| {
            let problems = r.problems.iter().map(ToString::to_string).collect();
            (r.source.clone(), problems)
        })
        .collect()
}

fn edit(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "{}: {from}", path.display());
    fs::write(path, text.replace(from, to)).unwrap();
}

/// A package with a chain of libraries and one external template.
fn chain() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = package();
    let lib = root.join("lib");
    fs::remove_dir_all(&lib).unwrap();
    fs::create_dir_all(&lib).unwrap();
    for (name, text) in [
        (
            "leaf.dart",
            "import 'package:ngx_next/core.dart';\n\
             @Component(selector: 'x-leaf', templateUrl: 'leaf.html', styleUrl: 'leaf.css')\n\
             class Leaf { @Input() int value = 0; int twice() { return value * 2; } }\n",
        ),
        ("leaf.html", "<b>{{ value }}</b><ng-content/>"),
        ("leaf.css", "b { color: red; }"),
        ("barrel.dart", "export 'leaf.dart';\n"),
        (
            "parent.dart",
            "import 'package:ngx_next/core.dart';\nimport 'barrel.dart';\n\
             @Component(selector: 'x-parent', template: '<x-leaf [value]=\"1\">a</x-leaf>', imports: [Leaf])\n\
             class Parent {}\n",
        ),
        (
            "other.dart",
            "import 'package:ngx_next/core.dart';\n\
             @Component(selector: 'x-other', template: 'a')\nclass Other {}\n",
        ),
    ] {
        fs::write(lib.join(name), text).unwrap();
    }
    (dir, root)
}

#[test]
fn the_first_build_equals_the_official_output() {
    let (_dir, root) = package();
    let (generator, update) = open(&root);
    assert!(update.changes.len() >= 41);
    assert_eq!(update.changes.len(), outputs(&generator).len());
    let done = update.write().unwrap();
    assert_eq!(done.written, Vec::<PathBuf>::new());
    assert_eq!(done.deleted, Vec::<PathBuf>::new());
    // The template maps are written, but not listed.
    let libraries = update
        .changes
        .iter()
        .filter(|c| generated_of(&c.path) == c.path);
    assert_eq!(done.unchanged.len(), libraries.count());
    assert_eq!(update.refused.len(), 2, "{:?}", update.refused);
}

#[test]
fn only_what_a_change_affects_is_compiled() {
    let (_dir, root) = chain();
    let lib = root.join("lib");
    let (mut g, first) = open(&root);
    assert!(first.refused.is_empty(), "{:?}", first.refused);
    assert_eq!(
        changed(&first),
        ["leaf.ngx.dart", "other.ngx.dart", "parent.ngx.dart"]
    );
    first.write().unwrap();

    // Nothing depends on the generated files or on an unknown file.
    let none = g
        .update(&[
            lib.join("leaf.ngx.dart"),
            lib.join("unknown.txt"),
            lib.join("leaf.dart"),
        ])
        .unwrap();
    assert!(none.compiled.is_empty() && none.changes.is_empty());

    // The body of a method is not observable, not even in its own output.
    edit(&lib.join("leaf.dart"), "value * 2", "value + value");
    let body = g.update(&[PathBuf::from("lib/leaf.dart")]).unwrap();
    assert_eq!(names(&body.compiled), ["leaf.dart"]);
    assert!(body.changes.is_empty());

    // The parent reads the content slots of the child's template.
    fs::write(lib.join("leaf.html"), "<i>{{ value }}</i><ng-content/>").unwrap();
    let template = g.update(&[lib.join("leaf.html")]).unwrap();
    assert_eq!(names(&template.compiled), ["leaf.dart", "parent.dart"]);
    assert_eq!(changed(&template), ["leaf.ngx.dart"]);

    fs::write(lib.join("leaf.css"), "b { color: blue; }").unwrap();
    let style = g.update(&[lib.join("leaf.css")]).unwrap();
    assert_eq!(names(&style.compiled), ["leaf.dart"]);
    assert_eq!(changed(&style), ["leaf.ngx.dart"]);

    // A renamed input is an error in the parent, behind the barrel.
    edit(&lib.join("leaf.dart"), "@Input()", "@Input('other')");
    let input = g.update(&[lib.join("leaf.dart")]).unwrap();
    assert_eq!(changed(&input), ["leaf.ngx.dart"]);
    assert_eq!(input.refused.len(), 1);
    assert!(input.refused[0].source.ends_with("lib/parent.dart"));

    // A library that comes back is a change even if its text is the old one.
    edit(&lib.join("leaf.dart"), "@Input('other')", "@Input()");
    let back = g.update(&[lib.join("leaf.dart")]).unwrap();
    assert!(back.refused.is_empty());
    assert_eq!(changed(&back), ["leaf.ngx.dart", "parent.ngx.dart"]);
}

#[test]
fn files_come_and_go() {
    let (_dir, root) = chain();
    let lib = root.join("lib");
    let (mut g, first) = open(&root);
    first.write().unwrap();

    let leaf = fs::read_to_string(lib.join("leaf.dart")).unwrap();
    fs::remove_file(lib.join("leaf.dart")).unwrap();
    let gone = g.update(&[lib.join("leaf.dart")]).unwrap();
    assert_eq!(gone.refused.len(), 1);
    // The library and its template map.
    assert_eq!(gone.changes.len(), 2);
    assert!(gone.changes.iter().all(|c| c.text.is_none()));
    let done = gone.write().unwrap();
    assert_eq!(names(&done.deleted), ["leaf.ngx.dart"]);
    assert!(!lib.join("leaf.ngx.dart").exists());

    fs::write(lib.join("leaf.dart"), leaf).unwrap();
    let back = g.update(&[lib.join("leaf.dart")]).unwrap();
    // The barrel can export it again.
    assert_eq!(
        names(&back.compiled),
        ["barrel.dart", "leaf.dart", "parent.dart"]
    );
    let done = back.write().unwrap();
    assert_eq!(names(&done.written), ["leaf.ngx.dart"]);
    assert_eq!(names(&done.unchanged), ["parent.ngx.dart"]);

    // A template that was missing, and a whole directory.
    fs::create_dir(lib.join("sub")).unwrap();
    fs::write(
        lib.join("sub").join("new.dart"),
        "import 'package:ngx_next/core.dart';\n\
         @Component(selector: 'x-new', templateUrl: 'new.html')\nclass New {}\n",
    )
    .unwrap();
    let new = g.update(&[lib.join("sub")]).unwrap();
    assert_eq!(names(&new.compiled), ["new.dart"]);
    assert_eq!(new.refused.len(), 1);
    fs::write(lib.join("sub").join("new.html"), "a").unwrap();
    let found = g.update(&[lib.join("sub").join("new.html")]).unwrap();
    assert!(found.refused.is_empty());
    assert_eq!(changed(&found), ["new.ngx.dart"]);

    // A library without annotations has no output.
    fs::write(lib.join("other.dart"), "class Other {}\n").unwrap();
    let plain = g.update(&[lib.join("other.dart")]).unwrap();
    assert_eq!(changed(&plain), ["other.ngx.dart"]);
    fs::write(lib.join("other.ngx.dart"), "// Written by hand.\n").unwrap();
    assert!(plain.write().unwrap().deleted.is_empty());
    assert!(lib.join("other.ngx.dart").exists());
}

#[test]
fn every_update_has_the_warnings_of_now() {
    let (_dir, root) = chain();
    let other = root.join("lib").join("other.dart");
    let (mut g, first) = open(&root);
    assert!(first.warnings.is_empty(), "{:?}", first.warnings);
    let warnings = |u: &Update| -> Vec<(usize, usize)> {
        let problems = u.warnings.iter().flat_map(|w| &w.problems);
        problems.map(|p| (p.line, p.column)).collect()
    };

    edit(&other, "template: 'a'", "template: '<i attr.x></i>'");
    let update = g.update(std::slice::from_ref(&other)).unwrap();
    assert_eq!(warnings(&update), [(2, 47)]);
    assert!(update.warnings[0].source.ends_with("lib/other.dart"));

    // A library that did not change keeps its warnings.
    edit(&root.join("lib").join("leaf.css"), "red", "blue");
    let update = g.update(&[PathBuf::from("lib/leaf.css")]).unwrap();
    assert_eq!(names(&update.compiled), ["leaf.dart"]);
    assert_eq!(warnings(&update), [(2, 47)]);

    // Their places follow the source, also when the output does not change.
    edit(&other, "@Component", "\n\n  @Component");
    let update = g.update(std::slice::from_ref(&other)).unwrap();
    assert_eq!(warnings(&update), [(4, 49)]);

    edit(&other, "<i attr.x></i>", "a");
    let update = g.update(&[other]).unwrap();
    assert!(update.warnings.is_empty());
}

#[test]
fn a_member_comes_and_goes_with_the_libraries_that_declare_it() {
    let (_dir, root) = chain();
    let lib = root.join("lib");
    for (name, text) in [
        ("model.dart", "class User { String name = ''; }\n"),
        ("stub.dart", "void platform() {}\n"),
        ("web.dart", "void platform() {}\n"),
        (
            "tools.dart",
            "export 'stub.dart' if (dart.library.js_interop) 'web.dart';\n",
        ),
        (
            "page.dart",
            "import 'package:ngx_next/core.dart';\nimport 'model.dart';\nimport 'tools.dart';\n\
             @Component(selector: 'x-page', template: '{{ user.nick }}')\n\
             class Page { final User user = User(); }\n",
        ),
    ] {
        fs::write(lib.join(name), text).unwrap();
    }
    let (mut g, first) = open(&root);
    let missing = |update: &Update| {
        let problems: Vec<_> = update.refused.iter().flat_map(|r| &r.problems).collect();
        assert!(problems.iter().all(|p| p.code == Some("NGX2339")));
        problems.len()
    };
    assert_eq!(missing(&first), 1);

    let model = lib.join("model.dart");
    let nick = "class User { String name = ''; String nick = ''; }\n";
    fs::write(&model, nick).unwrap();
    let update = g.update(std::slice::from_ref(&model)).unwrap();
    assert_eq!(missing(&update), 0);
    assert_eq!(changed(&update), ["page.ngx.dart"]);
    fs::write(&model, "class User { String name = ''; }\n").unwrap();
    assert_eq!(missing(&g.update(&[model]).unwrap()), 1);

    // An extension of the library that another platform gets counts too.
    let web = lib.join("web.dart");
    let extension = "import 'model.dart';\nextension Nick on User { String get nick => name; }\n";
    fs::write(&web, extension).unwrap();
    assert_eq!(missing(&g.update(std::slice::from_ref(&web)).unwrap()), 0);
    fs::write(&web, "").unwrap();
    assert_eq!(missing(&g.update(&[web]).unwrap()), 1);
    let (_, again) = open(&root);
    assert_eq!(missing(&again), 1);
}

#[test]
fn options_of_the_package_build_everything_again() {
    let (_dir, root) = chain();
    let (mut g, _) = open(&root);
    let config = root.join("ngx.json");
    fs::write(&config, r#"{"optimization": true}"#).unwrap();
    let update = g.update(std::slice::from_ref(&config)).unwrap();
    assert_eq!(update.compiled.len(), 4);
    // The styles are minified.
    assert!(update.refused.is_empty());
    assert_eq!(changed(&update), ["leaf.ngx.dart"]);
    // The state survives a configuration that is not valid.
    fs::write(&config, "{").unwrap();
    assert!(g.update(std::slice::from_ref(&config)).is_err());
    fs::remove_file(&config).unwrap();
    let update = g.update(&[config]).unwrap();
    assert!(update.refused.is_empty());
    assert_eq!(changed(&update), ["leaf.ngx.dart"]);
}

/// Edits the files of the probe package in many ways, one or more at a time,
/// and compares every state with a build from nothing.
#[test]
fn any_sequence_of_changes_ends_as_a_full_build() {
    let (_dir, root) = package();
    let (mut g, _) = open(&root);
    let mut files: Vec<PathBuf> = Vec::new();
    let mut queue = vec![root.join("lib")];
    while let Some(dir) = queue.pop() {
        for e in fs::read_dir(dir).unwrap() {
            let path = e.unwrap().path();
            let name = path.to_str().unwrap();
            if path.is_dir() {
                queue.push(path);
            } else if !name.ends_with(".ngx.dart") && !name.ends_with(".template.dart") {
                files.push(path);
            }
        }
    }
    files.sort();
    let originals: Vec<String> = files
        .iter()
        .map(|f| String::from_utf8_lossy(&fs::read(f).unwrap()).into_owned())
        .collect();
    // Replacements that keep most files valid, and some that do not.
    let edits: [(&str, &str); 12] = [
        ("=> ", "=> /* body */ "),
        ("@Input()", "@Input('renamed')"),
        ("selector: '", "selector: 'y-"),
        ("{{ ", "{{ 1 + "),
        ("final ", "late final "),
        ("import '", "// a comment\nimport '"),
        ("class ", "class Extra {}\nclass "),
        ("</", "x</"),
        ("@Output()", "@Output() @Input()"),
        ("export '", "// export '"),
        ("imports: [", "imports: [Missing, "),
        ("color", "background"),
    ];
    // A linear congruential generator: the test repeats itself.
    let mut state = 20_261_219_u64;
    let mut random = |n: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % n
    };
    for step in 0..120 {
        let mut touched = Vec::new();
        for _ in 0..=random(3) {
            let i = random(files.len());
            let file = &files[i];
            match random(6) {
                0 => {
                    let _ = fs::remove_file(file);
                }
                1 | 2 => fs::write(file, &originals[i]).unwrap(),
                _ => {
                    let (from, to) = edits[random(edits.len())];
                    fs::write(file, originals[i].replace(from, to)).unwrap();
                }
            }
            touched.push(file.clone());
        }
        let before = outputs(&g);
        let update = g.update(&touched).unwrap();
        let (fresh, full) = open(&root);
        let state = outputs(&g);
        let place = format!("step {step}, {touched:?}");
        assert_eq!(state, outputs(&fresh), "{place}");
        assert_eq!(refusals(&update), refusals(&full), "{place}");
        // The changes lead from the last state to this one.
        let refused = |p: &Path| {
            let p = &generated_of(p);
            let source =
                |extension| Some(p.to_str()?.strip_suffix(extension)?.to_string() + ".dart");
            let source = source(".ngx.dart")
                .or_else(|| source(".template.dart"))
                .unwrap();
            update
                .refused
                .iter()
                .any(|r| r.source == Path::new(&source))
        };
        let mut applied = before;
        applied.retain(|p, _| !refused(p));
        for change in &update.changes {
            match &change.text {
                Some(text) => applied.insert(change.path.clone(), text.to_vec()),
                None => applied.remove(&change.path),
            };
        }
        assert_eq!(state, applied, "{place}");
    }
}

/// A Less sheet depends on what it imports, and on the files it looked for
/// and did not find.
#[test]
fn a_less_sheet_is_compiled_again_when_what_it_imports_changes() {
    let (_dir, root) = chain();
    let lib = root.join("lib");
    fs::create_dir_all(lib.join("parts")).unwrap();
    fs::write(lib.join("parts").join("colors.less"), "@c: red;\n").unwrap();
    fs::write(
        lib.join("leaf.less"),
        "@import \"parts/colors\";\n@import (optional) \"later\";\nb { color: @c; }\n",
    )
    .unwrap();
    edit(
        &lib.join("leaf.dart"),
        "styleUrl: 'leaf.css'",
        "styleUrl: 'leaf.less'",
    );
    let (mut g, first) = open(&root);
    assert!(first.refused.is_empty(), "{:?}", refusals(&first));
    let text = |g: &Generator| {
        let found = outputs(g)
            .into_iter()
            .find(|(p, _)| p.ends_with("leaf.ngx.dart"))
            .unwrap();
        String::from_utf8(found.1).unwrap()
    };
    assert!(text(&g).contains("color: red;"));

    fs::write(lib.join("parts").join("colors.less"), "@c: blue;\n").unwrap();
    let update = g.update(&[lib.join("parts").join("colors.less")]).unwrap();
    assert_eq!(changed(&update), ["leaf.ngx.dart"]);
    assert!(text(&g).contains("color: blue;"));

    // The optional import that was missing appears.
    fs::write(lib.join("later.less"), "i { margin: 0; }\n").unwrap();
    let update = g.update(&[lib.join("later.less")]).unwrap();
    assert_eq!(changed(&update), ["leaf.ngx.dart"]);
    assert!(text(&g).contains("margin: 0;"));
    let (fresh, _) = open(&root);
    assert_eq!(outputs(&g), outputs(&fresh));
}
