//! Deferred imports become part files next to the main one
//! (`docs/JS-PRODUCAO-TAMANHO.md` §24): the initial file carries none of the
//! parts' code, `loadLibrary` fetches them (by `require` under Node, or
//! through the page's `self.dartDeferredLibraryLoader`, as `dart2js`), and a
//! part that cannot be fetched completes the load with a
//! `DeferredLoadException`.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "dartforge-parts-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not reserve {}: {error}", path.display()),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stdout(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

const EXPECTED: &str = "before loading: not loaded
<only-in-the-shared-part:first> hello world, only-in-part-first
true
4 5
Child(30)
<only-in-the-shared-part:second> goodbye, only-in-part-second
Other(400)
again 6
";

/// Compiles the program at `level` into `dir/main.dart.js`; the part files,
/// by name.
fn compile(dir: &Path, level: &str) -> Vec<(String, String)> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/deferred_parts");
    compile_file(dir, &[level], &source.join("main.dart"))
}

fn compile_file(dir: &Path, options: &[&str], source: &Path) -> Vec<(String, String)> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
    if let Some(sdk) = std::env::var_os("DARTFORGE_DART_SDK") {
        command.arg("--sdk").arg(PathBuf::from(sdk).join("lib"));
    }
    stdout(
        command
            .args(options)
            .arg(source)
            .arg("-o")
            .arg(dir.join("main.dart.js"))
            .output()
            .unwrap(),
    );
    let mut parts: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| {
            let name = e.ok()?.file_name().to_string_lossy().into_owned();
            name.ends_with(".part.js").then(|| {
                let text = std::fs::read_to_string(dir.join(&name)).unwrap();
                (name, text)
            })
        })
        .collect();
    parts.sort();
    parts
}

fn node(dir: &Path, args: &[&str]) -> String {
    stdout(
        Command::new("node")
            .args(args)
            .arg("main.dart.js")
            .current_dir(dir)
            .output()
            .unwrap(),
    )
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node"]
fn deferred_imports_load_their_part_files() {
    for level in ["-O1", "-O2", "-O4"] {
        let scratch = Scratch::new();
        let dir = &scratch.0;
        let parts = compile(dir, level);
        let initial = std::fs::read_to_string(dir.join("main.dart.js")).unwrap();
        // One part for each prefix and one for the library both share.
        assert_eq!(
            parts.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            [
                "main.dart.js_1.part.js",
                "main.dart.js_2.part.js",
                "main.dart.js_3.part.js"
            ],
            "{level}"
        );
        for text in [
            "only-in-part-first",
            "only-in-part-second",
            "only-in-the-shared-part",
        ] {
            assert!(
                !initial.contains(text),
                "{level}: {text} in the initial file"
            );
            assert_eq!(
                parts.iter().filter(|(_, t)| t.contains(text)).count(),
                1,
                "{level}: {text}"
            );
        }
        assert_eq!(node(dir, &[]), EXPECTED, "{level}");

        // The page's loader, as `dart2js` calls it.
        let preamble = dir.join("loader.js");
        std::fs::write(
            &preamble,
            "globalThis.self = globalThis;\n\
             self.dartDeferredLibraryLoader = function (uri, ok, fail, id) {\n\
               console.log('loader: ' + uri + ' ' + id);\n\
               try { require(require('path').join(process.cwd(), uri)); ok(); }\n\
               catch (e) { fail(e); }\n\
             };\n",
        )
        .unwrap();
        let out = node(dir, &["-r", preamble.to_str().unwrap()]);
        let loads: Vec<&str> = out.lines().filter(|l| l.starts_with("loader: ")).collect();
        assert_eq!(loads.len(), 3, "{level}: {out}");
        let program: String = out
            .lines()
            .filter(|l| !l.starts_with("loader: "))
            .map(|l| format!("{l}\n"))
            .collect();
        assert_eq!(program, EXPECTED, "{level}");

        // The part only the second prefix needs is missing.
        let (second, _) = parts
            .iter()
            .find(|(_, t)| t.contains("only-in-part-second"))
            .unwrap();
        std::fs::remove_file(dir.join(second)).unwrap();
        let failed = EXPECTED.replace(
            "<only-in-the-shared-part:second> goodbye, only-in-part-second\nOther(400)\n",
            "second: DeferredLoadException\n",
        );
        assert_eq!(node(dir, &[]), failed, "{level}");
    }
}

/// Each file uses only names of the initial file, of its own, or of a part
/// that every load of it also brings (`tests/support/part_names.mjs`), in every
/// program of the corpus with a deferred import.
#[test]
#[ignore = "requires Dart 3.6.2 and Node"]
fn every_name_of_a_part_is_loaded_with_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let checker = root.join("tests/support/part_names.mjs");
    let mut programs = vec![root.join("tests/programs/deferred_parts/main.dart")];
    let corpus = root.join("../../corpus/js");
    for entry in std::fs::read_dir(&corpus).unwrap() {
        let dir = entry.unwrap().path();
        let main = dir.join("main.dart");
        let defers = |file: &Path| {
            file.extension().is_some_and(|x| x == "dart")
                && std::fs::read_to_string(file).is_ok_and(|t| t.contains(" deferred as "))
        };
        if main.is_file()
            && std::fs::read_dir(&dir)
                .unwrap()
                .any(|f| defers(&f.unwrap().path()))
        {
            programs.push(main);
        }
    }
    programs.sort();
    // The reader of the corpus did not lose the programs.
    assert!(programs.len() >= 15, "{programs:?}");
    let mut wrong = Vec::new();
    for source in &programs {
        for level in ["-O1", "-O2"] {
            let scratch = Scratch::new();
            compile_file(&scratch.0, &[level, "--no-minify"], source);
            let output = Command::new("node")
                .arg(&checker)
                .arg(scratch.0.join("main.dart.js"))
                .output()
                .unwrap();
            if !output.status.success() {
                wrong.push(format!(
                    "{} {level}\n{}{}",
                    source.display(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The reader of the names says so when a file loses what it needs: a change to the
/// initial file of `corpus/js/1227`, and the name that it then may not find.
#[test]
#[ignore = "requires Dart 3.6.2 and Node"]
fn the_reader_of_the_names_sees_a_missing_one() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = "../../corpus/js/1227_parts_that_need_code_of_each_other/main.dart";
    let scratch = Scratch::new();
    compile_file(&scratch.0, &["-O1", "--no-minify"], &root.join(source));
    let main = scratch.0.join("main.dart.js");
    let text = std::fs::read_to_string(&main).unwrap();
    let guard = " || $__dfp";
    assert!(text.contains(guard));
    let and = |code: &str| format!("{text}\n{code}\n");
    for (changed, name) in [
        // The initial file makes an object, calls a factory, reads a lazy variable.
        (and("new L$made.WithMixin.new();"), "0: L$made.ofMixin"),
        (and("L$made.Held.new();"), "0: L$made.ofFactory"),
        (and("L$chain.Chain$lazy;"), ": L$chain.ofStatic"),
        // A test without the guard.
        (text.replace(guard, ""), "0: L$test.Kind"),
    ] {
        std::fs::write(&main, changed).unwrap();
        let output = Command::new("node")
            .arg(root.join("tests/support/part_names.mjs"))
            .arg(&main)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(1), "{name}\n{said}");
        assert!(
            said.contains(&format!("{name} is only in ")),
            "{name}\n{said}"
        );
    }
}
