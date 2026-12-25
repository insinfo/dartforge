//! The `@JSName` of the members of native classes (`Node.text` is
//! `textContent`) is the property the host reads and writes: the renaming of
//! properties must keep it even when a Dart member of the program has the same
//! name (JS176). Before the fix, `Text('')..text = 'hello'` wrote `this.T` and
//! the DOM node stayed empty, without an error.
use std::path::{Path, PathBuf};
use std::process::Command;

/// The libraries of the native classes the production profile loads (those
/// of `dart:html` and of what it imports, and the typed data of the DDC
/// runtime), as files of the SDK's `lib/`.
const NATIVE_LIBRARIES: &[&str] = &[
    "html/dart2js/html_dart2js.dart",
    "svg/dart2js/svg_dart2js.dart",
    "web_audio/dart2js/web_audio_dart2js.dart",
    "web_gl/dart2js/web_gl_dart2js.dart",
    "indexed_db/dart2js/indexed_db_dart2js.dart",
    "_internal/js_dev_runtime/private/native_typed_data.dart",
];

/// Words a Dart field cannot take: the reserved and built-in identifiers and
/// the members of `Object` (`hashCode` as a field would override the getter
/// with another type).
const NOT_A_FIELD: &[&str] = &[
    "assert",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "else",
    "enum",
    "extends",
    "false",
    "final",
    "finally",
    "for",
    "if",
    "in",
    "is",
    "new",
    "null",
    "rethrow",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "var",
    "void",
    "while",
    "with",
    "abstract",
    "as",
    "covariant",
    "deferred",
    "dynamic",
    "export",
    "external",
    "factory",
    "Function",
    "get",
    "implements",
    "import",
    "interface",
    "late",
    "library",
    "mixin",
    "operator",
    "part",
    "required",
    "set",
    "static",
    "typedef",
    "await",
    "yield",
    "hashCode",
    "runtimeType",
    "toString",
    "noSuchMethod",
];

fn sdk_lib() -> PathBuf {
    std::env::var_os("DARTFORGE_SDK_LIB")
        .map(PathBuf::from)
        .or_else(dartforge_elements::sdk::SdkLayout::discover)
        .expect("the SDK's lib directory (DARTFORGE_SDK_LIB or dart on PATH)")
}

/// Every `@JSName('x')` of [`NATIVE_LIBRARIES`] that a Dart field can take.
fn sdk_js_names(lib: &Path) -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    for file in NATIVE_LIBRARIES {
        let text = std::fs::read_to_string(lib.join(file))
            .unwrap_or_else(|e| panic!("{}: {e}", lib.join(file).display()));
        for part in text.split("@JSName(").skip(1) {
            let Some(quoted) = part.strip_prefix('\'').or_else(|| part.strip_prefix('"')) else {
                continue;
            };
            let name: String = quoted
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
                .collect();
            if !name.is_empty()
                && !name.starts_with('_')
                && !name.as_bytes()[0].is_ascii_digit()
                && !NOT_A_FIELD.contains(&name.as_str())
            {
                names.insert(name);
            }
        }
    }
    names.into_iter().collect()
}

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

fn compile(source: &Path, artifact: &Path, level: &str, why: Option<&str>) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
    command.arg(source).arg("-o").arg(artifact).arg(level);
    if let Some(names) = why {
        command.env("DARTFORGE_JSPROD_PROPS_WHY", names);
    }
    let result = command.output().unwrap();
    assert!(
        result.status.success(),
        "{level}: {}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8_lossy(&result.stderr).into_owned()
}

