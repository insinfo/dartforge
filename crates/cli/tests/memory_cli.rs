//! The policy is selected by the option, even with an inherited ARC environment.
#![cfg(feature = "native")]

use std::{
    path::Path,
    process::{Command, Output, Stdio},
    time::{Duration, Instant},
};

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_dartforge"));
    cmd.env("DARTFORGE_MEMORY", "arc");
    cmd
}

fn check(output: Output, expected: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        expected,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn invalid_value_is_rejected_before_loading_the_source() {
    let mut cases = vec![
        vec!["compile-native", "--memory=wrong", "missing.dart"],
        vec!["aot", "missing.dart", "missing.exe", "--memory=wrong"],
    ];
    if cfg!(feature = "jit") {
        cases.extend([
            vec!["run", "--memory=wrong", "missing.dart"],
            vec!["reload", "missing.dart", "--memory=wrong"],
        ]);
    }
    for args in cases {
        let output = cli().args(&args).output().unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("--memory=wrong: the memory policies"),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// `tests/fixtures/stack_overflow.dart`: recursion without end is a
/// `StackOverflowError` the program catches. The expected output is the VM's.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn endless_recursion_is_an_error_the_program_catches() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("tests/fixtures/stack_overflow.dart");
    let expected = std::fs::read_to_string(source.with_extension("txt")).unwrap();
    overflows(
        "overflow",
        [&source, &source],
        &expected.replace("\r\n", "\n"),
    );
}

/// The frames of our development code are larger than those of the VM, so the
/// program has a larger stack (`layout::PROGRAM_STACK`): what fits there fits here.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn a_recursion_that_fits_in_an_executable_of_the_vm_fits() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/deep_recursion.dart");
    overflows("fits", [&source, &source], &"50000 9000 value\n".repeat(2));
}

/// A recursion that calls, near any depth, functions that throw nothing and take
/// much stack: one frame of thousands of variables, larger than the slack under
/// the stack limit, and a chain of functions that is as large only as a whole.
/// Near the limit the call is a `StackOverflowError`, not the end of the process.
///
/// The production build has the largest frame that compiles there today: LLVM takes
/// over 7 GB with 16 000 live variables (N116, `docs/PENDENCIAS.md`).
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn calls_that_take_much_stack_near_the_limit_are_errors() {
    let sources = [16000, 4000].map(|variables| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/deep-{variables}-{}.dart",
            std::process::id()
        ));
        std::fs::write(&path, deep_program(variables)).unwrap();
        path
    });
    let expected: String = ["wide", "chain", "wide closure", "chain closure", "getters"]
        .map(|name| format!("{name}: StackOverflowError true 0\n"))
        .concat();
    overflows("deep", [&sources[0], &sources[1]], &expected.repeat(3));
    for source in sources {
        std::fs::remove_file(source).unwrap();
    }
}

