//! The command: one generation and a conversation with the resident process.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

use serde_json::{Value, json};
use support::package;

mod support;

const APP: &str = "import 'package:ngx_next/core.dart';\n\
    @Component(selector: 'x-app', templateUrl: 'app.html')\nclass App { int n = 0; }\n";
const OTHER: &str = "import 'package:ngx_next/core.dart';\n\
    @Component(selector: 'x-other', template: 'uno')\nclass Other {}\n";
const REFUSED: &str = "import 'package:ngx_next/core.dart';\n\
    @Component(selector: 'x-sass', template: '', styleUrl: 'a.scss')\nclass Sass {}\n";

/// A package with two components.
fn app() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = package();
    let lib = root.join("lib");
    fs::remove_dir_all(&lib).unwrap();
    fs::create_dir_all(&lib).unwrap();
    fs::write(lib.join("app.dart"), APP).unwrap();
    fs::write(lib.join("app.html"), "{{ n }}").unwrap();
    fs::write(lib.join("other.dart"), OTHER).unwrap();
    (dir, root)
}

fn program(root: &Path, options: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_dartforge-ngx"));
    c.arg(root).args(options);
    c
}

fn once(root: &Path, options: &[&str]) -> Output {
    program(root, options).output().unwrap()
}

struct Resident {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Resident {
    fn start(root: &Path, options: &[&str]) -> Self {
        let mut child = program(root, &[&["--protocol"][..], options].concat())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let mut r = Resident {
            child,
            input,
            output,
        };
        let hello = r.read();
        assert_eq!(
            (&hello["t"], &hello["protocol"]),
            (&json!("hello"), &json!("dfdev/1"))
        );
        assert_eq!(hello["output"], json!(root));
        assert_eq!(hello["features"], json!(["warnings"]));
        r
    }

