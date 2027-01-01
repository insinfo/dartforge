//! The production file starts in every host of JavaScript, whatever a script of
//! the page has put in the names `process`, `global`, `require`, `module`… None
//! of them says that the host is Node.

use std::process::Command;

const PROGRAM: &str = r#"
import 'dart:async';
import 'dart:js_interop';

import 'part.dart' deferred as piece;

@JS()
external String get marker;

Future<void> main(List<String> arguments) async {
  final watch = Stopwatch()..start();
  print('started $marker ${arguments.length} ${Uri.base.path}');
  Timer(Duration.zero, () => print('timer ${watch.elapsedMicroseconds >= 0}'));
  await Future<void>.delayed(const Duration(milliseconds: 5));
  await piece.loadLibrary();
  print(piece.text(2));
  Timer(Duration.zero, () => throw StateError('the last one'));
}
"#;

const PART: &str = "String text(int n) => 'part ${n + 1}';\n";

/// Each host is a context of its own, without a name of Node: the global object
/// of a page, or of a worker, with what a script that ran before has defined.
const HOSTS: &str = r#"
const fs = require('fs'), vm = require('vm');
const refuse = (name) => () => { throw Error(name + ' was called'); };
const defined = {
  nothing: '',
  'process with env': 'var process = {env: {NODE_ENV: "production"}};',
  'process null': 'var process = null;',
  'process with versions': 'var process = {versions: {}, env: {}, browser: true};',
  'global': 'var global = {marker: "another"};',
  'Node names': 'var Buffer = {}, module = {exports: {}}, exports = module.exports, __dirname = "/", __filename = "/x.js";',
  RequireJS: 'var define = Object.assign(refuse("define"), {amd: {}}), require = refuse("require"), requirejs = require;',
};
const out = [];
function run(kind, title) {
  const host = vm.createContext({setTimeout, clearTimeout, setInterval, clearInterval, queueMicrotask, refuse});
  const lines = [], load = (url) => vm.runInContext(fs.readFileSync(String(url).split('/').pop(), 'utf8'), host);
  host.write = (x) => lines.push(x); host.load = load;
  vm.runInContext('var self = globalThis, marker = "global", console = {log: write}, location = {href: "https://example.org/app/"};', host);
  if (kind == 'page') {
    host.appended = (tag) => setTimeout(() => { load(tag.src); tag.onload(); });
    vm.runInContext('var window = self, document = {baseURI: location.href, currentScript: {src: "https://example.org/app/main.dart.js"}, createElement: () => ({}), head: {appendChild: appended}};', host);
  } else {
    vm.runInContext('var importScripts = (url) => { load(url); };', host);
    if (title == 'global') vm.runInContext('var window = {marker: "a window of a script"};', host);
  }
  vm.runInContext(defined[title], host);
  const name = kind + ', ' + title; out.push([name, lines]);
  try { load('main.dart.js'); } catch (e) { lines.push('stops: ' + e); }
}
for (const title in defined) for (const kind of ['page', 'worker']) run(kind, title);
// An error that the program does not catch reaches the host, once for each.
let uncaught = 0;
process.on('uncaughtException', (e) => { uncaught++; if (!String(e.stack).includes('    at ')) console.log('without a trace: ' + e); });
setTimeout(() => { for (const [name, lines] of out) console.log(name + ': ' + lines.join(' | ')); console.log('uncaught ' + uncaught); }, 1500);
"#;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_program_starts_whatever_the_page_defines() {
    let name = format!("dartforge-hosts-{}", std::process::id());
    let directory = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("main.dart"), PROGRAM).unwrap();
    std::fs::write(directory.join("part.dart"), PART).unwrap();
    for level in ["-O1", "-O2", "-O4"] {
        let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(directory.join("main.dart"))
            .arg("-o")
            .arg(directory.join("main.dart.js"))
            .arg(level)
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{level}: {error}");
        let output = Command::new("node")
            .current_dir(&directory)
            .args(["-e", HOSTS])
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{level}: {error}");
        let text = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 15, "{level}: {text}");
        for line in &lines[..14] {
            assert!(
                line.ends_with(": started global 0 /app/ | timer true | part 3"),
                "{level}: {text}"
            );
        }
        assert_eq!(lines[14], "uncaught 14", "{level}: {text}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}
