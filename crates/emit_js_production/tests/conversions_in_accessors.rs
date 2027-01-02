//! A getter that converts a `dynamic` value is called, or written in place with the
//! conversion by the SSA pipeline; the others are still written in place of their call
//! (JS250). The behaviour is the corpus's (1009, 1023).

use std::process::Command;

const SOURCE: &str = r"
class Limit {
  bool operator <(int other) => true;
}

class Box<T> {
  dynamic raw = 1;
  T plain;
  final Limit _limit = Limit();
  final int _count = 3;
  Box(this.plain);
  T get converted => raw;
  Object? get anything => raw;
  T get same => plain;
  bool get operand => _limit < raw;
  bool get number => _count < raw;
}

@pragma('dart2js:never-inline')
Object? readConverted(Box<Object?> b) => b.converted;
@pragma('dart2js:never-inline')
Object? readAnything(Box<Object?> b) => b.anything;
@pragma('dart2js:never-inline')
Object? readSame(Box<Object?> b) => b.same;
@pragma('dart2js:never-inline')
bool readOperand(Box<Object?> b) => b.operand;
@pragma('dart2js:never-inline')
bool readNumber(Box<Object?> b) => b.number;

void main() {
  final b = Box<int>(2);
  print([readConverted(b), readAnything(b), readSame(b), readOperand(b), readNumber(b)]);
}
";

#[test]
#[ignore = "requires Dart 3.6.2"]
fn only_the_getters_that_convert_a_value_are_called() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-conversions-in-accessors-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("main.dart");
    std::fs::write(&source, SOURCE).unwrap();
    // -O3 makes no implicit downcast.
    for (level, downcasts) in [("-O2", true), ("-O3", false)] {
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
            for (name, getter, converts) in [
                ("readConverted", ".converted", true),
                ("readAnything", ".anything", false),
                ("readSame", ".same", false),
                ("readOperand", ".operand", true),
                ("readNumber", ".number", false),
            ] {
                let start = js
                    .find(&format!("function {name}("))
                    .unwrap_or_else(|| panic!("{level} ssa {ssa}: no {name}"));
                let body = &js[start..];
                let body = &body[..body.find("\n}").unwrap_or(body.len())];
                let called = body.contains(getter);
                if converts && downcasts {
                    assert!(
                        called || body.contains("[_as]("),
                        "{level} ssa {ssa}: {name}"
                    );
                } else {
                    assert!(!called, "{level} ssa {ssa}: {name}");
                }
            }
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
