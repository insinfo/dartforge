//! Valid programs that cannot be in the corpus. The front end of Dart 3.6.2 refuses
//! some of them.
#![cfg(feature = "native")]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn success(output: &Output) -> String {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

/// The executable of `source` prints `expected`, also with `--optimize`.
fn prints(source: &Path, expected: &str) {
    let sdk = PathBuf::from(std::env::var_os("DARTFORGE_DART_SDK").expect("host Dart 3.6.2 SDK"));
    let compiler = std::env::var_os("DARTFORGE_COMPILER")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_dartforge").into());
    for optimize in [false, true] {
        let executable = std::env::temp_dir().join(format!(
            "dartforge-{}-{}-{optimize}.exe",
            source.file_stem().unwrap().to_string_lossy(),
            std::process::id()
        ));
        let mut build = Command::new(&compiler);
        build
            .arg("aot")
            .arg(source)
            .arg(&executable)
            .arg("--sdk")
            .arg(sdk.join("lib"));
        if optimize {
            build.arg("--optimize");
        }
        success(&build.output().unwrap());
        let output = Command::new(&executable).output().unwrap();
        let _ = std::fs::remove_file(&executable);
        assert_eq!(success(&output), expected, "optimize={optimize}");
    }
}

#[test]
#[ignore = "requires the host Dart 3.6.2 SDK and LLVM"]
fn a_redirecting_factory_takes_the_arguments_of_an_alias() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/redirect_alias_arguments.dart");
    prints(
        &source,
        "Sub<int, void>\nSub<String, void>\nSub<int, List<int>>\nSub<Never, String>\ntrue\nfalse\n",
    );
}

/// A class inherits a generic method, and only its interface has a bound that uses the
/// class: the method checks that bound after the parameters with the keyword `covariant`.
#[test]
#[ignore = "requires the host Dart 3.6.2 SDK and LLVM"]
fn an_inherited_method_checks_the_bound_of_the_interface() {
    let source = std::env::temp_dir().join(format!("inherited-bound-{}.dart", std::process::id()));
    let program = r#"
abstract class I<T> {
  void f<S extends T>(covariant num a, T b, int c);
}

abstract class J<T> {
  void f<S extends T>(num a, num b, int c);
}

class Base {
  void f<S extends num>(num a, num b, int c) {}
}

class Made extends Base implements I<num> {}

class Only extends Base implements J<num> {}

String failing(Object? Function() f) {
  try {
    f();
    return 'ok';
  } on TypeError catch (e) {
    return '$e'.split(' of ').last;
  }
}

void main() {
  for (final dynamic o in [Base(), Made(), Only()]) {
    print([
      failing(() => o.f<String>('a', 'b', 'c')),
      failing(() => o.f<String>('a', 'b', 2)),
      failing(() => o.f<String>('a', 1, 2)),
      failing(() => o.f<String>(1, 1, 2)),
      failing(() => o.f<int>(1, 1, 2)),
      if (o is I<Object>) failing(() => o.f<String>(1, 'b', 2)),
      if (o is I<Object>) failing(() => o.f<int>(1, 1, 2)),
      if (o is J<Object>) failing(() => o.f<String>(1, 1, 2)),
      if (o is J<Object>) failing(() => o.f(1, 1, 2)),
    ].join(' '));
  }
}
"#;
    std::fs::write(&source, program).unwrap();
    prints(
        &source,
        "'S' 'S' 'S' 'S' ok\n'c' 'a' 'a' 'S' ok 'S' ok\n'a' 'a' 'a' 'S' ok 'S' 'S'\n",
    );
    let _ = std::fs::remove_file(&source);
}
