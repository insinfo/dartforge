#![cfg(feature = "jit")]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Deadline per output line. The first line only comes out after the JIT
/// compiles the program and, with a cold cache, the SDK libraries it uses:
/// on the Windows CI (2 cores, tests in parallel, empty cache) this took
/// more than 60 s. It only matters when the test fails.
const DEADLINE: Duration = Duration::from_secs(300);

/// Ends the CLI and returns its stderr. With `expected`, first waits for the
/// line that contains it (up to [`DEADLINE`]): the CLI writes the generation's
/// diagnostic right after publishing it, and the program, already running the
/// new code, may write the new output before — killing the CLI on seeing the
/// output would lose the diagnostic.
fn shut_down(child: &mut Child, expected: Option<&str>) -> String {
    let stderr = child.stderr.take().expect("stderr");
    let (tx, rx) = mpsc::channel::<String>();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut text = String::new();
    if let Some(expected) = expected {
        let deadline = Instant::now() + DEADLINE;
        while let Ok(line) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            text.push_str(&line);
            text.push('\n');
            if line.contains(expected) {
                break;
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    for line in rx {
        text.push_str(&line);
        text.push('\n');
    }
    reader.join().expect("stderr reader");
    text
}

/// Writes the fixture the way an editor does: new content into the same file,
/// with the current mtime. (`fs::copy` on Windows — `CopyFileW` — preserves
/// the source's mtime, and two fixtures of the same size, written together in
/// the checkout, would leave the file with the same signature as before.)
fn edit(source: &std::path::Path, destination: &std::path::Path) {
    let content = std::fs::read(source).expect("fixture");
    std::fs::write(destination, content).expect("edit");
}

/// The CLI with the source-built SDK library (the only mode since the
/// unified space, docs/NATIVO-ESPACO-UNIFICADO.md §4.7).
fn cli_with_sdk() -> Command {
    let dll = dartforge_emit_native::sdk_module::source_sdk_dll().expect("source-built SDK DLL");
    let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge"));
    command.env("DARTFORGE_SDK_DLL", dll);
    command
}

#[test]
#[ignore = "compiles the source-built SDK DLL; run in the sdk-fonte job of the Pesado workflow"]
fn cli_preserves_static_after_editing_the_same_dart_file() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    // One directory per test: they run in parallel in the same process, and
    // one's cleanup used to delete the other's fixture.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-cli-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_state_v1.dart"), &input);

    let mut command = cli_with_sdk();
    command
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--preserve-state")
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    // The first generation compiles the whole program (CI's `test` profile
    // is debug): the same deadline as the live test.
    let first = rx.recv_timeout(DEADLINE);
    let first_len = rx.recv_timeout(DEADLINE);
    if first.as_deref() == Ok("1") && first_len.as_deref() == Ok("1") {
        edit(&fixtures.join("reload_state_v2.dart"), &input);
    }
    let second = if first.as_deref() == Ok("1") && first_len.as_deref() == Ok("1") {
        rx.recv_timeout(Duration::from_secs(20))
    } else {
        Err(mpsc::RecvTimeoutError::Disconnected)
    };
    let second_len = if second.as_deref() == Ok("11") {
        rx.recv_timeout(Duration::from_secs(20))
    } else {
        Err(mpsc::RecvTimeoutError::Disconnected)
    };
    let stderr = shut_down(&mut child, Some("generation 2: state preserved"));
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    assert_eq!(first.as_deref(), Ok("1"), "{stderr}");
    assert_eq!(first_len.as_deref(), Ok("1"), "{stderr}");
    assert_eq!(second.as_deref(), Ok("11"), "{stderr}");
    assert_eq!(second_len.as_deref(), Ok("2"), "{stderr}");
    assert!(stderr.contains("generation 1: state preserved"), "{stderr}");
    assert!(stderr.contains("generation 2: state preserved"), "{stderr}");
}

/// Reload with the state of the unified space (docs/NATIVO-ESPACO-UNIFICADO.md
/// §5.2, item 9): the globals hold strings, compact (`<int>`, `<double>`) and
/// general lists, a closure that chains those of the previous generations, a
/// boxed `double` and a large list (with cards, §2.7) written between
/// generations; the program is reloaded three times, and each generation sees
/// the state of all the previous ones.
#[test]
#[ignore = "compiles the source-built SDK DLL; run in the sdk-fonte job of the Pesado workflow"]
fn cli_preserves_unified_space_state_across_three_reloads() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-espaco-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_espaco_v1.dart"), &input);

    let mut command = cli_with_sdk();
    command
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--preserve-state")
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    // Each generation prints one line; the next edit only after it.
    let expected_lines = [
        "v1 1 a1 1 1.5 s1 1.5 1 1",
        "v2 2 a1a2 1,2 1.5,2.5 s1,s2 2.5 3 2",
        "v3 3 a1a2a3 1,2,3 1.5,2.5,3.5 s1,s2,s3 3.5 6 3",
        "v4 4 a1a2a3a4 1,2,3,4 1.5,2.5,3.5,4.5 s1,s2,s3,s4 4.5 10 4",
    ];
    let mut seen = Vec::new();
    for (i, _) in expected_lines.iter().enumerate() {
        let deadline = if i == 0 {
            DEADLINE
        } else {
            Duration::from_secs(20)
        };
        let Ok(line) = rx.recv_timeout(deadline) else {
            break;
        };
        seen.push(line);
        if i + 1 < expected_lines.len() {
            edit(
                &fixtures.join(format!("reload_espaco_v{}.dart", i + 2)),
                &input,
            );
        }
    }
    let stderr = shut_down(&mut child, Some("generation 4: state preserved"));
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    assert_eq!(seen, expected_lines, "{stderr}");
    for g in 1..=4 {
        assert!(
            stderr.contains(&format!("generation {g}: state preserved")),
            "{stderr}"
        );
    }
}

