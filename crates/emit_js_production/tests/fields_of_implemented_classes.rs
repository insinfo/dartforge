//! What is known of a plain field is used for the objects that have it, and only
//! for them (JS321). The behaviour is the corpus's (1193); this is the shape of the
//! output: a class that extends the one of the field keeps the reads it had.

use std::process::Command;

const SOURCE: &str = r"
class Box {
  final int held;
  int? other = 1;
  Box(this.held);
}

class Extends extends Box {
  Extends(super.held);
  int twice() => held + held;
}

abstract class Implements implements Box {
  int thrice() => held + held + held;
}

class Counter extends Implements {
  int n = 0;
  @override
  int? other;
  @override
  int get held => ++n;
}

mixin Reads on Box {
  int? readOtherBySuper() => super.other;
}

class Applies extends Box with Reads {
  Applies(super.held);
}

class Bag {
  final List<int> items = [];
}

sealed class View implements Bag {}

class Concrete extends Bag implements View {}

extension Fill on Bag {
  void fill() => this.items.add(1);
}

void main() {
  final bag = Concrete();
  bag.fill();
  bag.fill();
  print(bag.items.length);
  print(Extends(2).twice());
  print(Counter().thrice());
  print(Applies(3).readOtherBySuper());
}
";

#[test]
#[ignore = "requires Dart 3.6.2"]
fn the_objects_that_have_the_field_are_read_directly() {
    let directory =
        std::env::temp_dir().join(format!("dartforge-field-holders-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("main.dart");
    std::fs::write(&source, SOURCE).unwrap();
    for ssa in ["0", "1"] {
        let artifact = directory.join("main.js");
        let report = directory.join("report.txt");
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .args(["-O4", "--no-minify"])
            .env("DARTFORGE_JSPROD_SSA", ssa)
            .env("DARTFORGE_JSPROD_SSA_REPORT", &report)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let js = std::fs::read_to_string(&artifact).unwrap();
        // The text of the method `name`.
        let method = |name: &str| {
            let start = js
                .find(name)
                .unwrap_or_else(|| panic!("ssa {ssa}: no {name}"));
            let body = &js[start..];
            &body[..body.find("\n  }").unwrap_or(body.len())]
        };
        let reads = |name: &str| method(name).matches("this.held").count();
        assert_eq!(reads("twice("), 1, "ssa {ssa}: {}", method("twice("));
        assert_eq!(reads("thrice("), 3, "ssa {ssa}: {}", method("thrice("));
        if ssa == "1" {
            let report = std::fs::read_to_string(&report).unwrap();
            for name in ["Extends.twice", "Implements.thrice"] {
                let written =
                    (report.lines()).any(|l| l.starts_with("SSA\tok\t") && l.ends_with(name));
                assert!(written, "{name} is not of the pipeline: {report}");
            }
        }
        // No object has a sealed class: every `Bag` has the list.
        assert!(js.contains(".items.push(1)"), "ssa {ssa}: {js}");
        let up = method("readOtherBySuper(");
        assert!(up.contains("this.other"), "ssa {ssa}: {up}");
        assert!(!up.contains("super"), "ssa {ssa}: {up}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}
