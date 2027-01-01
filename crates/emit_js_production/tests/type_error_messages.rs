//! The decoder of the messages of `TypeError` (`_decodeTypeError` of the patched
//! runtime) says what the `TypeErrorDecoder` of dart2js 3.6.2 says, with the real
//! messages of each engine. `type_error_messages.json` has, for each engine: its
//! messages for the nine errors that the decoder provokes, and real errors, each
//! with the answer of dart2js's decoder.

use std::path::Path;
use std::process::Command;

const RUN: &str = r#"
const fs = require('fs');
const text = fs.readFileSync(0, 'utf8');
const fail = 'fail.call(self);', start = '(() => {';
if (text.split(fail).length != 2 || !text.startsWith(start)) throw Error('another text of the decoder');
let count = 0;
for (const {engine, provoked, messages} of JSON.parse(fs.readFileSync(process.argv[1], 'utf8'))) {
  let next = 0;
  globalThis.provoke = () => { throw {message: provoked[next++]}; };
  const decode = (0, eval)(text.replace(fail, 'provoke();'));
  if (next != provoked.length) throw Error(engine + ': provoked ' + next);
  for (const [message, expected] of messages) {
    const found = JSON.stringify(decode(message));
    if (found != JSON.stringify(expected)) throw Error(engine + ': ' + JSON.stringify(message) + ' gives ' + found);
    count++;
  }
  // A search that is quadratic in the length does not end in the time of the test.
  for (const unit of ['a', '.', '\n', ...provoked]) decode(unit.repeat(2e6 / unit.length));
}
console.log(count + ' messages');
"#;

#[test]
#[ignore = "requires Node on PATH"]
fn the_messages_of_each_engine_are_read_as_in_dart2js() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let patches = std::fs::read_to_string(root.join("../emit_js/src/sdk_patches.rs")).unwrap();
    let patches = patches.replace("\r\n", "\n");
    let (_, decoder) = patches
        .split_once("final Object _decodeTypeError = JS('!', r'''")
        .expect("the decoder");
    let (decoder, _) = decoder.split_once("''');").expect("its end");
    let directory = std::env::temp_dir();
    let input = directory.join(format!("dartforge-type-errors-{}.js", std::process::id()));
    std::fs::write(&input, decoder).unwrap();
    let output = Command::new("node")
        .args(["-e", RUN])
        .arg(root.join("tests/type_error_messages.json"))
        .stdin(std::fs::File::open(&input).unwrap())
        .output()
        .unwrap();
    std::fs::remove_file(&input).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    let count: usize = text.trim().trim_end_matches(" messages").parse().unwrap();
    assert!(count > 250, "{text}");
}