/// Live hot reload: the edit reaches the running program (a periodic timer),
/// at the event loop's safepoint, without running `main` again, and the
/// static keeps counting.
#[test]
fn cli_reloads_the_running_program() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-vivo-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_live_v1.dart"), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    let mut lines = Vec::new();
    let mut last_v1 = None;
    let mut first_v2 = None;
    let mut edited = false;
    while let Ok(line) = rx.recv_timeout(DEADLINE) {
        lines.push(line.clone());
        if let Some(n) = line.strip_prefix("v1 ").and_then(|n| n.parse::<u32>().ok()) {
            last_v1 = Some(n);
            if n == 3 && !edited {
                edited = true;
                edit(&fixtures.join("reload_live_v2.dart"), &input);
            }
        }
        if let Some(n) = line.strip_prefix("v2 ").and_then(|n| n.parse::<u32>().ok()) {
            first_v2 = Some(n);
            break;
        }
    }
    let stderr = shut_down(
        &mut child,
        Some("generation 2: published into the running program"),
    );
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    let (Some(v1), Some(v2)) = (last_v1, first_v2) else {
        panic!("missing the two versions in the output: {lines:?}\n{stderr}");
    };
    assert_eq!(
        v2,
        v1 + 1,
        "the count continues from the live static: {lines:?}"
    );
    assert_eq!(
        lines.iter().filter(|l| *l == "main").count(),
        1,
        "main does not run again: {lines:?}"
    );
    assert!(
        stderr.contains("generation 2: published into the running program"),
        "{stderr}"
    );
}

/// An edit changes the superclass, the mixins and the interfaces of classes whose
/// objects are alive: `is`, `as`, `catch`, generic tests and the type arguments seen
/// from a superclass follow the new text, also in the code that did not change.
#[test]
fn cli_the_supertypes_of_a_live_object_follow_the_edit() {
    check_live_versions(
        "hierarchy",
        &[
            "v1 t f f f t f A added A; t f f f t f A added A; f t t f f t error error other; t f f f t f A added A; int t f 3; t t",
            "v2 f f f f f f error error other; f f f f f f error error other; f f f t f f error error other; f f f f f f error error other; int t f 0; f f",
        ],
    );
}

/// The same for the objects of a class that left the program: they follow the new
/// text of its superclasses, which may lose a supertype or gain one.
#[test]
fn cli_the_supertypes_of_a_removed_class_follow_its_superclasses() {
    check_live_versions(
        "subclasses",
        &[
            "v1 t t t t t t f f f f f f; f f f f f f t f t f t t; 1 1",
            "v2 f f t t t t f f f f f f; f f f f f f t f t f t t; 0 1",
        ],
    );
    check_live_versions(
        "supertypes",
        &[
            "v1 f f f f f f f f f f; f f f f f f f f f f; f f f f f f f f f f; 0 0",
            "v2 t t t t t t f f f f; t t t t t t f f f f; f f f f f f f f t t; 2 3",
        ],
    );
}

/// The type arguments of an object of a class that left the program: those of its
/// superclasses are the ones it was created with, and those of the interfaces and the
/// mixins of its superclasses are the ones of the new text.
#[test]
fn cli_the_type_arguments_of_a_removed_class_follow_its_superclasses() {
    check_live_versions(
        "arguments",
        &[
            "v1 t f f f f f f f f f -; t f f f f f f f f f -; f f f f f f f f t f -; f f f f f f f f t f -; f f t f f f f f f f -; f f f f t f t f f f t f; f f f f t f t f f f t f",
            "v2 f t f f f f f f f f -; f t f f f f f f f f -; f f f f f f f f f t -; f f f f f f f f f t -; f f f t f f f f f f -; f f f f t f t f f f t f; f f f f t f t f f f t f",
        ],
    );
}

/// The supertypes of an object of a class that left the program come from the last text
/// of its class and from the current text of the others: what an edit in between said
/// does not stay, nor what the `on` of a mixin that changed said.
#[test]
fn cli_the_supertypes_of_a_removed_class_do_not_depend_on_the_edits_in_between() {
    check_live_versions(
        "generations",
        &[
            "v1 t f f t f f; f f t f t t; t f f t f f; 1 0",
            "v2 3",
            "v3 t f f t f f; f f f f f t; f t f t f f; 0 1",
        ],
    );
}

/// An object has the type arguments that its superclasses had when it was created, also
/// inside a record; those created after the edit have the new ones. With the first text
/// again, a canonical constant is the first object again.
#[test]
fn cli_a_live_object_keeps_the_type_arguments_of_its_superclasses() {
    check_live_versions(
        "created",
        &[
            "v1 tfftftffff; tfftftffff; ffffffffff num int; tfftftffff; ffffffftff; fffffffftf; ffffffffft; tfftftffff; true P true true",
            "v2 tfftftffff; tfftftffff; ffffffffff num int; tfftftffff; ffffffftff; fffffffftf; ffffffffft; ftfftftfff; ftfftftfff; ftfftftfff; true P true false",
            "v3 tfftftffff; tfftftffff; ffffffffff num int; tfftftffff; ffffffftff; fffffffftf; ffffffffft; ftfftftfff; ftfftftfff; fftfffffff; fftfffffff; true P true false",
            "v4 tfftftffff; tfftftffff; ffffffffff num int; tfftftffff; ffffffftff; fffffffftf; ffffffffft; ftfftftfff; ftfftftfff; fftfffffff; tfftftffff; true P true true",
        ],
    );
}

/// The same in records that share their fields and in a long list made of records. The type
/// arguments of a mixin are those of the new text.
#[test]
fn cli_the_records_of_an_old_object_keep_its_type() {
    check_live_versions(
        "created_records",
        &[
            "v1 true false true false false true true int int true",
            "v2 true false true false false true false String String false",
            "v3 true false true false false true true int int true",
        ],
    );
}

/// The same object in an isolate created after the edit.
#[test]
fn cli_an_isolate_created_later_sees_the_type_arguments_of_an_old_object() {
    check_live_versions(
        "isolate_created",
        &[
            "v1 true false true P; true false true P",
            "v2 true false true P; false true false P",
        ],
    );
}