/// A program with a Dart class that declares a field for each name, all of
/// them written and read, and that uses the DOM only when it has arguments
/// (Node runs it without a DOM).
fn colliding_program(names: &[String]) -> String {
    let mut s = String::from(
        "import 'dart:html';\nimport 'dart:indexed_db';\nimport 'dart:svg' as svg;\n\
         import 'dart:typed_data';\nimport 'dart:web_audio';\nimport 'dart:web_gl' as gl;\n\n\
         class Collide {\n",
    );
    for (k, n) in names.iter().enumerate() {
        s.push_str(&format!("  int {n} = {k};\n"));
    }
    s.push_str("}\n\nint collide(int n) {\n  final c = Collide();\n  var sum = 0;\n");
    for n in names {
        s.push_str(&format!("  c.{n} += n;\n  sum += c.{n};\n"));
    }
    s.push_str(
        "  return sum;\n}\n\nvoid dom() {\n  final node = Text('')..text = 'hello';\n\
         final div = DivElement()..append(node);\n  document.body?.append(div.clone(true));\n\
         window.localStorage['k'] = div.innerHtml ?? '';\n  print(div.firstChild?.text);\n\
         print(svg.SvgElement.tag('g').getAttribute('x'));\n  print(<Object?>[IdbFactory, \
         AudioContext, gl.RenderingContext]);\n}\n\n\
         void main(List<String> args) {\n  final data = ByteData(8)..setUint16(0, 513);\n\
         print('${data.getUint16(0)} ${data.lengthInBytes} ${collide(args.length)}');\n\
         if (args.isNotEmpty) dom();\n}\n",
    );
    s
}

#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn no_js_name_of_the_sdk_is_renamed_beside_a_dart_member_of_the_same_name() {
    let names = sdk_js_names(&sdk_lib());
    assert!(names.len() > 300, "only {} @JSName values", names.len());
    let directory = scratch("native-js-names");
    let source = directory.join("main.dart");
    std::fs::write(&source, colliding_program(&names)).unwrap();
    let expected = {
        let sum: usize = (0..names.len()).sum();
        format!("513 8 {sum}\n")
    };
    for level in ["-O2", "-O4"] {
        let artifact = directory.join(format!("main{level}.js"));
        let report = compile(&source, &artifact, level, Some(&names.join(",")));
        let mut renamed = Vec::new();
        for n in &names {
            let line = report
                .lines()
                .find(|l| l.starts_with(&format!("[jsprod] property {n}: ")))
                .unwrap_or_else(|| panic!("{level}: no report for {n}"));
            assert!(line.contains("renamable=true"), "{level}: {line}");
            if !line.ends_with("free=false") {
                renamed.push(n.as_str());
            }
        }
        assert!(
            renamed.is_empty(),
            "{level}: renamed {} @JSName values: {renamed:?}",
            renamed.len()
        );
        let text = std::fs::read_to_string(&artifact).unwrap();
        for host in [
            "textContent",
            "cloneNode",
            "setItem",
            "innerHTML",
            "getUint16",
        ] {
            assert!(text.contains(&format!(".{host}")), "{level}: no .{host}");
        }
        let run = Command::new("node")
            .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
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
            expected,
            "{level}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The written text reaches the node: a minimal DOM in Node (`Node`,
/// `CharacterData`, `Text` with a `textContent` accessor) records the writes.
#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn the_text_of_a_dom_node_is_written_beside_a_dart_member_named_text_content() {
    let directory = scratch("native-text-content");
    let source = directory.join("main.dart");
    std::fs::write(
        &source,
        "import 'dart:html';\n\nclass Note {\n  String textContent;\n  Note(this.textContent);\n}\n\n\
         void main() {\n  final notes = [Note('a'), Note('b')];\n  final node = Text('');\n\
         node.text = 'hello';\n  node.text = '${node.text} world';\n\
         print('${node.text} ${notes.map((n) => n.textContent).join()}');\n}\n",
    )
    .unwrap();
    let dom = directory.join("dom.js");
    std::fs::write(
        &dom,
        "globalThis.self = globalThis;\n\
         class Node { constructor() { this.t = ''; }\n\
           get textContent() { return this.t; }\n\
           set textContent(v) { this.t = v; console.log('dom: ' + v); } }\n\
         class CharacterData extends Node {}\n\
         class Text extends CharacterData { constructor(d) { super(); this.t = d; } }\n\
         Object.assign(globalThis, { Node, CharacterData, Text });\n\
         globalThis.document = { createTextNode(d) { return new Text(d); } };\n",
    )
    .unwrap();
    for level in ["-O1", "-O2", "-O4"] {
        let artifact = directory.join(format!("main{level}.js"));
        compile(&source, &artifact, level, None);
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
            "dom: hello\ndom: hello world\nhello world ab\n",
            "{level}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