/// The program of the test above, with a function `wide` of `variables` variables.
fn deep_program(variables: usize) -> String {
    use std::fmt::Write;
    let mut text = String::from("class Cell {\n  int v = 7;\n}\n");
    // Every variable is live until the second half, in the opposite order.
    let mut function = |name: &str, variables: usize, call: &str| {
        write!(
            text,
            "@pragma('vm:never-inline')\nint {name}(Cell c, int x) {{\n"
        )
        .unwrap();
        for k in 0..variables {
            writeln!(text, "  final a{k} = c.v + {k};\n  c.v = a{k} ^ x;").unwrap();
        }
        writeln!(text, "  var s = {call};").unwrap();
        for k in (0..variables).rev() {
            writeln!(text, "  s = s * 3 + a{k};\n  c.v = s;").unwrap();
        }
        text.push_str("  return s;\n}\n");
    };
    function("wide", variables, "x");
    for k in 0..400 {
        function(&format!("chain{k}"), 100, &format!("chain{}(c, x)", k + 1));
    }
    function("chain400", 100, "x");
    // The same chain with getters of a `dynamic` receiver, whose class the compiler
    // knows: the calls become direct (`optimize/physical_devirtualize.rs`).
    for k in 0..200 {
        write!(
            text,
            "class G{k} {{\n  int v = 7;\n  @pragma('vm:never-inline')\n  Object? get value {{\n"
        )
        .unwrap();
        for a in 0..200 {
            writeln!(text, "    final a{a} = v + {a};\n    v = a{a} ^ 5;").unwrap();
        }
        if k + 1 < 200 {
            let next = k + 1;
            writeln!(text, "    final dynamic next = G{next}();\n    next.value;").unwrap();
        }
        for a in (0..200).rev() {
            writeln!(text, "    v = v * 3 + a{a};").unwrap();
        }
        text.push_str("    return null;\n  }\n}\n");
    }
    text.insert_str(0, "import 'dart:isolate';\n");
    text.push_str(
        r#"
int wrong = 0, depth = 0;
int down(int Function(Cell, int) call, int n) {
  depth = n;
  if (n % 64 == 0 && call(Cell(), 5) != call(Cell(), 5)) wrong++;
  return down(call, n + 1) + 1;
}
int downWide(int n) {
  depth = n;
  if (n % 64 == 0 && wide(Cell(), 5) != wide(Cell(), 5)) wrong++;
  return downWide(n + 1) + 1;
}
int downChain(int n) {
  depth = n;
  if (n % 64 == 0 && chain0(Cell(), 5) != chain0(Cell(), 5)) wrong++;
  return downChain(n + 1) + 1;
}
int getters(Cell c, int x) {
  final dynamic next = G0();
  next.value;
  return x;
}
void check(String name, void Function() body) {
  try {
    body();
  } on StackOverflowError catch (e) {
    print('$name: ${e.runtimeType} ${depth > 10} $wrong');
  }
}
void all() {
  check('wide', () => downWide(0));
  check('chain', () => downChain(0));
  check('wide closure', () => down(wide, 0));
  check('chain closure', () => down(chain0, 0));
  check('getters', () => down(getters, 0));
}
void main() async {
  all();
  all();
  // Another thread, with a stack of its own.
  await Isolate.run(all);
}
"#,
    );
    text
}

