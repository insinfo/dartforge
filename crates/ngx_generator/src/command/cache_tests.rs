//! A generation that starts from a cache ends as one without it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Command, Done, generate, store_of};
use crate::incremental::{Generator, Options, Start, Update, start};

#[path = "../../tests/support/mod.rs"]
mod support;

const CORE: &str = "import 'package:ngx_next/core.dart';\n";

fn component(name: &str, rest: &str) -> String {
    let selector = name.to_lowercase();
    format!("{CORE}@Component(selector: 'x-{selector}', {rest})\nclass {name}")
}

struct App {
    _dir: tempfile::TempDir,
    root: PathBuf,
    options: Options,
    partial: bool,
}

/// What a process found to do: the sources that it compiled, or `None` when it
/// compared the files and nothing else.
type Found = Option<Vec<String>>;

impl App {
    fn new() -> Self {
        let (dir, root) = support::package();
        fs::remove_dir_all(root.join("lib")).unwrap();
        let app = App {
            _dir: dir,
            root,
            options: Options::default(),
            partial: false,
        };
        let template = "templateUrl: 'leaf.html', styleUrl: 'leaf.css'";
        app.write(
            "leaf.dart",
            &(component("Leaf", template)
                + " { @Input() int value = 0; int twice() { return value * 2; } }\n"),
        );
        app.write("leaf.html", "<b>{{ value }}</b><ng-content/>");
        app.write("leaf.css", "b { color: red; }");
        app.write("barrel.dart", "export 'leaf.dart';\n");
        let parent = "template: '<x-leaf [value]=\"1\">a</x-leaf>', imports: [Leaf]";
        let parent = component("Parent", parent).replacen(CORE, "", 1);
        let imports = "import 'barrel.dart';\nimport 'late.dart';\nimport 'own.ngx.dart';\n";
        app.write("parent.dart", &format!("{CORE}{imports}{parent} {{}}\n"));
        app.write("own.dart", &(component("Own", "template: ''") + " {}\n"));
        let part = component("Whole", "template: '{{ n }}'").replacen(CORE, "", 1);
        app.write(
            "whole.dart",
            &format!("{CORE}part 'part.dart';\n{part} extends Base {{}}\n"),
        );
        app.write(
            "part.dart",
            "part of 'whole.dart';\nclass Base { int n = 0; }\n",
        );
        app.write(
            "deep/other.dart",
            &(component("Other", "template: 'a'") + " {}\n"),
        );
        app.write("plain.dart", "class Plain {}\n");
        app
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join("lib").join(name)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap()
    }

    fn edit(&self, name: &str, from: &str, to: &str) {
        let text = self.read(name);
        assert!(text.contains(from), "{name}: {from}");
        self.write(name, &text.replace(from, to));
    }

    fn remove(&self, name: &str) {
        fs::remove_file(self.path(name)).unwrap();
    }

    fn command(&self, cache: bool) -> Command {
        Command {
            root: self.root.clone(),
            protocol: false,
            partial: self.partial,
            options: Options {
                cache,
                ..self.options.clone()
            },
        }
    }

    fn cache(&self) -> PathBuf {
        self.root.join(".dart_tool/dartforge/ngx_cache.bin")
    }

    /// What a process that starts now finds, and what it would say.
    fn look(&self) -> (Found, Vec<String>) {
        let store = store_of(&self.root, &self.options);
        let found = start(
            &self.root,
            &self.options,
            store.as_ref(),
            Some(self.partial),
        );
        match found.unwrap() {
            Start::Same(report) => {
                let problems = report.warnings.iter().chain(&report.refused);
                (None, problems.map(ToString::to_string).collect())
            }
            Start::Generated(mut generator, mut update) => {
                if update.refused.is_empty() || self.partial {
                    generator.restore(&mut update);
                }
                let name = |p: &PathBuf| p.file_stem().unwrap().to_str().unwrap().to_string();
                let compiled = update.compiled.iter().map(name).collect();
                (Some(compiled), messages(&update))
            }
        }
    }