    fn read(&mut self) -> Value {
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn ask(&mut self, request: &Value) -> Value {
        writeln!(self.input, "{request}").unwrap();
        let answer = self.read();
        assert_eq!(answer["id"], request["id"]);
        answer
    }

    /// `(success, changed, removed, refused)` of a compilation.
    fn compile(&mut self, request: Value) -> (bool, Value, Value, Value) {
        let a = self.ask(&request);
        assert_eq!(a["t"], "compiled", "{a}");
        (
            a["success"].as_bool().unwrap(),
            a["changed"].clone(),
            a["removed"].clone(),
            a["refused"].clone(),
        )
    }

    fn end(mut self) {
        writeln!(self.input, "{}", json!({"t": "end"})).unwrap();
        assert_eq!(self.read(), json!({"t": "end"}));
        assert!(self.child.wait().unwrap().success());
    }
}

#[test]
fn one_generation_writes_everything_or_nothing() {
    let (_dir, root) = app();
    let lib = root.join("lib");
    // A library that declares nothing has no generated file, as in `ngx build`.
    fs::write(lib.join("plain.dart"), "class Plain {}\n").unwrap();
    let stale = "// GENERATED CODE - DO NOT MODIFY BY HAND.\n";
    fs::write(lib.join("plain.ngx.dart"), stale).unwrap();
    fs::write(lib.join("other.template.dart"), stale).unwrap();
    fs::write(lib.join("plain.template.dart"), "// Mine.\n").unwrap();
    let first = once(&root, &[]);
    assert!(first.status.success(), "{first:?}");
    let text = String::from_utf8(first.stdout).unwrap();
    assert!(
        text.starts_with("ngx: 2 written, 0 unchanged, 2 deleted, 0 libraries refused"),
        "{text}"
    );
    assert!(lib.join("app.ngx.dart").exists() && lib.join("other.ngx.dart").exists());
    assert!(!lib.join("plain.ngx.dart").exists() && !lib.join("other.template.dart").exists());
    assert!(lib.join("plain.template.dart").exists());

    fs::write(lib.join("sass.dart"), REFUSED).unwrap();
    fs::write(lib.join("a.scss"), "").unwrap();
    fs::write(lib.join("app.html"), "<b>{{ n }}</b>").unwrap();
    let before = fs::read_to_string(lib.join("app.ngx.dart")).unwrap();
    let strict = once(&root, &[]);
    assert_eq!(strict.status.code(), Some(1));
    let text = String::from_utf8(strict.stderr).unwrap();
    assert!(
        text.contains("sass.dart:2:1: unsupported: Sass or Less style file"),
        "{text}"
    );
    assert!(
        text.contains("1 library refused; nothing was written"),
        "{text}"
    );
    assert_eq!(
        fs::read_to_string(lib.join("app.ngx.dart")).unwrap(),
        before
    );

    let partial = once(&root, &["--partial"]);
    assert!(partial.status.success(), "{partial:?}");
    let text = String::from_utf8(partial.stdout).unwrap();
    assert!(
        text.starts_with("ngx: 1 written, 1 unchanged, 0 deleted, 1 library refused"),
        "{text}"
    );
    assert!(!lib.join("sass.ngx.dart").exists());
}

#[test]
fn warnings_go_to_stderr_and_the_output_is_written() {
    let (_dir, root) = app();
    fs::write(root.join("lib").join("app.html"), "<i attr.x></i>").unwrap();
    let done = once(&root, &[]);
    assert!(done.status.success(), "{done:?}");
    let text = String::from_utf8(done.stderr).unwrap();
    assert!(
        text.contains("app.html:1:4: warning NG8104: Static attributes should be written"),
        "{text}"
    );
    assert!(root.join("lib").join("app.ngx.dart").exists());

    let mut r = Resident::start(&root, &[]);
    let answer = r.ask(&json!({"t": "compile", "id": 1}));
    assert_eq!(
        (&answer["success"], &answer["diagnostics"]),
        (&json!(true), &json!([]))
    );
    let options = r#"{"extendedDiagnostics": {"defaultCategory": "error"}}"#;
    fs::write(root.join("ngx.json"), options).unwrap();
    let answer = r.ask(&json!({"t": "compile", "id": 2, "changed": ["ngx.json"]}));
    assert_eq!(answer["success"], false);
    assert_eq!(answer["diagnostics"][0]["code"], "NG8104");
    r.end();
}

#[test]
fn a_wrong_command_line_fails() {
    let (_dir, root) = app();
    assert_eq!(once(&root, &["--watch"]).status.code(), Some(1));
    let missing = root.join("missing");
    assert_eq!(once(&missing, &[]).status.code(), Some(1));
    let resident = once(&missing, &["--protocol"]);
    assert_eq!(resident.status.code(), Some(1));
    assert!(resident.stdout.is_empty());
}

#[test]
fn a_refused_request_keeps_the_last_good_output() {
    let (_dir, root) = app();
    let lib = root.join("lib");
    let mut r = Resident::start(&root, &[]);
    assert!(!lib.join("app.ngx.dart").exists());
    let none = json!([]);
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 1, "changed": []})),
        (
            true,
            json!(["lib/app.ngx.dart", "lib/other.ngx.dart"]),
            none.clone(),
            none.clone()
        )
    );

    // An edit of one library is refused, and the good edit of another waits.
    let good = fs::read_to_string(lib.join("app.ngx.dart")).unwrap();
    fs::write(lib.join("app.html"), "<b>{{ n }}</b>").unwrap();
    fs::write(lib.join("other.dart"), OTHER.replace("uno", "{{ ) }}")).unwrap();
    let request =
        json!({"t": "compile", "id": 2, "changed": ["lib/app.html", lib.join("other.dart")]});
    let answer = r.ask(&request);
    assert_eq!(answer["success"], false);
    assert_eq!(
        (&answer["changed"], &answer["removed"]),
        (&json!([]), &json!([]))
    );
    assert_eq!(answer["refused"], json!(["lib/other.dart"]));
    let d = &answer["diagnostics"][0];
    assert_eq!(d["severity"], "error");
    assert_eq!(d["file"], json!(lib.join("other.dart")));
    assert_eq!(d["line"], 2);
    let rendered = d["rendered"].as_str().unwrap();
    assert!(
        rendered.contains("other.dart:2:") && rendered.ends_with('^'),
        "{rendered}"
    );
    assert_eq!(fs::read_to_string(lib.join("app.ngx.dart")).unwrap(), good);

    // What the refused request named does not have to be named again.
    fs::write(lib.join("other.dart"), OTHER).unwrap();
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 3, "changed": ["lib/other.dart"]})),
        (
            true,
            json!(["lib/app.ngx.dart"]),
            none.clone(),
            none.clone()
        )
    );
    assert_ne!(fs::read_to_string(lib.join("app.ngx.dart")).unwrap(), good);

    fs::remove_file(lib.join("other.dart")).unwrap();
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 4, "removed": ["lib/other.dart"]})),
        (
            true,
            none.clone(),
            json!(["lib/other.ngx.dart"]),
            none.clone()
        )
    );
    r.end();
}

