//! An accessor that checks what it reads is called, or written in place with the
//! check by the SSA pipeline; the others are still written in place of their call
//! (JS336). The behaviour is the corpus's (1238).

use std::process::Command;

const SOURCE: &str = r"
class Cell<F> {
  int mark = 7;
}

class Box<T> {
  final Cell<T Function(T)> _cell;
  final Cell<T> _plain;
  Box(this._cell, this._plain);
  int get own => (this)._cell.mark;
}

class Relay {
  final Box<Object> box;
  Relay(this.box);
  int get checked => box._cell.mark;
  int get covariant => box._plain.mark;
  set covariant(int v) => box._plain.mark = v;
}

@pragma('dart2js:never-inline')
int readChecked(Relay r) => r.checked;
@pragma('dart2js:never-inline')
int readCovariant(Relay r) => r.covariant;
@pragma('dart2js:never-inline')
void writeCovariant(Relay r) => r.covariant = 3;
@pragma('dart2js:never-inline')
int readOwn(Box<Object> b) => b.own;

void main() {
  final r = Relay(Box<Object>(Cell<Object Function(Object)>(), Cell<Object>()));
  writeCovariant(r);
  print(readChecked(r) + readCovariant(r) + readOwn(r.box));
}
";

#[test]
#[ignore = "requires Dart 3.6.2"]
fn only_the_accessors_that_check_a_read_are_called() {
    let directory =
        std::env::temp_dir().join(format!("dartforge-checked-reads-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("main.dart");
    std::fs::write(&source, SOURCE).unwrap();
    // -O3 checks no such read.
    for (level, in_place) in [("-O2", false), ("-O3", true)] {
        for ssa in ["0", "1"] {
            let artifact = directory.join("main.js");
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .args([level, "--no-minify"])
                .env("DARTFORGE_JSPROD_SSA", ssa)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            let js = std::fs::read_to_string(&artifact).unwrap();
            // The field is read in the text of the function `name`.
            let reads = |name: &str, field: &str| {
                let start = js
                    .find(&format!("function {name}("))
                    .unwrap_or_else(|| panic!("{level} ssa {ssa}: no {name}"));
                let body = &js[start..];
                body[..body.find("\n}").unwrap_or(body.len())].contains(field)
            };
            let unchecked = reads("readChecked", "_cell") && !reads("readChecked", "[_as](");
            assert_eq!(unchecked, in_place, "{level} ssa {ssa}");
            assert!(reads("readCovariant", "_plain"), "{level} ssa {ssa}");
            assert!(reads("writeCovariant", "_plain"), "{level} ssa {ssa}");
            assert!(reads("readOwn", "_cell"), "{level} ssa {ssa}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