/// Structural reload (J03): a new class inserted before a class with a live
/// object (in name order, which used to number the classes) is accepted —
/// the same class keeps the same id in the new generation — and the live
/// object keeps its state and the members' new body.
#[test]
fn cli_reloads_with_an_inserted_class() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-classe-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_class_v1.dart"), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    let mut lines = Vec::new();
    let mut last_v1 = None;
    let mut first_v2 = None;
    let mut edited = false;
    while let Ok(line) = rx.recv_timeout(DEADLINE) {
        lines.push(line.clone());
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.as_slice() {
            ["v1", n, "z"] => {
                let n: u32 = n.parse().expect("count");
                last_v1 = Some(n);
                if n == 3 && !edited {
                    edited = true;
                    edit(&fixtures.join("reload_class_v2.dart"), &input);
                }
            }
            ["v2", ..] => {
                first_v2 = Some(line.clone());
                break;
            }
            _ => {}
        }
    }
    let stderr = shut_down(
        &mut child,
        Some("generation 2: published into the running program"),
    );
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    let (Some(v1), Some(v2)) = (last_v1, first_v2) else {
        panic!("missing the two versions in the output: {lines:?}\n{stderr}");
    };
    assert_eq!(
        v2,
        format!("v2 {} zz alfa true", v1 + 1),
        "{lines:?}\n{stderr}"
    );
    assert_eq!(
        lines.iter().filter(|l| *l == "main").count(),
        1,
        "main does not run again: {lines:?}"
    );
    assert!(
        stderr.contains("generation 2: published into the running program"),
        "{stderr}"
    );
}

/// A class that disappears in one generation and comes back in the next keeps
/// the same id (J03): its live object, held in a global, still belongs to it
/// (`z is Zeta`). The middle generation has neither the class nor the global.
#[test]
fn cli_class_that_disappears_and_returns_keeps_its_id() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-volta-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_class_v1.dart"), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    let mut lines = Vec::new();
    let mut phase = 0;
    let mut first_v2 = None;
    while let Ok(line) = rx.recv_timeout(DEADLINE) {
        lines.push(line.clone());
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.as_slice() {
            ["v1", "3", "z"] if phase == 0 => {
                phase = 1;
                edit(&fixtures.join("reload_class_removed.dart"), &input);
            }
            ["vb", ..] if phase == 1 => {
                phase = 2;
                edit(&fixtures.join("reload_class_v2.dart"), &input);
            }
            ["v2", ..] => {
                first_v2 = Some(line.clone());
                break;
            }
            _ => {}
        }
    }
    let stderr = shut_down(&mut child, None);
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    let v2 = first_v2.unwrap_or_else(|| panic!("missing v2 in the output: {lines:?}\n{stderr}"));
    assert!(
        v2.ends_with(" zz alfa true"),
        "the live object stopped being a Zeta: {v2}\n{lines:?}\n{stderr}"
    );
}

/// Reloads the running program through the fixtures `reload_<name>_v1.dart`,
/// `_v2.dart`, … and compares the first line of each version with the text of
/// the Dart VM for the same edits, with both ways to manage memory.
#[track_caller]
fn check_live_versions(name: &str, expected: &[&str]) {
    check_live_versions_with("tracing", name, expected);
    check_live_versions_with("arc", name, expected);
}

