//! The native classes that only the type strings of the SDK name (JS177):
//! `JS('creates:_Response;', '#.fetch(#, #)', …)` in `Window.fetch` and the
//! `@Creates('…')`/`@Returns('…')` of the native members. The browser hands
//! back objects of those classes without a `new` in Dart, as dart2js's
//! `NativeBehavior` reads them. Before the fix the class stayed out of the
//! program: `response.blob()` by `dynamic` called the JavaScript method and
//! gave a `Promise` where a `Blob` was expected.
use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn compile(source: &Path, artifact: &Path, level: &str) {
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .arg("-o")
        .arg(artifact)
        .arg(level)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{level}: {}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

/// `window.fetch` in Node, whose `Response` and `Blob` are those of the
/// browser: `globalThis` is the `Window` and `fetch` answers `hello`.
#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn the_response_of_fetch_is_a_dart_object_by_dynamic() {
    let directory = scratch("native-behavior-fetch");
    let source = directory.join("main.dart");
    std::fs::write(
        &source,
        "import 'dart:html';\n\n\
         Future<void> main() async {\n\
         \x20 final Blob blob = await window.fetch('/x').then((response) => response.blob());\n\
         \x20 final dynamic other = await window.fetch('/y');\n\
         \x20 final String text = await other.text();\n\
         \x20 print('${blob.size} ${blob.type} $text');\n}\n",
    )
    .unwrap();
    let dom = directory.join("dom.js");
    std::fs::write(
        &dom,
        "globalThis.self = globalThis;\n\
         class Window {}\n\
         Object.setPrototypeOf(Window.prototype, Object.getPrototypeOf(globalThis));\n\
         Object.setPrototypeOf(globalThis, Window.prototype);\n\
         globalThis.Window = Window;\n\
         globalThis.window = globalThis;\n\
         globalThis.fetch = () => Promise.resolve(new Response('hello', \
         { headers: { 'content-type': 'text/plain' } }));\n",
    )
    .unwrap();
    for level in ["-O1", "-O2", "-O4"] {
        let artifact = directory.join(format!("main{level}.js"));
        compile(&source, &artifact, level);
        let run = Command::new("node")
            .args(["-e", "require(process.argv[1]);require(process.argv[2])"])
            .arg(&dom)
            .arg(&artifact)
            .output()
            .unwrap();
        assert!(
            run.status.success() && run.stderr.is_empty(),
            "{level}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
            "5 text/plain hello\n",
            "{level}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// `CanvasElement.getContext` is `Object?` with
/// `@Creates('CanvasRenderingContext2D|RenderingContext|RenderingContext2')`:
/// the program never names those classes, and their native tags are still
/// registered.
#[test]
#[ignore = "requires the Dart SDK"]
fn the_classes_of_creates_are_registered() {
    let directory = scratch("native-behavior-creates");
    let source = directory.join("main.dart");
    std::fs::write(
        &source,
        "import 'dart:html';\n\n\
         void main(List<String> args) {\n\
         \x20 if (args.isEmpty) return;\n\
         \x20 final dynamic g = CanvasElement().getContext('2d');\n\
         \x20 g.fillRect(0, 0, 1, 1);\n}\n",
    )
    .unwrap();
    for level in ["-O2", "-O4"] {
        let artifact = directory.join(format!("main{level}.js"));
        compile(&source, &artifact, level);
        let text = std::fs::read_to_string(&artifact).unwrap();
        for tag in ["CanvasRenderingContext2D", "WebGLRenderingContext"] {
            assert!(text.contains(tag), "{level}: no {tag}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
