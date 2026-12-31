//! Which compiled SDK a program links with (`sdk_module::ProgramClasses`). The
//! test runs again as a child process, which gets a cache of its own.

use dartforge_emit_native::{CompileOptions, DartFlags};
use std::path::{Path, PathBuf};
use std::time::Instant;

const PLAIN: &str = r#"
import 'dart:convert';
void main() => print(const AsciiCodec().encode('ab'));
"#;

/// A library before 3.0 may extend a `final` class of the SDK.
const OLD: &str = r#"
// @dart=2.19
import 'dart:convert';
class Shout extends AsciiCodec {
  const Shout();
  AsciiEncoder get encoder => const Upper();
}
class Upper extends AsciiEncoder {
  const Upper();
  convert(String s, [int start = 0, int? end]) =>
      super.convert(s.toUpperCase(), start, end);
}
void main() {
  for (final AsciiCodec codec in const [AsciiCodec(), Shout()]) {
    print(codec.encode('ab'));
  }
}
"#;

/// A library before 3.0 that does with the SDK's classes only what a newer one
/// may: it extends and mixes in `base` classes, and extends and implements open
/// ones.
const OLD_THAT_FOLLOWS: &str = r#"
// @dart=2.19
import 'dart:collection';
import 'dart:convert';
class Item extends LinkedListEntry<Item> {
  Item(this.n);
  final int n;
}
class Mixed with LinkedListEntry<Mixed> {
  int get n => 3;
}
class Items extends LinkedList<Item> {}
class Twice extends Converter<int, int> {
  const Twice();
  int convert(int x) => 2 * x;
}
class Names extends ListBase<int> {
  int get length => 2;
  set length(int n) {}
  int operator [](int i) => i;
  void operator []=(int i, int x) {}
}
class Version implements Comparable<Version> {
  int compareTo(Version other) => 0;
}
void main() {
  final items = Items()..add(Item(1))..add(Item(2));
  final mixed = LinkedList<Mixed>()..add(Mixed());
  print([for (final i in items) i.n, for (final m in mixed) m.n]);
  print([const Twice().convert(4), ...Names(), Version().compareTo(Version())]);
}
"#;

fn sdk() -> PathBuf {
    std::env::var_os("DARTFORGE_TEST_SDK_LIB")
        .or_else(|| std::env::var_os("DARTFORGE_SDK_LIB"))
        .map(PathBuf::from)
        .unwrap_or_else(|| dartforge_emit_native::dart_sdk().expect("test SDK"))
}

/// The output of `source` compiled with or without `optimize`.
fn output(dir: &Path, source: &str, optimize: bool) -> String {
    let (entry, exe, sdk) = (dir.join("main.dart"), dir.join("main.exe"), sdk());
    std::fs::write(&entry, source).unwrap();
    let program = exe.clone();
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let options = CompileOptions {
                contracts: dartforge_emit_native::contracts::ContractMode::Verify,
                sdk: Some(&sdk),
                packages: None,
                timings: false,
                optimize,
                defines: Vec::new(),
                language_version: None,
                experiments: Vec::new(),
                debug: false,
                generator: None,
                cpu: None,
            };
            let flags = if optimize {
                DartFlags::PRODUCTION
            } else {
                DartFlags::DEVELOPMENT
            };
            dartforge_emit_native::compile_with_flags(&entry, &exe, &options, flags)
                .unwrap_or_else(|e| panic!("did not compile:\n{e}"));
        })
        .unwrap()
        .join()
        .unwrap();
    let run = std::process::Command::new(program).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n")
}

#[test]
#[ignore = "compiles the source SDK three times, always cold; runs in CI"]
fn only_a_program_that_ignores_the_modifiers_gets_the_second_production_sdk() {
    const NAME: &str = "only_a_program_that_ignores_the_modifiers_gets_the_second_production_sdk";
    const CHILD: &str = "DARTFORGE_TEST_PROGRAM_CLASSES";
    let dir = tempfile::tempdir().unwrap();
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--ignored", "--nocapture"])
            .env("DARTFORGE_NATIVE_CACHE", dir.path())
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success(), "{status}");
        return;
    }
    let cache = PathBuf::from(std::env::var_os("DARTFORGE_NATIVE_CACHE").unwrap());
    let sdks = || {
        std::fs::read_dir(cache.join("sdk")).map_or(0, |entries| {
            (entries.flatten())
                .filter(|e| e.path().join("pronto").is_file())
                .count()
        })
    };
    let (plain, old) = ("[97, 98]\n", "[97, 98]\n[65, 66]\n");
    // (program, output, optimized, compiled SDKs in the cache afterwards)
    let steps = [
        ("plain program", PLAIN, plain, true, 1),
        ("plain program again", PLAIN, plain, true, 1),
        (
            "old library that follows the modifiers",
            OLD_THAT_FOLLOWS,
            "[1, 2, 3]\n[8, 0, 1, 0]\n",
            true,
            1,
        ),
        ("old library", OLD, old, true, 2),
        ("old library again", OLD, old, true, 2),
        ("plain program after it", PLAIN, plain, true, 2),
        // One development SDK for both.
        ("plain program, development", PLAIN, plain, false, 3),
        ("old library, development", OLD, old, false, 3),
    ];
    for (name, source, expected, optimize, compiled) in steps {
        let start = Instant::now();
        assert_eq!(output(dir.path(), source, optimize), expected, "{name}");
        eprintln!("{name}: {:.2?}", start.elapsed());
        assert_eq!(sdks(), compiled, "compiled SDKs after: {name}");
    }
}