#[track_caller]
fn check_live_versions_with(memory: &str, name: &str, expected: &[&str]) {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let version = |k: usize| fixtures.join(format!("reload_{name}_v{k}.dart"));
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-{name}-{memory}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&version(1), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .arg("reload")
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .arg(format!("--memory={memory}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    let mut starts = 0;
    let mut seen = Vec::new();
    // The program prints all the time: the deadline is of each version.
    let mut deadline = Instant::now() + DEADLINE;
    while seen.len() < expected.len() && Instant::now() < deadline {
        let Ok(line) = rx.recv_timeout(DEADLINE) else {
            break;
        };
        starts += usize::from(line == "main");
        let k = seen.len() + 1;
        if line.starts_with(&format!("v{k} ")) {
            seen.push(line);
            deadline = Instant::now() + DEADLINE;
            if k < expected.len() {
                edit(&version(k + 1), &input);
            }
        }
    }
    let stderr = shut_down(&mut child, None);
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    assert_eq!(seen, expected, "{memory}\n{stderr}");
    assert_eq!(starts, 1, "{memory}: main does not run again\n{stderr}");
}

/// Live records keep their shape across three reloads whose new shapes sort
/// before the old ones: in a static, a set, a constant, a closure and another
/// isolate, and one whose shape leaves the program and comes back.
#[test]
fn cli_live_records_keep_their_shape() {
    check_live_versions(
        "records",
        &[
            "v1 (x: 1, y: two) two true {(x: 1, y: two), (0, name: zero)} | (label: l, size: 3) true true | (m: 1, n: n) true | ((c: 5, d: [6]), sum: 11) | v1 (w: w, z: 2) true true",
            "v2 (x: 1, y: two) two true {(x: 1, y: two), (0, name: zero)} | (label: l, size: 3) true true | (m: 1, n: n) false | ((c: 5, d: [6]), sum: 11) | v2 (w: w, z: 2) true true | (xy 1 two, a 1, bc 2 3, none)",
            "v3 (x: 1, y: two) two true {(x: 1, y: two), (0, name: zero)} | (label: l, size: 3) true true | (m: 1, n: n) false | ((c: 5, d: [6]), sum: 11) | v3 (w: w, z: 2) true true | (xy 1 two, a 1, aa 2, none, none)",
            "v4 (x: 1, y: two) two true {(x: 1, y: two), (0, name: zero)} | (label: l, size: 3) true true | (m: 1, n: n) true | ((c: 5, d: [6]), sum: 11) | v4 (w: w, z: 2) true true | (xy 1 two, a 1, mn 1 n)",
        ],
    );
}

/// Constants already read take the value of the new code, and live enum values
/// follow their name: position, fields and, when the value left the program,
/// the text the VM gives to it.
/// A value that comes back is another object.
#[test]
fn cli_constants_follow_the_edit() {
    check_live_versions(
        "constants",
        &[
            "v1 [a] {a: 1} k7 1-1.5 1.5 [k7, k1] k1 [k7, Size.big] [a] k7 | [a] k7 true true true | Color.red 0 true [Color.red, Color.blue] true [Color.red, Color.blue] | Size.big 1 b 2 b 2 big b | Size.last 2 last",
            "v2 [a, b] {a: 1, b: 2} k8 2-2.5 2.5 [k8, k1, k3] k2 [k8, Size.big] [a, b] k8 | [a] k7 false true true | Color.red 1 true [Color.alpha, Color.red, Color.blue] true [Color.red, Color.blue] | Size.big 2 B 20 b 2 big B | Size.last 3 last",
            "v3 [] {} k7 3-1.5 1.5 [] k3 [k7, Size.big] [] k7 | [a] k7 true true true | Color.red 1 true [Color.blue, Color.red] true [Color.red, Color.blue] | Size.big 0 B 5 b 2 big B | Size.last 1 last true",
            "v4 [c] {c: 3} K7 1-3.5 3.5 [K7] K1 [K7, Size.big] [c] K7 | [a] k7 false false true | Color.red 0 true [Color.red] true [Color.red, Color.Deleted enum value from Color] | Size.big 1 B 7 b 2 big B | Size.Deleted enum value from Size -1 Deleted enum value from Size true",
            "v5 [c] {c: 3} K8 1-3.5 3.5 [K7] K1 [K8, Size.big] [c] K8 | [a] k7 false false true | Color.red 0 true [Color.red, Color.blue] true [Color.red, Color.Deleted enum value from Color] | Size.big 1 B 7 b 2 big B | Size.Deleted enum value from Size -1 Deleted enum value from Size true false Color.blue 1",
            "v6 [c] {c: 3} K7 1-3.5 3.5 [K7, K1] K1 [K7, Size.big] [c] K7 | [a] k7 false false true | Color.red 2 true [Color.green, Color.blue, Color.red] true [Color.red, Color.Deleted enum value from Color] | Size.big 1 B 9 b 2 big B | Size.Deleted enum value from Size -1 Deleted enum value from Size true false Color.blue 1",
        ],
    );
}

/// The fields of a constant class change places: a new constant is not an old one that
/// had the same words in other fields.
#[test]
fn cli_a_constant_is_found_by_its_contents_after_a_migration() {
    check_live_versions(
        "canonical",
        &["v1 1 2 1 2 true", "v2 2 1 1 2 false", "v3 1 2 1 2 true"],
    );
}

/// A `late` field that was written stays written, and one that was not does not, when the
/// edit exchanges two, puts one before the others, in the class or in its superclass, or
/// takes one away. The one that comes back later is new.
#[test]
fn cli_late_fields_keep_their_state_when_they_move() {
    check_live_versions(
        "late_fields",
        &[
            "v1 1 two | 3 unset | unset four | 5 | 6 7",
            "v2 1 two | 3 unset | unset four | 10 unset 5 | 7",
            "v3 1 two | 3 unset | unset four | unset 5 | unset 7",
        ],
    );
}

/// A message sent before two edits of the class of its objects arrives after them, with the
/// fields of the last one.
#[test]
fn cli_a_message_that_waits_has_the_fields_of_the_new_code() {
    check_live_versions(
        "late_message",
        &[
            "v1 1 two | 3 unset | 5 six",
            "v2 z 1 two | z 3 unset | z 5 six",
            "v3 1 two c1 | 3 unset c3 | 5 six c5",
        ],
    );
}

/// An object outlives its class, which comes back with other fields: it is an object of
/// the new one, and the fields that both have keep their values.
#[test]
fn cli_a_class_that_comes_back_with_other_fields_finds_its_objects() {
    check_live_versions(
        "class_back",
        &[
            "v1 old 1 [D<int> 2]",
            "v2 2",
            "v3 true new null 1 [D<int> null 2] new null 5",
        ],
    );
}

/// The code of the earlier generations that is still alive reads the objects it always
/// read: of a value that the enum lost, and of an enum that left the program, whose
/// values also stay as they were.
#[test]
fn cli_old_code_reads_the_values_that_an_enum_lost() {
    check_live_versions(
        "enum_value_lost",
        &[
            "v1 waiting",
            "v2 [L true 1 1 -1 Deleted enum value from Side, R false 2 null 0 right, T false 3 null 1 top]",
        ],
    );
    check_live_versions(
        "enum_left",
        &[
            "v1 waiting",
            "v2 [L true 1 1 0 left, R false 2 null 1 right, T false 3 null 2 top, 0 Lone.one]",
        ],
    );
}

/// A value that comes back to its enum is another object, also twice, and the code of the
/// first generation still knows the first one.
#[test]
fn cli_an_enum_value_that_comes_back_is_another_object() {
    let old = "Side.Deleted enum value from Side";
    check_live_versions(
        "enum_value_returns",
        &[
            "v1 [Side.left, Side.right] 2",
            &format!("v2 [{old}, Side.right] 2"),
            &format!("v3 [{old}, Side.right, Side.left] false true 0"),
            &format!("v4 [{old}, Side.right, Side.left] false true 1"),
            &format!("v5 [{old}, Side.right, {old}] 3 [L, R]"),
        ],
    );
    // Also for a constant that only names the value.
    check_live_versions(
        "enum_alias",
        &[
            "v1 E.a true true",
            "v2 E.Deleted enum value from E false true",
            "v3 E.Deleted enum value from E false true",
        ],
    );
}

/// An enum that comes back finds the objects of its values, also for the old code; one
/// that is not in it any more is a deleted value.
#[test]
fn cli_an_enum_that_comes_back_finds_its_values() {
    check_live_versions(
        "enum_back",
        &[
            "v1 [E.a, E.b, E.c]",
            "v2 [E.a, E.b, E.c]",
            "v3 [E.a, E.b, E.c] 1 2 0 y true true | E.a true",
            "v4 [E.a, E.Deleted enum value from E, E.c] 1 -1 0 y true true | E.a true",
        ],
    );
}

/// The code of an earlier generation reads the constants that it was compiled with, also
/// those whose type, default value or constructor the new text changes.
#[test]
fn cli_old_code_reads_the_old_constants() {
    let old = "6 [1, 2] 2 3.0 11 [old 4 one, old 5 five] 2 3 old 3 one old 9 nine old 7 one [old 8 one] {x: old 2 one} true List<(int) => int>";
    check_live_versions(
        "old_constants",
        &[
            &format!("v1 {old}"),
            &format!(
                "v2 text [n] 4 kk [new 4 two] [3.5] 7 new 9 nine new 7 two false List<(int) => String> | {old}"
            ),
            &format!(
                "v3 5 [1, 2] 3.0 10 [old 4 one, old 5 five] old 1 one old 3 one old 9 nine old 7 one true List<(int) => int> | {old}"
            ),
        ],
    );
    // A list of the values, a name that means another constant, and a constant that the
    // other isolate has not read.
    check_live_versions(
        "enum_values",
        &[
            "v1 [E.a, E.b] 2",
            "v2 [E.c, E.b, E.d] 3 | [E.Deleted enum value from E, E.b] 2 2",
        ],
    );
    check_live_versions("constant_moves", &["v1 [2]", "v2 [1] [2] | [2]"]);
    check_live_versions("constant_sent", &["v1 P 1", "v2 P 1 P 2 P 1"]);
}

/// A value and another constant of the enum exchange their names.
#[test]
fn cli_an_enum_value_and_a_constant_exchange_their_names() {
    check_live_versions(
        "enum_value_renamed",
        &[
            "v1 [E.b, E.c] 1 1",
            "v2 [E.b, E.Deleted enum value from E] E.a 1 7",
        ],
    );
    // The old code does not run the method that took the name of the value.
    let old = "E.Deleted enum value from E";
    check_live_versions(
        "enum_value_to_method",
        &[
            "v1 [E.b, E.c]",
            &format!("v2 [E.b, {old}] a method | {old} true"),
        ],
    );
}

/// A function that left the program chooses by the value of the enum, not by the
/// index that the new text gives to it.
#[test]
fn cli_a_removed_function_still_chooses_by_the_enum_value() {
    check_live_versions("enums", &["v1 [LRT, LRT] 0", "v2 [LRT, LRT] 2"]);
}

/// An object of a class that left the program, or that stopped extending another, is
/// read and called through its own class: fields, methods, accessors, tear-offs and a
/// generic class, and in the third version a member that gives another type now and a
/// superclass that did not exist.
#[test]
fn cli_objects_of_a_class_that_left_keep_their_members() {
    check_live_versions(
        "strangers",
        &[
            "v1 [i 1121 21 true, e 1301 3 false, a 1022 3 true, a 1022 3 true] [a, 2, only, 41, 40, 40 [41, 42] 41, 51 error error 42 error]",
            "v2 [i 1133 21 true, e 1297 3 false, error error error error, a 1010 3 true] [error, 2, only, 43, 40, 42 [41, 42] 41, 51 error error 42 error]",
            "v3 [i 1133 21 error 21, e 1297 3 error 3, error error error error error, a 1010 3 5 3] [error, 2, only, 43, 40, 42 [41, 42] 41, 51 error error 42 error]",
        ],
    );
}

/// A live object keeps its members when the new text has its class and creates no
/// object of it, also those that no earlier version used.
#[test]
fn cli_objects_of_a_class_that_nothing_creates_keep_their_members() {
    check_live_versions("unmade", &["v1 [9, 2]", "v2 [9, 2]", "v3 [9, 2, 20, 90]"]);
}

/// Functions, closures and a suspended body of the first version use what the second one
/// has and does not name: also the override of a class that only the second one has.
#[test]
fn cli_old_code_runs_what_the_new_text_does_not_name() {
    check_live_versions(
        "uncited",
        &[
            "v1 8",
            "v2 1057 [tear-off 42, method 1010, getter 19, setter 9, static 37, constructor 43, extension 8, super 3]",
        ],
    );
}

/// Every call of the code of an earlier version reaches the function that the program has
/// now: here from stored closures, two bodies that were waiting (one of them a generator)
/// and a function that the new text does not change. Some functions throw only now.
#[test]
fn cli_old_code_calls_the_functions_of_the_new_text() {
    check_live_versions(
        "functions",
        &[
            "v1 21",
            "v2 2 threw new 2 | [2, threw new] [plain 2, fails caught new, finally threw new, \
             getter 2, setter 10, two levels 2, loop 30, generic 2, static 2, constructor 2, \
             factory 2, method 2, member getter 2, operator 2, call 2, text S2, equal false, \
             hash 2, extension 2, extension type 2, tear-off 2]",
        ],
    );
}

/// A `void` function that gains or loses `=> e`, `return e;` or `async`, which hand a
/// value back, is the same function for the code of the earlier versions. So is a method
/// that gains an override with a result.
#[test]
fn cli_old_code_calls_a_void_function_that_gives_a_value_now() {
    check_live_versions(
        "void",
        &[
            "v1 10",
            "v2 120 [arrow 130 130, block null 140, result 240 240, later a future 250, \
             sooner null 260, method 270 270, inherited null 271, static 281 281, \
             statement 301 301, tear-off 311 311]",
        ],
    );
}

/// Code of an earlier version over objects of the classes of the new one: what runs is
/// the member of the object, and not one that the program had when the code was written.
#[test]
fn cli_old_code_uses_the_members_of_the_new_classes() {
    check_live_versions(
        "dispatch",
        &[
            "v1 18 10",
            "v2 [method 20/101 1, interface 20/101 1, getter 20/101 1, setter 3/160 3, \
             read 101/101 3, write 4/108 4, index 20/101 1, default 20/101 1, call 20/101 1, \
             this 20/101 1, tear-off 20/101 1, chain 20/101 1, is true/101 true, as 20/101 1, \
             switch A 20/101 B, dynamic 20/101 1, cascade 220/220 6, null 20/101 1]",
        ],
    );
}

/// Code of an earlier version makes an object of the class as the program has it now,
/// with the fields that the edit brought.
#[test]
fn cli_old_code_makes_objects_of_the_new_classes() {
    check_live_versions(
        "shape",
        &[
            "v1 15",
            "v2 [create Instance of 'A', create C C 1 22 three, create G G<int> 3 [3], \
             create with mixin D 6 8 three, tear-off C C 1 22 three, mixin super 7 1, \
             mixin field 6 6, mixin write 50 50, record false false, \
             record text (1, x: 2) true, list 2, iterable 9, compare 9, same mixin super 1, \
             same mixin field 5]",
        ],
    );
    // For a constructor that left, or takes another parameter, there is no object to make.
    check_live_versions(
        "constructors",
        &[
            "v1 4 [More 1, Same 1, Arity 1, Abstract 1]",
            "v2 Abstract y 1 [NoSuchMethodError, NoSuchMethodError, NoSuchMethodError, \
             Abstract y 1]",
        ],
    );
}

/// Code of an earlier version calls a function that has another signature now: the function
/// of today runs when it serves the call, with the arguments and the result checked, and
/// the last one that served it runs when it does not (`fewer`, `more`),
/// also when a function becomes a getter or a getter a function (`called`, `read`).
#[test]
fn cli_old_code_calls_functions_with_another_signature() {
    check_live_versions(
        "signatures",
        &[
            "v1 result 1, result used 2, parameter 3, wider 3, narrower 1, optional 3, fewer 8, \
             more 3, named 3, constructor D 3, constructor optional D 1, order 12, generic 3, \
             text 3, called 1, read 1, static 1, method 1, this 1, extension 1, \
             tear-off result 1, tear-off static 1",
            "v2 result TypeError, result used TypeError, parameter TypeError, wider 13, \
             narrower 2, optional 23, fewer 8, more 3, named 43, constructor D y 3, \
             constructor optional D y 60, order 12, generic 3, text TypeError, \
             called 1, read 1, static TypeError, method TypeError, this 50, extension TypeError, \
             tear-off result TypeError, tear-off static TypeError",
        ],
    );
}

/// Closures and a suspended body of an earlier version use `super`: they reach the member
/// that the superclass has now, with its default values, and the last method it had when it
/// has none (`gone`). A field that left has no value to give (`left`).
#[test]
fn cli_old_code_uses_the_super_members_of_the_new_text() {
    check_live_versions(
        "super",
        &[
            "v1 m B.m, defaults B.defaults 1, named B.named 1, dropped B.dropped, gone B.gone, \
             required B.required 2, becomes B.becomes, getter 1, field 1, left 9, accessors 5, \
             setter B.setter 3, + B+4, generic B.generic int, tear-off B.m, toString B, kept 7, \
             mixin m B.m, mixin defaults B.defaults 1, mixin field 1, mixin kind 0, A kind S, \
             forwarded G; B.m B.defaults 1 1 1",
            "v2 m C.m, defaults B2.defaults 2, named B2.named 2 3, dropped B2.dropped, gone B.gone, \
             required NoSuchMethodError, becomes NoSuchMethodError, getter 2, field 1, \
             left NoSuchMethodError, accessors 6, setter B2.setter 3, + B2+4, \
             generic B2.generic int, tear-off C.m, toString B2, kept 7, mixin m C.m, \
             mixin defaults B2.defaults 2, mixin field 1, mixin kind 0, A kind S, \
             forwarded G2; C.m B2.defaults 2 1 2",
        ],
    );
}

/// The extension types of a closure of the first version have another representation in the
/// text of today. What the closure passes, and what it gets back, is not of the type that
/// the other side knows, and the call throws a `TypeError`. The members of the extension
/// type run the body that they had, each side goes on with its value of a variable, and a
/// type with the same representation is the same type (`number`).
#[test]
fn cli_an_extension_type_with_another_representation_is_another_type() {
    check_live_versions(
        "erased",
        &[
            "v1 f 1, g 1 1, first 1, box 1, made 1, twice 11, shown shown 1, kept 1, many 1, \
             number number 1; 1 1 1 1 1 1 11 shown 1 1 1",
            "v2 f TypeError, g TypeError, first TypeError, box TypeError, made TypeError, \
             twice 11, shown TypeError, kept 1, many 1, number number2 1; \
             a a 1 a [1] a aa shown a a a",
        ],
    );
}

/// As `cli_old_code_uses_the_super_members_of_the_new_text`, in an enum, in a mixin that a
/// class has twice, where each application has its own superclass and its own fields, and in
/// a mixin whose superclass takes less than the `on` type does.
#[test]
fn cli_old_code_uses_super_in_enums_and_in_repeated_mixins() {
    check_live_versions(
        "super_applied",
        &[
            "v1 use 0 B.m, use 1 100, use 2 B.m, use 3 100, use 4 T B.m, use 5 1, use 6 T B.m, \
             use 7 1, text Color.green, text function Color.green, index 1, label label 1, \
             hash true, equal true, W take TypeError, W take function TypeError, Z take S x, \
             Z take function (Object?) => String S y, named named Color.green, \
             sdk length 2, length 41",
            "v2 use 0 B2.m, use 1 100, use 2 B2.m, use 3 100, use 4 P.m, use 5 1, use 6 P.m, \
             use 7 1, text Color.green, text function Color.green, index 1, label label2 1, \
             hash true, equal true, W take R2 x, W take function (Object?) => String R2 y, \
             Z take S x, Z take function (Object?) => String S y, named named Color.green, \
             sdk length 2, length 42",
        ],
    );
}

/// Closures and a suspended body of an earlier version leave arguments out: the function
/// takes the default values that it has now, also when it gained an optional parameter or
/// lost the one that is left out. A call with an argument that it does not take any more
/// (`leaves 2`) runs the last version that did, and one that leaves out what is required
/// now throws (`needs`, `asks`, `must`).
#[test]
fn cli_old_code_takes_the_default_values_of_the_new_text() {
    check_live_versions(
        "defaults",
        &[
            "v1 named 1 2, one 1 5, order 1 9, positional 1 2, empty null, leaves leaves 1, \
             leaves 2 leaves 2, comes 1, more 1 2, wider 1 2, result 1, needs needs 1 1, \
             asks asks 1, static static 1, void void, must Must 1, object K a 1, \
             generic num 1 1, list [1], K K c 1, C C 4, C.at C 2, C.of of 1, D D 4, D.at D 2, \
             G [1], G.of [1], A A 4 4, X 5, T 5, T.of 1, member 3; \
             1 2 1 2 C 4 K a 1",
            "v2 named 11 12, one 11 5, order 11 9, positional 1 20, empty 5, leaves leaves, \
             leaves 2 leaves 2, comes 1 7, more 1 3 4, wider 1 3, result TypeError, \
             needs NoSuchMethodError, asks NoSuchMethodError, static NoSuchMethodError, \
             void NoSuchMethodError, must NoSuchMethodError, object K b 2, \
             generic num 1 2, list [1, 2], K K c 2, C C 40, C.at C 3, \
             C.of of 2, D D 40, D.at D 3, G [1, 1], G.of [1, 1], A A 40 40, X 6, \
             T 6, T.of 2, member 30; 11 12 1 20 C 40 K a 2",
        ],
    );
}

/// An exhaustive `switch` with an object of a class, or a value of an enum, that left
/// the program: it goes on where that is sound, and throws where the code after it counts
/// on one of the cases.
#[test]
fn cli_an_exhaustive_switch_without_the_case_of_the_object_throws() {
    check_live_versions(
        "exhaustive",
        &[
            "v1 [d, 4, 1, d, 5, 4, 4, 4, 4, d, 1]",
            "v2 [none, error, error, null, error, error, error, 1, error, null, error]",
        ],
    );
}

/// A closure keeps the code that it was created with when what it captures has
/// another type in the new text, also when only a test before it gives the type.
#[test]
fn cli_closures_keep_the_types_of_what_they_captured() {
    check_live_versions(
        "captures",
        &[
            "v1 [4, 4, 4, 4, 4, 4, 4, 4] 4 null [4, 4, 4, 4, 4]",
            "v2 [4, 4, 4, 4, 4, 4, 4, 4] 4 4 [declared, named, wrapped, named, lazily]",
        ],
    );
}

/// Structural reload (J03): a removed field, a new nullable field (before an
/// existing one) and a new `late` field with an initializer. The live object
/// migrates by name: `valor` carries on, `rotulo` is `null` and `dobro` runs
/// the initializer on first read.
#[test]
fn cli_reloads_with_changed_fields() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-campos-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_fields_v1.dart"), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    let mut lines = Vec::new();
    let mut last_v1 = None;
    let mut first_v2 = None;
    let mut edited = false;
    while let Ok(line) = rx.recv_timeout(DEADLINE) {
        lines.push(line.clone());
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.as_slice() {
            ["v1", n, "7"] => {
                let n: u32 = n.parse().expect("count");
                last_v1 = Some(n);
                if n == 3 && !edited {
                    edited = true;
                    edit(&fixtures.join("reload_fields_v2.dart"), &input);
                }
            }
            ["v2", ..] => {
                first_v2 = Some(line.clone());
                break;
            }
            _ => {}
        }
    }
    let stderr = shut_down(
        &mut child,
        Some("generation 2: published into the running program"),
    );
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    let (Some(v1), Some(v2)) = (last_v1, first_v2) else {
        panic!("missing the two versions in the output: {lines:?}\n{stderr}");
    };
    assert_eq!(
        v2,
        format!("v2 {} null true", v1 + 1),
        "{lines:?}\n{stderr}"
    );
    assert_eq!(
        lines.iter().filter(|l| *l == "main").count(),
        1,
        "main does not run again: {lines:?}"
    );
    assert!(
        stderr.contains("generation 2: published into the running program"),
        "{stderr}"
    );
}

/// A new version published at the end of an event, with finalizations ready (N280):
/// they come after it and run its code, one with an argument of a class that gained a
/// field before the one that it reads. `None` if the version arrived between an
/// event and its finalizations, when nothing was ready.
fn finalizations_across_a_reload(attempt: u32) -> Option<()> {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-finalizers-{}-{attempt}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_finalizers_v1.dart"), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    // Until the second event of the new version.
    let mut lines = Vec::new();
    let mut new_events = 0;
    while let Ok(line) = rx.recv_timeout(DEADLINE) {
        if line.starts_with("event 3 v1") {
            edit(&fixtures.join("reload_finalizers_v2.dart"), &input);
        }
        new_events += u32::from(line.starts_with("event ") && line.contains(" v2 "));
        lines.push(line);
        if new_events == 2 {
            break;
        }
    }
    let stderr = shut_down(
        &mut child,
        Some("generation 2: published into the running program"),
    );
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    assert_eq!(new_events, 2, "{lines:?}\n{stderr}");
    let last_old = lines
        .iter()
        .rposition(|l| l.starts_with("event ") && l.contains(" v1 "))
        .expect("an event of the first version");
    let n: u32 = lines[last_old]
        .split(' ')
        .nth(1)
        .and_then(|n| n.parse().ok())
        .expect("number of the event");
    let mut ready: Vec<&str> = lines[last_old + 1..]
        .iter()
        .take_while(|l| !l.starts_with("event "))
        .map(String::as_str)
        .collect();
    ready.sort_unstable();
    if ready.iter().any(|l| l.contains(" v1")) {
        return None;
    }
    assert_eq!(
        ready,
        [format!("field {n} v2 null"), format!("text {n} v2")],
        "{lines:?}\n{stderr}"
    );
    Some(())
}

#[test]
fn cli_reloads_before_the_ready_finalizations() {
    assert!(
        (0..4).any(|attempt| finalizations_across_a_reload(attempt).is_some()),
        "the finalizations ran before every publication"
    );
}

/// Structural reload (J03): the signature of a top-level function and of a
/// method changes (optional, named parameter). The functions get new stable
/// entries and the new code calls them; the live object carries on.
#[test]
fn cli_reloads_with_a_changed_signature() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/tmp-reload-assinatura-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("fixture directory");
    let input = dir.join("main.dart");
    edit(&fixtures.join("reload_signature_v1.dart"), &input);

    let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(["reload", "--enable-asserts"])
        .arg(&input)
        .arg("--interval")
        .arg("50")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI");
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let _ = tx.send(line.expect("line"));
        }
    });

    let mut lines = Vec::new();
    let mut last_v1 = None;
    let mut first_v2 = None;
    let mut edited = false;
    while let Ok(line) = rx.recv_timeout(DEADLINE) {
        lines.push(line.clone());
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.as_slice() {
            ["v1", _, n] => {
                let n: u32 = n.parse().expect("count");
                last_v1 = Some(n);
                if n == 3 && !edited {
                    edited = true;
                    edit(&fixtures.join("reload_signature_v2.dart"), &input);
                }
            }
            ["v2", ..] => {
                first_v2 = Some(line.clone());
                break;
            }
            _ => {}
        }
    }
    let stderr = shut_down(
        &mut child,
        Some("generation 2: published into the running program"),
    );
    reader.join().expect("reader");
    std::fs::remove_dir_all(&dir).expect("fixture cleanup");

    let (Some(v1), Some(v2)) = (last_v1, first_v2) else {
        panic!("missing the two versions in the output: {lines:?}\n{stderr}");
    };
    let n = v1 + 1;
    assert_eq!(v2, format!("v2 p{n} {}", 3 * n), "{lines:?}\n{stderr}");
    assert_eq!(
        lines.iter().filter(|l| *l == "main").count(),
        1,
        "main does not run again: {lines:?}"
    );
    assert!(
        stderr.contains("generation 2: published into the running program"),
        "{stderr}"
    );
}