#[test]
fn a_request_without_files_looks_at_everything() {
    let (_dir, root) = app();
    let lib = root.join("lib");
    let mut r = Resident::start(&root, &[]);
    assert!(r.compile(json!({"t": "compile", "id": 1})).0);
    fs::write(lib.join("app.html"), "<b>{{ n }}</b>").unwrap();
    fs::remove_file(lib.join("other.ngx.dart")).unwrap();
    let none = json!([]);
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 2})),
        (
            true,
            json!(["lib/app.ngx.dart", "lib/other.ngx.dart"]),
            none.clone(),
            none.clone()
        )
    );
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 3})),
        (true, none.clone(), none.clone(), none)
    );
    r.end();
}

#[test]
fn a_package_that_cannot_be_read_is_an_answer() {
    let (_dir, root) = app();
    let config = root.join(".dart_tool").join("package_config.json");
    let text = fs::read_to_string(&config).unwrap();
    fs::write(&config, "{").unwrap();
    let mut r = Resident::start(&root, &[]);
    let answer = r.ask(&json!({"t": "compile", "id": 1}));
    assert_eq!(answer["success"], false);
    assert_eq!(answer["diagnostics"][0]["file"], Value::Null);
    fs::write(&config, &text).unwrap();
    assert!(r.compile(json!({"t": "compile", "id": 2, "changed": []})).0);

    // The generator keeps its state, and the changes it could not take.
    fs::write(root.join("lib").join("app.html"), "<b>{{ n }}</b>").unwrap();
    fs::write(&config, "{").unwrap();
    let named = [".dart_tool/package_config.json", "lib/app.html"];
    assert!(
        !r.compile(json!({"t": "compile", "id": 3, "changed": named}))
            .0
    );
    fs::write(&config, &text).unwrap();
    let answer = r.compile(json!({"t": "compile", "id": 4, "changed": []}));
    assert_eq!((answer.0, answer.1), (true, json!(["lib/app.ngx.dart"])));
    r.end();
}

#[test]
fn partial_mode_writes_the_others_and_names_the_refused() {
    let (_dir, root) = app();
    fs::write(root.join("lib").join("sass.dart"), REFUSED).unwrap();
    fs::write(root.join("lib").join("a.scss"), "").unwrap();
    let mut r = Resident::start(&root, &["--partial"]);
    let refused = json!(["lib/sass.dart"]);
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 1})),
        (
            true,
            json!(["lib/app.ngx.dart", "lib/other.ngx.dart"]),
            json!([]),
            refused.clone()
        )
    );
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 2, "changed": []})),
        (true, json!([]), json!([]), refused)
    );
    r.end();
}

#[test]
fn an_invalid_request_does_not_end_the_conversation() {
    let (_dir, root) = app();
    let mut r = Resident::start(&root, &[]);
    for request in [
        json!({"t": "dance", "id": 1}),
        json!({"t": "compile", "id": -1}),
        json!({"t": "compile", "id": 2, "changed": "lib/app.dart"}),
        json!([]),
    ] {
        assert_eq!(r.ask(&request)["t"], "error");
    }
    assert!(r.compile(json!({"t": "compile", "id": 3})).0);
    r.end();
}

const WARNED: &str = "import 'package:ngx_next/core.dart';\n\
    @Component(selector: 'x-enum', template: '')\nenum A { a }\n";

