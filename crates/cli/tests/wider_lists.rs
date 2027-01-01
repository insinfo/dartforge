//! `x[i] = v` and `x.add(v)` through an extension type that shows a list as one
//! of a wider element, in a statement that runs many times: every turn is a
//! `TypeError`, also inside the loops that the compiler makes faster.
#![cfg(feature = "native")]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAM: &str = r#"
extension type Plain(List<double> xs) implements List<num> {}
extension type Bools(List<bool> xs) implements List<Object?> {}
extension type Ints(List<int> xs) implements List<Object?> {}
extension type Names(List<String> xs) implements List<Object> {}

void check(String name, void Function(int) write) {
  final turns = <bool>[];
  for (var i = 0; i < 3; i++) {
    try {
      write(i);
      turns.add(true);
    } on TypeError {
      turns.add(false);
    }
  }
  print('$name $turns');
}

void fill(Plain to, int first) {
  for (var i = 0; i < to.length; i++) {
    to[i] = i + first;
  }
}

void raise(Plain to, double by) {
  for (var i = 0; i < to.length; i++) {
    to[i] += by;
  }
}

void main() {
  final plain = Plain([0.5, 1.5, 2.5]);
  final bools = Bools([true, false, true]);
  final ints = Ints([1, 2, 3]);
  final values = <Object?>['a', null, 7.5];
  check('plain', (i) => plain[i] = 1);
  check('plain boxed', (i) => plain[i] = <num>[1, 2, 3][i]);
  check('plain right', (i) => plain[i] = i + 0.25);
  check('bools', (i) => bools[i] = i);
  check('bools values', (i) => bools[i] = values[i]);
  check('ints', (i) => ints[i] = i == 1);
  check('ints values', (i) => ints[i] = values[i]);
  var caught = 0;
  for (var i = 0; i < plain.length; i++) {
    try {
      plain[i] = i;
    } on TypeError {
      caught++;
    }
  }
  print(caught);
  final names = Names(['a']);
  check('fill', (i) => fill(plain, i));
  check('raise', (i) => raise(plain, 1.0));
  check('names', (i) => names.add(i));
  check('names text', (i) => names.add('b'));
  print(names.xs);
  print('${plain.xs} ${bools.xs} ${ints.xs}');
}
"#;

const EXPECTED: &str = "plain [false, false, false]
plain boxed [false, false, false]
plain right [true, true, true]
bools [false, false, false]
bools values [false, false, false]
ints [false, false, false]
ints values [false, false, false]
3
fill [false, false, false]
raise [true, true, true]
names [false, false, false]
names text [true, true, true]
[a, b, b, b]
[3.25, 4.25, 5.25] [true, false, true] [1, 2, 3]
";

fn success(output: &Output, mode: &str) -> String {
    assert!(
        output.status.success(),
        "{mode}\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn compiler() -> Command {
    Command::new(
        std::env::var_os("DARTFORGE_COMPILER")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_dartforge").into()),
    )
}

fn sdk() -> PathBuf {
    Path::new(&std::env::var_os("DARTFORGE_DART_SDK").expect("host Dart 3.6.2 SDK")).join("lib")
}

fn program(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("dartforge-{name}-{}.dart", std::process::id()));
    std::fs::write(&path, PROGRAM).unwrap();
    path
}

#[test]
#[ignore = "requires the host Dart 3.6.2 SDK and LLVM"]
fn a_wider_list_takes_only_its_element_in_the_executable() {
    let source = program("wider-lists");
    for options in [&[][..], &["--optimize"], &["--memory=arc"]] {
        let mode = format!("{options:?}");
        let executable = source.with_extension("exe");
        let mut build = compiler();
        build.arg("aot").arg(&source).arg(&executable);
        build.arg("--sdk").arg(sdk()).args(options);
        success(&build.output().unwrap(), &mode);
        let output = Command::new(&executable).output().unwrap();
        let _ = std::fs::remove_file(&executable);
        assert_eq!(success(&output, &mode), EXPECTED, "{mode}");
    }
    let _ = std::fs::remove_file(&source);
}

#[cfg(feature = "jit")]
#[test]
#[ignore = "requires the host Dart 3.6.2 SDK and LLVM"]
fn a_wider_list_takes_only_its_element_in_the_jit() {
    let source = program("wider-lists-jit");
    let mut run = compiler();
    run.arg("run").arg(&source).arg("--sdk").arg(sdk());
    let output = run.output().unwrap();
    let _ = std::fs::remove_file(&source);
    assert_eq!(success(&output, "jit"), EXPECTED);
}