/// A constant that the program evaluates: the new text reads the new value, and a body that
/// was waiting goes on reading its own, whatever changed what the expression means.
#[test]
fn cli_evaluated_constants_follow_the_edit() {
    check_live_versions(
        "evaluated",
        &[
            "v1 [K(1.5), K(1.5), K(true), K(int), K(true), K(true), K(int), [yes], \
             K(true), K(true)]",
            "v2 [K(3.5), K(3.5), K(false), K(String), K(false), K(false), K(String), [no], \
             K(false), K(false)] \
             [K(1.5), K(true), K(int), K(true), K(true), K(int), [yes], K(true), K(true)]",
        ],
    );
}

/// A variable that changes its type keeps the value that is of the new type, and the code of
/// the earlier versions reads and writes the same variable: here `shared` and `three` (also
/// when the type comes back), one that is `final`, `late`, static, never read or that gains
/// an initializer. `split` and `given` go to a type that their values do not fit and come
/// back. In `same`, another isolate has the same answers.
///
/// Three answers are not those of the VM, which does not check the types: a value that is
/// not of the new type stays with the old code, and the new one starts from the initializer
/// (`misfit`, and both variables in v4); an old closure that returns an `int` throws when it
/// reads 1.5; and one that reads a variable that left the program has its last value.
#[test]
fn cli_a_variable_that_changes_its_type_keeps_its_value() {
    check_live_versions(
        "variables",
        &[
            "v1 2, 2, 7, 7, 6, 5, 9, LateInitializationError, null, 1, 4, 7, 5 | same",
            "v2 [3, 3, 3, 1.5, TypeError, TypeError, 1.5] [a, 8, 8, b, 8, 9, b] [6] \
             [5, 5, 9, 9] [5, 4, 9, LateInitializationError] \
             [LateInitializationError, LateInitializationError, 7, 7, 7] [null, null] \
             [[1], 1] [4, 5, 5] | same",
            "v3 [1, 1, 2, 2] [9, 9, 10, 10] [7, 8, 8] [5, 5] | same",
            "v4 [2, x] [10, null] [8, 9, 9, 5, 5] | same",
        ],
    );
}