#[test]
fn the_warnings_go_only_to_a_client_that_asks_for_them() {
    let (_dir, root) = app();
    let lib = root.join("lib");
    fs::write(lib.join("warned.dart"), WARNED).unwrap();
    let mut r = Resident::start(&root, &[]);

    // A client that does not know the feature: the answer has no new field.
    let old = r.ask(&json!({"t": "compile", "id": 1}));
    assert_eq!(old["success"], true, "{old}");
    assert!(old.get("warnings").is_none(), "{old}");

    // A new client gets every warning of the program, with its library.
    let new = r.ask(&json!({"t": "compile", "id": 2, "changed": [], "warnings": true}));
    let warnings = new["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{new}");
    let w = &warnings[0];
    let file = lib.join("warned.dart");
    assert_eq!(w["severity"], "warning");
    assert_eq!(w["code"], "NGX0006");
    assert_eq!(PathBuf::from(w["file"].as_str().unwrap()), file);
    assert_eq!(PathBuf::from(w["library"].as_str().unwrap()), file);
    assert_eq!((&w["line"], &w["column"]), (&json!(2), &json!(1)));
    let rendered = w["rendered"].as_str().unwrap();
    assert!(
        rendered.contains(":2:1: warning NGX0006: @Component has no effect"),
        "{rendered}"
    );
    assert!(new["diagnostics"].as_array().unwrap().is_empty());

    // The whole list, also when another library changed.
    fs::write(lib.join("app.html"), "{{ n }}!").unwrap();
    let changed = json!([lib.join("app.html")]);
    let a = r.ask(&json!({"t": "compile", "id": 3, "changed": changed, "warnings": true}));
    assert_eq!(a["warnings"].as_array().unwrap().len(), 1, "{a}");

    // A refusal keeps the list of the last request that succeeded.
    fs::write(lib.join("other.dart"), REFUSED).unwrap();
    fs::write(lib.join("a.scss"), "a { b: c }").unwrap();
    let changed = json!([lib.join("other.dart")]);
    let a = r.ask(&json!({"t": "compile", "id": 4, "changed": changed, "warnings": true}));
    assert_eq!(a["success"], false, "{a}");
    assert_eq!(a["warnings"], new["warnings"]);

    // Fixed: no warning left.
    fs::write(lib.join("other.dart"), OTHER).unwrap();
    fs::write(lib.join("warned.dart"), "enum A { a }\n").unwrap();
    let changed = json!([lib.join("other.dart"), lib.join("warned.dart")]);
    let a = r.ask(&json!({"t": "compile", "id": 5, "changed": changed, "warnings": true}));
    assert_eq!(a["success"], true, "{a}");
    assert_eq!(a["warnings"], json!([]));
    r.end();
}

#[test]
fn global_style_sheets_are_written_unless_turned_off() {
    let (_dir, root) = app();
    let web = root.join("web");
    fs::create_dir_all(&web).unwrap();
    fs::write(
        web.join("styles.less"),
        "@import \"_mix.less\";\n.a { .m(); }\n",
    )
    .unwrap();
    fs::write(web.join("_mix.less"), ".m() { color: red; }\n").unwrap();
    let marker =
        "/* GENERATED CODE - DO NOT MODIFY BY HAND. Compiled by ngx from styles.less. */\n";
    let none = json!([]);

    let mut r = Resident::start(&root, &[]);
    let (success, changed, ..) = r.compile(json!({"t": "compile", "id": 1, "changed": []}));
    assert!(success);
    assert_eq!(
        changed,
        json!(["lib/app.ngx.dart", "lib/other.ngx.dart", "web/styles.css"])
    );
    let css = fs::read_to_string(web.join("styles.css")).unwrap();
    assert_eq!(css, format!("{marker}.a {{\n  color: red;\n}}\n"));

    fs::write(web.join("_mix.less"), ".m() { color: blue; }\n").unwrap();
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 2, "changed": ["web/_mix.less"]})),
        (true, json!(["web/styles.css"]), none.clone(), none.clone())
    );
    assert!(
        fs::read_to_string(web.join("styles.css"))
            .unwrap()
            .contains("blue")
    );

    fs::remove_file(web.join("styles.less")).unwrap();
    assert_eq!(
        r.compile(json!({"t": "compile", "id": 3, "removed": ["web/styles.less"]})),
        (true, none.clone(), json!(["web/styles.css"]), none.clone())
    );
    assert!(!web.join("styles.css").exists());
    r.end();

    // As `ngx serve` runs it: the style sheets are its own.
    fs::write(web.join("styles.less"), ".b { c: d; }\n").unwrap();
    let mut r = Resident::start(&root, &["--no-global-styles"]);
    let (success, changed, ..) = r.compile(json!({"t": "compile", "id": 1}));
    assert!(success);
    assert_eq!(changed, none);
    assert!(!web.join("styles.css").exists());
    r.end();
    let done = once(&root, &["--no-global-styles"]);
    assert!(done.status.success(), "{done:?}");
    assert!(!web.join("styles.css").exists());
    let done = once(&root, &[]);
    assert!(done.status.success(), "{done:?}");
    assert!(web.join("styles.css").exists());
}

