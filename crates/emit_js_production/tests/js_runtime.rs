//! What the runtime takes from the host: `Uri.base` in both profiles, and the
//! hooks of `dart:developer`, which only the development profile has.

use std::process::Command;

fn check(name: &str, source: &str, cases: &[(&str, &str, &str)]) {
    let dir = std::env::temp_dir().join(format!("dartforge-{name}-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let input = dir.join("main.dart");
    std::fs::write(&input, source).unwrap();
    let runtime = dartforge_emit_js::default_dart_sdk_js();
    let modules = dartforge_emit_js::compile(&input, None, None).unwrap();
    dartforge_emit_js::write(&modules, &dir, &runtime).unwrap();
    let production = dartforge_emit_js_production::compile_own_sdk(
        &input,
        None,
        None,
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    std::fs::write(dir.join("production.js"), production.js).unwrap();
    for &(host, dev, prod) in cases {
        for (file, expected) in [("main.mjs", dev), ("production.js", prod)] {
            let output = Command::new("node")
                .current_dir(&dir)
                .arg("-e")
                .arg(format!(
                    "globalThis.self = globalThis; {host}\nimport('./{file}');"
                ))
                .output()
                .unwrap();
            assert!(
                output.status.success() && output.stderr.is_empty(),
                "{file}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
                expected,
                "{file}, {host}"
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requires Dart 3.6.2, dart_sdk.js and Node"]
fn uri_base_uses_host_location() {
    let missing = "Unsupported operation: 'Uri.base' is not supported\n";
    let href = "https://example.org/path?a=1#b\n";
    check(
        "uri-base",
        "void main() { try { print(Uri.base); } on UnsupportedError catch (e) { print(e); } }",
        &[
            ("", missing, missing),
            ("self.location = {};", missing, missing),
            ("self.location = {href: ''};", "\n", "\n"),
            (
                "self.location = {href: 'https://example.org/path?a=1#b'};",
                href,
                href,
            ),
        ],
    );
}

/// dart2js 3.6.2 prints the same as production, except for `options`: it
/// passes the arguments of the event as the options themselves.
#[test]
#[ignore = "requires Dart 3.6.2, dart_sdk.js and Node"]
fn developer_hooks_follow_the_profile() {
    let hooks = r#"console.debug = (key, value) => console.log(key, value.message ?? value);
self.$dwdsVersion = 'test';
self.$emitDebugEvent = kind => console.log(kind);
self.$emitRegisterEvent = name => console.log(name);
self.performance = {
  mark(key, options) { console.log(key, JSON.stringify(options)); },
  measure() {}, clearMarks() {}, clearMeasures() {}
};"#;
    let dev = "dart.developer.log message\ndart.developer.inspect 1\n1\nevent\next.a.b\n";
    let instant = "instant {\"detail\":{\"x\":7}}\n";
    check(
        "developer-hooks",
        r#"import 'dart:developer';
void main() {
  int calls = 0;
  final write = log;
  write('message', error: ++calls);
  print(inspect(calls));
  postEvent('event', {});
  final handler = (String _, Map<String, String> __) async => ServiceExtensionResponse.result('{}');
  registerExtension('ext.a.b', handler);
  try {
    registerExtension('ext.a.b', handler);
  } on ArgumentError {
    print('registered twice');
  }
  Timeline.instantSync('instant', arguments: {'x': 7});
}"#,
        &[(
            hooks,
            &format!("{dev}registered twice\n{instant}"),
            &format!("1\nregistered twice\n{instant}"),
        )],
    );
}

/// A host without the User Timing API, where the development runtime throws.
#[test]
#[ignore = "requires Dart 3.6.2, dart_sdk.js and Node"]
fn the_timeline_needs_no_performance_object() {
    let source = r#"import 'dart:developer';
void main() {
  try {
    Timeline.timeSync('event', () => print('body'));
  } catch (_) {
    print('error');
  }
}"#;
    let whole =
        "self.performance = {mark() {}, measure() {}, clearMarks() {}, clearMeasures() {}};";
    let partial = "self.performance = {};";
    check(
        "timeline-without-host",
        source,
        &[(whole, "body\n", "body\n"), (partial, "error\n", "body\n")],
    );
}