/// An isolate whose entry computes without reaching the event loop does not hold an edit
/// that only changes the bodies of functions: the main isolate runs the new text, and the
/// next calls of the entry reach it too. Later, in its event loop, that isolate takes an
/// edit that moves the fields of its object.
#[test]
fn cli_an_isolate_that_computes_does_not_hold_an_edit_of_bodies() {
    check_live_versions(
        "computing",
        &[
            "v1 computing 1",
            "v2 computing 2",
            "v3 ended 3, fields 1 2",
            "v4 ended 4, fields 1 2",
        ],
    );
}

/// An edit that would leave a value where the new code reads another type does not go in:
/// the CLI says what changed and where, and the program goes on with its state. The next
/// edit, without those changes, goes in.
#[test]
fn cli_an_edit_that_needs_a_restart_does_not_go_in() {
    for memory in ["tracing", "arc"] {
        let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let version = |k: usize| fixtures.join(format!("reload_restart_v{k}.dart"));
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/tmp-reload-restart-{memory}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("fixture directory");
        let input = dir.join("main.dart");
        edit(&version(1), &input);
        let mut child = Command::new(env!("CARGO_BIN_EXE_dartforge"))
            .arg("reload")
            .arg(&input)
            .args(["--interval", "50"])
            .arg(format!("--memory={memory}"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("CLI");
        let (tx, rx) = mpsc::channel();
        let mut readers = Vec::new();
        let stdout = child.stdout.take().expect("stdout");
        let stderr = child.stderr.take().expect("stderr");
        let sources: [Box<dyn std::io::Read + Send>; 2] = [Box::new(stdout), Box::new(stderr)];
        for source in sources {
            let tx = tx.clone();
            readers.push(std::thread::spawn(move || {
                for line in BufReader::new(source).lines() {
                    let Ok(line) = line else { break };
                    if tx.send(line).is_err() {
                        break;
                    }
                }
            }));
        }
        drop(tx);

        // The program prints all the time: the deadline is of each step.
        let (mut lines, mut step) = (Vec::new(), 1);
        let mut deadline = Instant::now() + DEADLINE;
        while Instant::now() < deadline
            && let Ok(line) = rx.recv_timeout(DEADLINE)
        {
            let next = match step {
                1 => line.starts_with("v1 "),
                2 => line.contains("the running version carries on as it was"),
                _ => line.starts_with("v3 "),
            };
            if lines.last() != Some(&line) {
                lines.push(line);
            }
            if next {
                step += 1;
                if step > 3 {
                    break;
                }
                edit(&version(step), &input);
                deadline = Instant::now() + DEADLINE;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        drop(rx);
        for reader in readers {
            reader.join().expect("reader");
        }
        std::fs::remove_dir_all(&dir).expect("fixture cleanup");

        let text = lines.join("\n");
        let count = |wanted: &str| lines.iter().filter(|l| l.as_str() == wanted).count();
        assert_eq!(
            count("main"),
            1,
            "{memory}: main does not run again\n{text}"
        );
        assert!(
            !lines.iter().any(|l| l.starts_with("v2 ")),
            "{memory}\n{text}"
        );
        assert!(count("v1 41 8 true") >= 1, "{memory}\n{text}");
        assert_eq!(count("v3 42 9 true"), 1, "{memory}\n{text}");
        for change in [
            "main.dart:3: `E` was an enum and is a class now",
            "main.dart:8: `G` changed its number of type parameters from 1 to 2",
            "main.dart:18: the type arguments of the superclass give `P.v` another type (S<int> to S<String>)",
        ] {
            assert!(
                lines.iter().any(|l| l.ends_with(change)),
                "{memory}: {change}\n{text}"
            );
        }
    }
}