/// The output of `command`, which is stopped after five minutes: the test fails with
/// what it wrote until then, and does not hold the job until the limit of the CI.
fn output_in_time(command: &mut Command) -> Output {
    let mut child = (command.stdin(Stdio::null()))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(300) {
            child.kill().unwrap();
            let mut output = child.wait_with_output().unwrap();
            output.stderr.extend(b"stopped after five minutes");
            return output;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    child.wait_with_output().unwrap()
}

/// Runs `development`, which prints `expected`, in both models of exceptions and in
/// the JIT, which has only the checked model, and `production` with `--optimize`.
fn overflows(name: &str, [development, production]: [&Path; 2], expected: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../target/{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // Every combination runs, and the failure names all that differ.
    let mut wrong = Vec::new();
    let mut compare = |name: String, output: Output| {
        let text = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
        if !output.status.success() || text != expected {
            let error = String::from_utf8_lossy(&output.stderr);
            wrong.push(format!("{name}: {}\n{text}{error}", output.status));
        }
    };
    // Reference counting has plans of its own for the exceptions by tables.
    for (memory, exceptions) in [
        ("tracing", "check"),
        ("tracing", "tables"),
        ("arc", "tables"),
    ] {
        for (source, optimize) in [(development, &[][..]), (production, &["--optimize"])] {
            let name = format!("{memory}, {exceptions}, {optimize:?}");
            let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
            let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
                .arg("compile-native")
                .arg(source)
                .args(["--memory", memory, "--exceptions", exceptions])
                .args(optimize)
                .arg("-o")
                .arg(&exe)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            compare(name, output_in_time(&mut Command::new(&exe)));
        }
    }
    if cfg!(feature = "jit") {
        let mut run = Command::new(env!("CARGO_BIN_EXE_dartforge"));
        compare(
            "JIT".into(),
            output_in_time(run.arg("run").arg(development)),
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn aot_only_enables_arc_with_an_explicit_option() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("tests/fixtures/memory_cli.dart");
    let dir = root.join(format!("../../target/memory-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for arc in [false, true] {
        let exe = dir.join(format!(
            "{}.{}",
            if arc { "arc" } else { "default" },
            if cfg!(windows) { "exe" } else { "bin" }
        ));
        let mut cmd = cli();
        cmd.arg("compile-native")
            .arg(&source)
            .arg("-o")
            .arg(&exe)
            .env("TEMP", &dir)
            .env("TMP", &dir);
        if arc {
            cmd.arg("--memory=arc");
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        check(
            Command::new(exe)
                .env("DARTFORGE_MEMORY", "arc")
                .output()
                .unwrap(),
            if arc { "1\n\n" } else { "0\n\n" },
        );
    }
}

#[cfg(feature = "jit")]
#[test]
#[ignore = "JIT and reload proof with the source-built SDK and LLVM; run in CI"]
fn jit_and_reload_select_the_policy_and_keep_the_program_arguments() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/memory_cli.dart");
    for arc in [false, true] {
        let mut run = cli();
        run.arg("run");
        if arc {
            run.arg("--memory=arc");
        }
        run.arg(&source).arg("--memory=arc");
        check(
            run.output().unwrap(),
            if arc {
                "1\n--memory=arc\n"
            } else {
                "0\n--memory=arc\n"
            },
        );
        for restart in [false, true] {
            let mut reload = cli();
            reload.arg("reload").arg(&source).arg("--once");
            if arc {
                reload.arg("--memory=arc");
            }
            if restart {
                reload.arg("--restart");
            }
            check(
                reload.output().unwrap(),
                if arc { "1\n\n" } else { "0\n\n" },
            );
        }
    }
}

/// The programs of `tests/fixtures/lengths_*.dart`: a length whose size in bytes
/// overflows gives an error, never an object smaller than its length, and a list that
/// grows while code of the program runs never shows a position without an element.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn lengths_that_overflow_never_give_a_smaller_object() {
    run_fixtures(&[
        "lengths_views",
        "lengths_padding",
        "lengths_insert_all",
        "lengths_while_reading",
    ]);
}

/// What closing or shutting down a `RawSynchronousSocket` gives is `null`, and it stays
/// so after collections.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn closing_a_synchronous_socket_gives_null() {
    run_fixtures(&["closed_socket"]);
}

/// The programs `names` of `tests/fixtures` print their `.txt` as executables of each
/// profile, with and without a collection before each allocation, and in the JIT.
fn run_fixtures(names: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join(format!("../../target/{}-{}", names[0], std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in names {
        let source = root.join(format!("tests/fixtures/{name}.dart"));
        let expected = std::fs::read_to_string(source.with_extension("txt"))
            .unwrap()
            .replace("\r\n", "\n");
        for options in [&[][..], &["--optimize"], &["--memory=arc"]] {
            let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
            let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
                .arg("compile-native")
                .arg(&source)
                .args(options)
                .arg("-o")
                .arg(&exe)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{name} {options:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            for stress in ["0", "1"] {
                let mut program = Command::new(&exe);
                check(
                    program.env("DARTFORGE_GC_STRESS", stress).output().unwrap(),
                    &expected,
                );
            }
        }
        if cfg!(feature = "jit") {
            let mut run = Command::new(env!("CARGO_BIN_EXE_dartforge"));
            check(run.arg("run").arg(&source).output().unwrap(), &expected);
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A long text that changes case and has no room for the result is an
/// `OutOfMemoryError` the program catches.
#[test]
fn a_case_conversion_without_room_is_an_error_the_program_catches() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join(format!("../../target/case-room-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("main.dart");
    std::fs::write(
        &source,
        r#"void main() {
  final text = '\u1fb3' * 20000000;
  for (final change in [(String s) => s.toUpperCase(), (String s) => s.toLowerCase()]) {
    try {
      print(change(text).length);
    } on OutOfMemoryError {
      print('OutOfMemoryError');
    } finally {
      print('after');
    }
  }
  print('\u1fb3'.toUpperCase().codeUnits);
}
"#,
    )
    .unwrap();
    let expected = "OutOfMemoryError\nafter\n20000000\nafter\n[8124]\n";
    for options in [&[][..], &["--optimize"], &["--memory=arc"]] {
        let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
        let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
            .arg("compile-native")
            .arg(&source)
            .args(options)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{options:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut program = Command::new(&exe);
        check(
            program.env("DARTFORGE_HEAP_MAX_MB", "64").output().unwrap(),
            expected,
        );
    }
    if cfg!(feature = "jit") {
        let mut run = Command::new(env!("CARGO_BIN_EXE_dartforge"));
        run.arg("run")
            .arg(&source)
            .env("DARTFORGE_HEAP_MAX_MB", "64");
        check(run.output().unwrap(), expected);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
