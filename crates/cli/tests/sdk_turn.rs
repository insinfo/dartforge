//! Only one process at a time generates the SDK of the native cache: several at once
//! took the memory of the machine.
#![cfg(feature = "native")]

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn compile(source: &Path, cache: &Path, executable: &Path, tell: bool) -> Child {
    Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .arg("compile-native")
        .arg(source)
        .arg("-o")
        .arg(executable)
        .env("DARTFORGE_NATIVE_CACHE", cache)
        .env("DARTFORGE_TELL_WAIT", if tell { "1" } else { "0" })
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// The directories of the cache of the SDK: those being written, and the finished ones.
fn directories(cache: &Path) -> (usize, usize) {
    let names: Vec<String> = (std::fs::read_dir(cache.join("sdk")).into_iter().flatten())
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "generating.lock")
        .collect();
    let writing = names.iter().filter(|name| name.contains('.')).count();
    (writing, names.len() - writing)
}

/// The first process dies in the middle of the generation. The two that wait for it go
/// on: one generates, the other one takes what it finds.
#[test]
#[ignore = "generates the SDK, which needs LLVM; run in CI"]
fn a_process_that_dies_gives_its_turn_to_the_next_one() {
    let root = std::env::temp_dir().join(format!("dartforge-sdk-turn-{}", std::process::id()));
    let (cache, source) = (root.join("cache"), root.join("main.dart"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(&source, "void main() => print('turn');\n").unwrap();
    let executable = |k: usize| root.join(format!("main{k}.exe"));
    let start = Instant::now();
    let wait = || {
        assert!(start.elapsed() < Duration::from_secs(1800), "too long");
        std::thread::sleep(Duration::from_millis(20));
    };

    let mut first = compile(&source, &cache, &executable(0), false);
    while directories(&cache) != (1, 0) {
        assert!(first.try_wait().unwrap().is_none(), "no SDK was generated");
        wait();
    }
    // Only the first of them says that it waits.
    let mut others = [1, 2].map(|k| compile(&source, &cache, &executable(k), k == 1));
    // Long enough for it to say so.
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until && directories(&cache) == (1, 0) {
        wait();
    }
    assert_eq!(directories(&cache), (1, 0));
    assert!(others.iter_mut().all(|c| c.try_wait().unwrap().is_none()));
    first.kill().unwrap();
    first.wait().unwrap();

    while others.iter_mut().any(|c| c.try_wait().unwrap().is_none()) {
        assert!(directories(&cache).0 <= 1, "two at the same time");
        wait();
    }
    for (k, child) in others.into_iter().enumerate() {
        let output = child.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{text}");
        let told = text.contains("Waiting for another dartforge");
        assert_eq!(told, k == 0, "{text}");
        let program = Command::new(executable(k + 1)).output().unwrap();
        assert_eq!(program.stdout.trim_ascii_end(), b"turn");
    }
    // What the dead process left is gone.
    assert_eq!(directories(&cache), (0, 1));
    std::fs::remove_dir_all(root).unwrap();
}