#[test]
fn template_maps_follow_their_libraries() {
    let (_dir, root) = app();
    let lib = root.join("lib");
    let maps = root
        .join(".dart_tool")
        .join("ngx")
        .join("template_maps")
        .join("lib");
    let (app_map, other_map) = (
        maps.join("app.ngx.dart.map"),
        maps.join("other.ngx.dart.map"),
    );
    let done = once(&root, &[]);
    assert!(done.status.success(), "{done:?}");
    let text = String::from_utf8(done.stdout).unwrap();
    // They are not counted with the generated libraries.
    assert!(text.starts_with("ngx: 2 written,"), "{text}");
    let bytes = fs::read(&app_map).unwrap();
    assert!(bytes.starts_with(b"NGXM\x02"), "{bytes:?}");
    assert!(other_map.exists());

    // A map that is gone is written again, as `ngx build` does.
    fs::remove_file(&app_map).unwrap();
    let done = once(&root, &[]);
    assert!(done.status.success(), "{done:?}");
    assert_eq!(fs::read(&app_map).unwrap(), bytes);

    // It changes with its library, and goes with it.
    fs::write(lib.join("app.html"), "<b>{{ n }}</b>").unwrap();
    assert!(once(&root, &[]).status.success());
    assert_ne!(fs::read(&app_map).unwrap(), bytes);
    fs::remove_file(lib.join("other.dart")).unwrap();
    assert!(once(&root, &[]).status.success());
    assert!(!other_map.exists() && app_map.exists());

    // The protocol does not list them.
    let mut r = Resident::start(&root, &[]);
    assert!(r.compile(json!({"t": "compile", "id": 1})).0);
    fs::write(lib.join("app.html"), "<i>{{ n }}</i>").unwrap();
    let (success, changed, ..) =
        r.compile(json!({"t": "compile", "id": 2, "changed": ["lib/app.html"]}));
    assert!(success);
    assert_eq!(changed, json!(["lib/app.ngx.dart"]));
    r.end();
}

/// The main thread of Windows has 1 MB; the other systems get as little here.
#[test]
fn deep_sources_do_not_use_the_stack_of_the_main_thread() {
    let (_dir, root) = app();
    let deep = |i: usize| {
        let text: String = (0..1500).map(|i| format!("\n + 'line {i}'")).collect();
        let nested = "(".repeat(300) + "n" + &")".repeat(300);
        format!(
            "import 'package:ngx_next/core.dart';\n\
             @Component(selector: 'x-deep{i}', template: '{{{{ {nested} }}}}')\n\
             class Deep{i} {{ int n = 0; final text = ''{text}; }}\n"
        )
    };
    // Enough files for the workers to have some, too.
    for i in 0..16 {
        fs::write(root.join("lib").join(format!("deep{i}.dart")), deep(i)).unwrap();
    }
    let mut c = if cfg!(windows) {
        program(&root, &[])
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", "ulimit -s 1024 && exec \"$0\" \"$1\""]);
        c.arg(env!("CARGO_BIN_EXE_dartforge-ngx")).arg(&root);
        c
    };
    let done = c.output().unwrap();
    let text = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{done:?}");
    assert!(text.starts_with("ngx: 18 written,"), "{text}");
}