    /// Runs a process with the cache, and checks that one without it agrees with
    /// everything that it did and said.
    fn run(&self) -> Found {
        let (found, said) = self.look();
        let done = generate(&self.command(true));
        let after = self.files();
        let (_, update) = Generator::open(&self.root, self.options.clone()).unwrap();
        assert_eq!(said, messages(&update));
        let again = generate(&self.command(false));
        assert_eq!(self.files(), after);
        match (done, again) {
            (Ok(done), Ok(again)) => {
                let files = done.written + done.unchanged;
                let expected = Done {
                    written: 0,
                    unchanged: files,
                    deleted: 0,
                    refused: done.refused,
                };
                assert_eq!(again, expected);
            }
            (Err(done), Err(again)) => assert_eq!(done.to_string(), again.to_string()),
            (done, again) => panic!("{:?} {:?}", done.is_ok(), again.is_ok()),
        }
        found
    }

    /// Runs processes until nothing is left to do.
    fn settle(&self) {
        for _ in 0..100 {
            if self.run().is_none() {
                return;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        panic!("there is always something to do");
    }

    /// The Dart files of the package, with their contents.
    fn files(&self) -> Vec<(PathBuf, String)> {
        fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
            for e in fs::read_dir(dir).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "dart") {
                    out.push((path.clone(), fs::read_to_string(&path).unwrap()));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.root.join("lib"), &mut out);
        out.sort();
        out
    }
}

fn messages(update: &Update) -> Vec<String> {
    let warnings = update.warnings.iter().flat_map(|w| &w.problems);
    let refused = update.refused.iter().flat_map(|r| &r.problems);
    warnings.chain(refused).map(ToString::to_string).collect()
}

fn some(names: &[&str]) -> Found {
    Some(names.iter().map(ToString::to_string).collect())
}

#[test]
fn nothing_is_compiled_when_nothing_changed() {
    let app = App::new();
    assert_eq!(app.run().unwrap().len(), 8);
    app.settle();
    assert_eq!(app.run(), None);
    // The same content, written again.
    let bytes = fs::read(app.cache()).unwrap();
    for name in ["leaf.dart", "leaf.html", "leaf.ngx.dart"] {
        app.write(name, &app.read(name));
    }
    assert_eq!(app.run(), None);
    if cfg!(unix) {
        assert_ne!(fs::read(app.cache()).unwrap(), bytes);
    }
}

#[test]
fn only_what_a_change_affects_is_compiled() {
    let app = App::new();
    app.settle();
    // The parent reads where the template of the child projects content.
    app.edit("leaf.html", "<b>", "<i>1</i><b>");
    assert_eq!(app.run(), some(&["leaf", "parent"]));
    app.settle();
    app.edit("leaf.css", "red", "blue");
    assert_eq!(app.run(), some(&["leaf"]));
    app.settle();
    // The body of a method, and then an input.
    app.edit("leaf.dart", "* 2", "* 3");
    assert_eq!(app.run(), some(&["leaf"]));
    app.settle();
    app.edit(
        "leaf.dart",
        "int value = 0;",
        "int value = 0; @Input() int more = 0;",
    );
    assert_eq!(app.run(), some(&["barrel", "leaf", "parent"]));
    app.settle();
    app.edit("part.dart", "int n = 0;", "String n = '';");
    assert_eq!(app.run(), some(&["part", "whole"]));
    app.settle();
    // Generated code sees the extensions of the runtime, which says whether a
    // member is missing. At first there was no runtime.
    app.write(
        "own.dart",
        &(component("Own", "template: '{{ more }}'") + " {}\n"),
    );
    assert!(app.look().1.iter().any(|m| m.contains("NGX2339")));
    app.settle();
    let runtime = app.root.join("ngx_next/lib/runtime.dart");
    for text in ["", "extension E on Object { int get more => 1; }\n"] {
        fs::write(&runtime, text).unwrap();
        assert_eq!(app.run().unwrap().len(), 8, "{text}");
        app.settle();
    }
    assert_eq!(app.look(), (None, Vec::new()));
}

#[test]
fn files_that_come_and_go_are_seen() {
    let app = App::new();
    app.settle();
    // An import that had no file, from a library that did not change.
    app.write("late.dart", "class Leaf {}\n");
    assert_eq!(app.run(), some(&["late", "parent"]));
    app.settle();
    app.remove("late.dart");
    assert_eq!(app.run(), some(&["parent"]));
    app.settle();

    app.write(
        "deep/new/more.dart",
        &(component("More", "template: ''") + " {}\n"),
    );
    assert_eq!(app.run(), some(&["more"]));
    assert!(app.path("deep/new/more.ngx.dart").exists());
    app.settle();
    app.remove("deep/new/more.dart");
    assert_eq!(app.run(), some(&[]));
    assert!(!app.path("deep/new/more.ngx.dart").exists());
    app.settle();

    // A package inside this one has its own build.
    app.write("deep/pubspec.yaml", "name: deep\n");
    assert_eq!(app.run(), some(&[]));
    assert!(!app.path("deep/other.ngx.dart").exists());
    app.settle();
    app.remove("deep/pubspec.yaml");
    assert_eq!(app.run(), some(&["other"]));
    assert!(app.path("deep/other.ngx.dart").exists());
}

#[test]
fn a_file_that_hides_another_is_seen() {
    let mut app = App::new();
    app.options.allow_sass = true;
    app.remove("leaf.css");
    app.write("leaf.scss", "$c: red; b { color: $c; }");
    app.settle();
    assert!(app.read("leaf.ngx.dart").contains("red"));
    app.write("leaf.css", "b { color: green; }");
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(app.read("leaf.ngx.dart").contains("green"));
    app.settle();
    app.remove("leaf.css");
    assert_eq!(app.run(), some(&["leaf"]));
    app.settle();

    // The candidates of a Sass import.
    app.write("_colors.scss", "$c: pink;");
    app.write("leaf.scss", "@import 'colors'; b { color: $c; }");
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(app.read("leaf.ngx.dart").contains("pink"));
    app.settle();
    app.edit("_colors.scss", "pink", "gold");
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(app.read("leaf.ngx.dart").contains("gold"));
    app.settle();
    // Now the import is ambiguous.
    app.write("colors.scss", "$c: navy;");
    assert_eq!(app.run(), some(&["leaf"]));
}

#[test]
fn a_generated_file_that_is_not_right_is_written_again() {
    let app = App::new();
    app.settle();
    let good = app.files();
    app.remove("leaf.ngx.dart");
    assert_eq!(app.run(), some(&["leaf"]));
    assert_eq!(app.files(), good);
    app.settle();
    app.edit("deep/other.ngx.dart", "'x-other'", "'x-mine'");
    assert_eq!(app.run(), some(&["other"]));
    assert_eq!(app.files(), good);
    app.settle();
    // One that should not exist.
    let header = "// GENERATED CODE - DO NOT MODIFY BY HAND.\n";
    app.write("plain.ngx.dart", header);
    app.write("leaf.template.dart", header);
    assert_eq!(app.run(), some(&["leaf", "leaf.template", "plain"]));
    assert_eq!(app.files(), good);
    app.settle();
    // One that other sources read, as any library. Another process wrote it.
    app.edit("own.ngx.dart", "class", "class Extra {}\nclass");
    assert!(app.run().unwrap().contains(&"own".to_string()));
    assert_eq!(app.files(), good);
    app.settle();
}

#[test]
fn what_was_refused_waits_for_the_next_process() {
    let mut app = App::new();
    let sass = component("Sass", "template: '', styleUrl: 'a.scss'") + " {}\n";
    app.write("sass.dart", &sass);
    app.write("a.scss", "");
    app.settle();
    assert!(!app.path("leaf.ngx.dart").exists());
    app.edit("leaf.html", "<b>", "<i attr.x></i><b>");
    assert_eq!(app.run(), some(&["leaf", "parent"]));
    app.settle();
    app.partial = true;
    let compiled = app.run().unwrap();
    assert!(compiled.contains(&"leaf".to_string()) && app.path("leaf.ngx.dart").exists());
    app.settle();
    app.partial = false;
    assert_eq!(app.run(), None);
    app.edit("deep/other.dart", "'a'", "'b'");
    app.edit("leaf.dart", "* 2", "* 3");
    assert_eq!(app.run(), some(&["other", "leaf"]));
    app.remove("sass.dart");
    assert_eq!(app.run(), some(&["other"]));
    assert!(app.read("deep/other.ngx.dart").contains("'b'"));
}

#[test]
fn another_configuration_does_not_use_the_cache() {
    let mut app = App::new();
    app.settle();
    app.options.allow_sass = true;
    assert_eq!(app.run().unwrap().len(), 8);
    app.options.allow_sass = false;
    assert_eq!(app.run().unwrap().len(), 8);
    app.settle();
    let options = app.root.join("ngx.json");
    fs::write(&options, "{\"inlineStyleLanguage\": \"scss\"}").unwrap();
    assert_eq!(app.run().unwrap().len(), 8);
    app.settle();
    fs::remove_file(&options).unwrap();
    assert_eq!(app.run().unwrap().len(), 8);
    app.settle();
    // Other browsers are another configuration, and the same ones are not.
    let before = app.files();
    for (name, text, others) in [
        (".browserslistrc", "chrome 100", true),
        (
            "package.json",
            "{\"browserslist\": \"chrome 119, edge 119\"}",
            true,
        ),
        ("browserslist", "defaults", false),
        ("package.json", "{\"name\": \"app\"}", false),
    ] {
        let file = app.root.join(name);
        fs::write(&file, text).unwrap();
        let expected = others.then_some(8);
        assert_eq!(app.run().map(|s| s.len()), expected, "{name}");
        app.settle();
        fs::remove_file(file).unwrap();
        assert_eq!(app.run().map(|s| s.len()), expected, "{name}");
        app.settle();
    }
    // One that is not valid is an error, with a cache or without one.
    for (name, text) in [
        (".browserslistrc", "chrome 1000"),
        ("package.json", "{\"browserslist\": {\"production\": 1}}"),
        ("ngx.json", "{\"browserslist\": \"netscape 4\"}"),
    ] {
        let file = app.root.join(name);
        fs::write(&file, text).unwrap();
        for cache in [true, false] {
            assert!(generate(&app.command(cache)).is_err(), "{name}");
        }
        assert_eq!(app.files(), before);
        fs::remove_file(file).unwrap();
        app.settle();
    }
    let packages = app.root.join(".dart_tool/package_config.json");
    let text = fs::read_to_string(&packages).unwrap();
    fs::write(&packages, text + "\n").unwrap();
    assert_eq!(app.run().unwrap().len(), 8);
}

#[test]
fn a_bad_cache_does_not_exist() {
    let app = App::new();
    app.settle();
    let good = fs::read(app.cache()).unwrap();
    let mut wrong = good.clone();
    let middle = wrong.len() / 2;
    wrong[middle] ^= 1;
    let mut version = good.clone();
    version[7] += 1;
    let half = good[..middle].to_vec();
    for bad in [wrong, version, half, Vec::new()] {
        fs::write(app.cache(), bad).unwrap();
        assert_eq!(app.run().unwrap().len(), 8);
        app.settle();
    }
    // One that cannot be written is not an error.
    fs::remove_file(app.cache()).unwrap();
    fs::create_dir(app.cache()).unwrap();
    assert_eq!(app.run().unwrap().len(), 8);
    assert_eq!(app.run().unwrap().len(), 8);
    let parent = app.cache().parent().unwrap().to_path_buf();
    assert_eq!(fs::read_dir(parent).unwrap().count(), 1);
}

/// Every sequence of edits ends as a build without a cache.
#[test]
fn random_edits_end_as_without_a_cache() {
    let app = App::new();
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut random = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let texts: Vec<(&str, Vec<String>)> = vec![
        (
            "leaf.dart",
            vec![
                app.read("leaf.dart"),
                app.read("leaf.dart").replace("int value", "String value"),
                app.read("leaf.dart").replace("x-leaf", "x-leaves"),
                app.read("leaf.dart").replace("* 2", "* 4"),
            ],
        ),
        (
            "leaf.html",
            vec![
                "{{ value }}".to_string(),
                "{{ twice() }}<ng-content select=\"i\"/>".to_string(),
                "<i attr.x></i>".to_string(),
                "{{ ) }}".to_string(),
            ],
        ),
        ("leaf.css", vec!["b { top: 0 }".to_string(), String::new()]),
        (
            "barrel.dart",
            vec![
                "export 'leaf.dart';\n".to_string(),
                "export 'leaf.dart';\nexport 'late.dart';\n".to_string(),
                "export 'leaf.ngx.dart';\n".to_string(),
            ],
        ),
        (
            "late.dart",
            vec![
                component("Late", "template: 'late'") + " {}\n",
                "class Leaf {}\n".to_string(),
                "class Own {}\n".to_string(),
            ],
        ),
        (
            "part.dart",
            vec![
                "part of 'whole.dart';\nclass Base { int n = 0; }\n".to_string(),
                "part of 'whole.dart';\nclass Base { int _n = 0; }\n".to_string(),
                "class Base {}\n".to_string(),
            ],
        ),
        (
            "own.ngx.dart",
            vec![
                "// GENERATED CODE - DO NOT MODIFY BY HAND.\nclass Leaf {}\n".to_string(),
                "export 'own.dart';\n".to_string(),
            ],
        ),
        ("deep/pubspec.yaml", vec!["name: deep\n".to_string()]),
    ];
    for step in 0..150 {
        for _ in 0..=random(2) {
            let (name, texts) = &texts[random(texts.len())];
            match random(texts.len() + 1) {
                i if i < texts.len() => app.write(name, &texts[i]),
                _ if app.path(name).exists() => app.remove(name),
                _ => {}
            }
        }
        eprintln!("step {step}");
        app.run();
    }
}

#[test]
fn the_files_that_styles_name_are_inputs() {
    let app = App::new();
    app.write("leaf.css", "b { background: url(dot.svg); }");
    app.settle();
    let text = || app.read("leaf.ngx.dart");
    assert!(text().contains("url(dot.svg)"));
    // It had no file, and then another one.
    for content in ["<svg/>", "<svg></svg>"] {
        app.write("dot.svg", content);
        assert_eq!(app.run(), some(&["leaf"]));
        assert!(text().contains(content));
        app.settle();
    }
    // The package becomes an application.
    let web = app.root.join("web");
    let media = web.join("media");
    let copies = || -> Vec<String> {
        let copies = fs::read_dir(&media).into_iter().flatten();
        copies
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect()
    };
    fs::create_dir(&web).unwrap();
    assert_eq!(app.run(), some(&["leaf"]));
    let first = copies();
    assert_eq!(first.len(), 1);
    assert!(text().contains(&format!("./media/{}", first[0])));
    app.settle();
    // A copy that is not as it should is written again.
    let copy = media.join(&first[0]);
    fs::remove_file(&copy).unwrap();
    assert_eq!(app.run(), some(&[]));
    assert!(copy.exists());
    app.settle();
    fs::write(&copy, "another size").unwrap();
    assert_eq!(app.run(), some(&[]));
    assert_eq!(fs::read(&copy).unwrap(), b"<svg></svg>");
    app.settle();
    app.write("dot.svg", "<svg>1</svg>");
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(copies().len() == 1 && copies() != first);
    app.settle();
    // A package of `node_modules`, and one that hides it.
    app.write("leaf.css", "b { background: url(icons/a.svg); }");
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(copies().is_empty() && !media.exists());
    app.settle();
    let modules = app.root.join("node_modules/icons");
    fs::create_dir_all(modules.join("b")).unwrap();
    fs::write(modules.join("a.svg"), "a").unwrap();
    fs::write(modules.join("b/a.svg"), "b").unwrap();
    assert_eq!(app.run(), some(&["leaf"]));
    let found = copies();
    app.settle();
    fs::write(
        modules.join("package.json"),
        r#"{"exports": {"./*": "./b/*"}}"#,
    )
    .unwrap();
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(copies().len() == 1 && copies() != found);
    app.settle();
    fs::remove_dir_all(&web).unwrap();
    assert_eq!(app.run(), some(&["leaf"]));
    assert!(text().contains("data:image/svg+xml,b"));
    app.settle();
}
