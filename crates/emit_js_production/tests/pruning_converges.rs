//! The rounds of the closed world close: a program whose rounds do not close
//! runs all the same, as a file without pruning and without the forms of the
//! profile, so its answers alone do not show it. `DARTFORGE_JSPROD_STRICT=1`
//! makes that an error; the differential harness sets it for every program of
//! the corpus.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn programs_that_wait_are_pruned() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = std::env::temp_dir().join(format!(
        "dartforge-pruning_converges-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("out.js");
    for source in [
        root.join("tests/programs/waits.dart"),
        root.join("../emit_js/tests/programs/async_state_machine.dart"),
    ] {
        let vm = Command::new("dart").arg("run").arg(&source).output();
        let vm = vm.unwrap();
        assert!(vm.status.success(), "{}", source.display());
        for level in ["-O1", "-O2", "-O4"] {
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .env("DARTFORGE_JSPROD_STRICT", "1")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{} {level}: {}",
                source.display(),
                String::from_utf8_lossy(&result.stderr)
            );
            let run = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
                String::from_utf8_lossy(&vm.stdout).replace("\r\n", "\n"),
                "{} {level}: {}",
                source.display(),
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// Every place of a program whose text goes to the file, with `#` before what may be the
/// id of a class.
#[cfg(unix)]
const TEXTS: &str = r#"
import 'dart:js_interop';
import 'late-#ge.dart' deferred as lazy;
import 'part-#ge.dart' as other;

@JS('a-#ge')
external JSAny? get global;

@JS('(#ge')
extension type Named._(JSObject _) implements JSObject {
  @JS('1#ge')
  external JSAny? get member;
  @JS('!#ge')
  external static JSAny? call();
}

extension type Plain(JSObject _) implements JSObject {}

@JS('+#ge')
extension type Tested(JSObject _) implements JSObject {}

@JSExport()
class Exported {
  @JSExport('(#ge')
  int value() => 1;
}

enum Unit {
  one('(#ge');

  const Unit(this.text);
  final String text;
}

void choose(String value) {
  switch (value) {
    case '(#ge':
      continue finish;
    finish:
    case 'done':
      print('done');
  }
}

void main(List<String> arguments) async {
  print('a #a #b #c #d #e #f #g #h #i #j #k #l #m #n #o #p #q #r #s #t #u #v #w #x #y #z');
  print('a #A #B #C #D #E #F #G #H #I #J #K #L #M #N #O #P #Q #R #S #T #U #V #W #X #Y #Z');
  print('a #_ #\$ #ge #gi #Aj ${arguments.length}#ge');
  print(const {'(#ge': Unit.one}['(#ge']!.text);
  print(const Symbol('(#ge'));
  print(const String.fromEnvironment('NAME'));
  print(global);
  print((JSObject() as Named).member);
  try {
    print(Named.call());
  } catch (_) {
    print('no such class');
  }
  print((JSObject() as JSAny).isA<Tested>());
  print(createJSInteropWrapper(Exported()).isA<JSObject>());
  print(other.name());
  print(other.Unit);
  choose('(#ge');
  assert(arguments.isEmpty && '(#ge' != '', '(#ge');
  await lazy.loadLibrary();
  print(lazy.name());
}
"#;

/// A text of the program with the form of the id of a class names none: the files have
/// the size, and close in the rounds, of those where the bar is another character.
#[cfg(unix)]
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_text_of_the_program_is_not_the_id_of_a_class() {
    let directory = std::env::temp_dir().join(format!("dartforge-texts-{}", std::process::id()));
    for level in ["-O1", "-O2", "-O4"] {
        let [
            (sizes, rounds, output),
            (other_sizes, other_rounds, other_output),
        ] = ["|", "~"].map(|bar| {
            // Each compilation has a directory of its own: none finds the parts of another.
            let directory = directory.join(format!("{level}{bar}"));
            let files = directory.join("out");
            std::fs::create_dir_all(&files).unwrap();
            let source = directory.join(format!("main-{bar}ge.dart"));
            std::fs::write(&source, TEXTS.replace('#', bar)).unwrap();
            std::fs::write(
                directory.join(format!("part-{bar}ge.dart")),
                format!("class Unit {{}}\nString name() => '({bar}ge'.trim();\n"),
            )
            .unwrap();
            std::fs::write(
                directory.join(format!("late-{bar}ge.dart")),
                format!("String name() => '({bar}ge'.trim();\n"),
            )
            .unwrap();
            let artifact = files.join("out.js");
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .arg("--enable-asserts")
                .arg(format!("-DNAME=({bar}ge"))
                .env("DARTFORGE_JSPROD_STRICT", "1")
                .output()
                .unwrap();
            let errors = String::from_utf8_lossy(&result.stderr);
            assert!(result.status.success(), "{bar} {level}: {errors}");
            let report = String::from_utf8_lossy(&result.stdout).into_owned();
            let rounds = report
                .split("; ")
                .find_map(|part| part.split_once(" round(s)"))
                .and_then(|(rounds, _)| rounds.parse::<usize>().ok())
                .unwrap_or_else(|| panic!("no rounds in {report}"));
            let run = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert!(run.status.success(), "{bar} {level}");
            let output = String::from_utf8_lossy(&run.stdout).replace(bar, "#");
            let sizes: Vec<u64> = (std::fs::read_dir(&files).unwrap())
                .map(|file| file.unwrap().metadata().unwrap().len())
                .collect();
            (sizes, rounds, output)
        });
        assert_eq!(output, other_output, "{level}");
        assert!(output.contains("(#ge"), "{level}: {output}");
        assert_eq!(rounds, other_rounds, "{level}");
        // The program and its deferred part.
        assert_eq!((sizes.len(), other_sizes.len()), (2, 2), "{level}");
        // The bars may write again the name of a class that the emission asked for.
        let [size, other_size] = [sizes, other_sizes].map(|sizes| sizes.iter().sum::<u64>());
        assert!(
            size.abs_diff(other_size) < 4096,
            "{level}: {size} and {other_size}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
