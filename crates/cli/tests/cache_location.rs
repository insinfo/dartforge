//! Where the command line keeps its caches: the folder it runs in and the
//! sources never receive a file (CLI02). The executable is taken out of the
//! Cargo build folder, whose caches stay in it, and the user's home is a
//! folder of the test.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The mark of the folders the program made (`cache_dir::MARK`).
const MARK: &str = "CACHEDIR.TAG";

/// The folder of temporary files, or the system's when `TMPDIR` names one inside
/// a Cargo build folder: an executable there is one of the build.
fn temporary() -> PathBuf {
    let dir = std::env::temp_dir();
    let build =
        |d: &Path| d.join("CACHEDIR.TAG").is_file() || d.file_name().is_some_and(|n| n == "target");
    if cfg!(unix) && dir.ancestors().any(build) {
        return PathBuf::from("/tmp");
    }
    dir
}

struct Sandbox {
    root: PathBuf,
    exe: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = temporary().join(format!("df-cache-at-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["bin", "cwd", "home", "tmp", "lone", "app/bin", "out"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        let root = dartforge_elements::config::canonicalize(&root).unwrap();
        let built = Path::new(env!("CARGO_BIN_EXE_dartforge"));
        let exe = root.join("bin").join(built.file_name().unwrap());
        if std::fs::hard_link(built, &exe).is_err() {
            std::fs::copy(built, &exe).unwrap();
        }
        let main = "void main() => print([1, 2].map((x) => x * 2).toList());\n";
        std::fs::write(root.join("lone/a.dart"), main).unwrap();
        std::fs::write(root.join("app/bin/main.dart"), main).unwrap();
        std::fs::write(root.join("app/pubspec.yaml"), "name: app\n").unwrap();
        std::fs::create_dir(root.join("app/.dart_tool")).unwrap();
        std::fs::write(
            root.join("app/.dart_tool/package_config.json"),
            r#"{"configVersion":2,"packages":[{"name":"app","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
        )
        .unwrap();
        Self { root, exe }
    }

    fn command(&self, options: &[&str], input: &str, out: &str) -> Command {
        let sdk = dartforge_elements::sdk::SdkLayout::discover().expect("the Dart SDK");
        let mut command = Command::new(&self.exe);
        command
            .args(options)
            .arg("compile-js")
            .arg(self.root.join(input))
            .arg("-o")
            .arg(self.root.join("out").join(out))
            .current_dir(self.root.join("cwd"))
            .env("DARTFORGE_SDK_LIB", sdk)
            .env("HOME", self.root.join("home"))
            .env("LOCALAPPDATA", self.root.join("home"))
            .env("XDG_CACHE_HOME", self.root.join("home/xdg"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("TMP", self.root.join("tmp"))
            .env("TEMP", self.root.join("tmp"))
            .env_remove("DARTFORGE_CACHE_DIR");
        command
    }

    fn compile(&self, options: &[&str], input: &str, out: &str) {
        success(&self.command(options, input, out).output().unwrap());
    }

    /// Every file under `dir`, relative to it.
    fn files(&self, dir: &str) -> Vec<String> {
        let base = self.root.join(dir);
        let mut found = Vec::new();
        let mut open = vec![base.clone()];
        while let Some(dir) = open.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    let relative = path.strip_prefix(&base).unwrap();
                    found.push(relative.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        found.sort();
        found
    }

    /// Nothing appeared where the user works, nor among the temporary files.
    fn assert_untouched(&self) {
        let nothing = Vec::<String>::new();
        assert_eq!(self.files("cwd"), nothing);
        assert_eq!(self.files("tmp"), nothing);
        assert_eq!(self.files("lone"), ["a.dart"]);
        assert_eq!(
            self.files("app"),
            [
                ".dart_tool/package_config.json",
                "bin/main.dart",
                "pubspec.yaml"
            ]
        );
    }

    fn same_output(&self, a: &str, b: &str) {
        let (a, b) = (format!("out/{a}"), format!("out/{b}"));
        assert!(!self.files(&a).is_empty());
        assert_eq!(self.files(&a), self.files(&b));
        for file in self.files(&a) {
            let read = |dir: &str| std::fs::read(self.root.join(dir).join(&file)).unwrap();
            assert!(read(&a) == read(&b), "{file} differs");
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn success(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(!stderr.contains("cache"), "{stderr}");
}

fn has_sdk(files: &[String]) -> bool {
    let sdk = |f: &String| {
        let name = f.rsplit('/').next().unwrap();
        name.starts_with("sdk-") && name.ends_with(".bin")
    };
    files.iter().filter(|f| sdk(f)).count() == 1
}

#[test]
fn the_user_cache_serves_every_project_and_nothing_appears_beside_them() {
    let sandbox = Sandbox::new("user");
    sandbox.compile(&[], "lone/a.dart", "cold");
    let written = sandbox.files("home");
    assert!(has_sdk(&written), "{written:?}");
    sandbox.assert_untouched();
    // The second time, and for another project, nothing new is written.
    sandbox.compile(&[], "lone/a.dart", "warm");
    sandbox.compile(&[], "app/bin/main.dart", "app");
    assert_eq!(sandbox.files("home"), written);
    sandbox.assert_untouched();
    sandbox.same_output("cold", "warm");
}

#[test]
fn the_option_and_the_variable_name_the_place() {
    let sandbox = Sandbox::new("named");
    let option = sandbox.root.join("option");
    sandbox.compile(
        &["--cache-dir", option.to_str().unwrap()],
        "lone/a.dart",
        "option",
    );
    assert!(has_sdk(&sandbox.files("option")));
    let output = sandbox
        .command(&[], "lone/a.dart", "variable")
        .env("DARTFORGE_CACHE_DIR", sandbox.root.join("variable"))
        .output()
        .unwrap();
    success(&output);
    assert!(has_sdk(&sandbox.files("variable")));
    assert_eq!(sandbox.files("home"), Vec::<String>::new());
    sandbox.assert_untouched();
    // Under a folder of ours, whose mark allows the later removals.
    for place in ["option", "variable"] {
        assert_eq!(names(&sandbox.root.join(place)), ["dartforge"]);
        assert!(
            sandbox
                .root
                .join(place)
                .join("dartforge")
                .join(MARK)
                .is_file()
        );
    }
    let refused = Command::new(&sandbox.exe).arg("--cache-dir").output();
    assert_eq!(refused.unwrap().status.code(), Some(64));
}

#[test]
fn processes_at_once_share_an_empty_cache() {
    let sandbox = Sandbox::new("together");
    let names = ["p0", "p1", "p2", "p3"];
    let children: Vec<_> = names
        .iter()
        .map(|name| {
            sandbox
                .command(&[], "app/bin/main.dart", name)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for child in children {
        success(&child.wait_with_output().unwrap());
    }
    for name in &names[1..] {
        sandbox.same_output(names[0], name);
    }
    let written = sandbox.files("home");
    assert!(has_sdk(&written), "{written:?}");
    assert!(
        !written.iter().any(|f| f.contains("df-tmp")),
        "temporary files left behind: {written:?}"
    );
    sandbox.assert_untouched();
}

#[test]
fn without_a_place_to_write_the_result_is_the_same() {
    let sandbox = Sandbox::new("refused");
    sandbox.compile(&[], "lone/a.dart", "cached");
    // A folder below a file cannot be created, whoever runs the test.
    let refused = sandbox.root.join("lone/a.dart/cache");
    sandbox.compile(
        &["--cache-dir", refused.to_str().unwrap()],
        "lone/a.dart",
        "uncached",
    );
    sandbox.assert_untouched();
    sandbox.same_output("cached", "uncached");
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// A file of the user's, months old like the folders above it up to `root`.
fn old_file(root: &Path, relative: &str) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, format!("mine: {relative}")).unwrap();
}

fn make_old(path: &Path) {
    // Not a year: a date before 2026 counts as one from a wrong clock, and then
    // nothing at all would be removed.
    let long = std::time::Duration::from_secs(200 * 24 * 3600);
    let metadata = std::fs::symlink_metadata(path).unwrap();
    if metadata.is_dir() {
        for name in names(path) {
            make_old(&path.join(name));
        }
    }
    if metadata.is_symlink() {
        return;
    }
    let mut options = std::fs::File::options();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_WRITE_ATTRIBUTES, FILE_FLAG_BACKUP_SEMANTICS.
        options.access_mode(0x100).custom_flags(0x0200_0000);
    }
    #[cfg(not(windows))]
    options.read(true);
    let file = options.open(path).unwrap();
    file.set_modified(std::time::SystemTime::now() - long)
        .unwrap();
}

fn link(to: &Path, at: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
    #[cfg(windows)]
    assert!(
        Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            // A `/` in a path would be an option.
            .args([at, to].map(|p| p.components().collect::<PathBuf>()))
            .output()
            .unwrap()
            .status
            .success()
    );
}

/// Every file, folder and link below `dir`, with content and date, without
/// what is in the folder `ours`.
fn snapshot(dir: &Path, ours: &Path) -> Vec<String> {
    let mut all = Vec::new();
    for name in names(dir) {
        let path = dir.join(name);
        if path == ours {
            continue;
        }
        let metadata = std::fs::symlink_metadata(&path).unwrap();
        let what = if metadata.is_symlink() {
            format!("link {:?}", std::fs::read_link(&path).unwrap())
        } else if metadata.is_dir() {
            "folder".into()
        } else {
            format!("{:?} {:?}", metadata.modified(), std::fs::read(&path))
        };
        all.push(format!("{}: {what}", path.display()));
        if metadata.is_dir() {
            all.extend(snapshot(&path, ours));
        }
    }
    all
}

/// The names this program uses, in a folder of the user's.
fn fill(dir: &Path) {
    for file in [
        "projects/novel/chapter.txt",
        "projects/0123456789abcdef/main.dart",
        "projects/0123456789abcdef/macros/0123456789abcdef/bootstrap.dart",
        "macros/0123456789abcdef/bootstrap.dart",
        "macros/keyboard.txt",
        "test-suites/0123456789abcdef0123456789abcdef/suite",
        "lsp/reference-index-0123456789abcdef.bin",
        "js-sdk-patches/0123456789abcdef-array.dart",
        "js-sdk-patches/mine.dart",
        "native/obj/tmp/build/result.txt",
        "native/obj/tmp/0123456789abcdef0123456789abcdef.1.0/x",
        "native/obj/01/0123456789abcdef0123456789abcdef.obj",
        "native/sdk/0123456789abcdef0123456789abcdef/pronto",
        "obj/tmp/build/result.txt",
        "sdk-0123456789abcdef.bin",
        "sdk-backup.bin",
        "jsprod-sdk-0123456789abcdef.bin",
        ".df-tmp-1-a-0-mine",
        ".df-tmp-notes",
    ] {
        old_file(dir, file);
    }
    for k in 0..80 {
        old_file(dir, &format!("projects/{k:016x}/pubspec.yaml"));
        old_file(dir, &format!("sdk-{k:016x}.bin"));
        old_file(dir, &format!("jsprod-sdk-{k:016x}.bin"));
    }
}

/// What the user has in the folder given to `--cache-dir` stays, whatever its
/// name and age; so does what a link there leads to.
#[test]
fn nothing_of_the_user_is_removed_from_the_given_folder() {
    let sandbox = Sandbox::new("given");
    let given = sandbox.root.join("given");
    let outside = sandbox.root.join("outside");
    fill(&given);
    // A folder with our own name, for example the sources of the compiler.
    fill(&given.join("dartforge"));
    fill(&outside);
    link(&outside, &given.join("projects/fedcba9876543210"));
    link(&outside, &given.join("dartforge/macros/fedcba9876543210"));
    make_old(&given);
    make_old(&outside);
    let ours = given.join("dartforge/dartforge");
    let before = (snapshot(&given, &ours), snapshot(&outside, &ours));
    let unchanged = |when: &str| {
        let after = (snapshot(&given, &ours), snapshot(&outside, &ours));
        for (a, b) in [(&before.0, &after.0), (&before.1, &after.1)] {
            let lost: Vec<_> = a.iter().filter(|x| !b.contains(x)).collect();
            assert!(lost.is_empty(), "{when}: {} lost: {lost:#?}", lost.len());
            assert_eq!(a.len(), b.len(), "{when}: something appeared");
        }
    };

    // A file with no package that applies a macro keeps its executor in
    // `projects/`. Here only the folder matters, not whether the macro runs.
    let macros = "macro class M { const M(); }\n@M()\nclass A {}\nvoid main() => print(A);\n";
    std::fs::write(sandbox.root.join("lone/m.dart"), macros).unwrap();
    let option = ["--cache-dir", given.to_str().unwrap()];
    for _ in 0..2 {
        sandbox
            .command(&option, "lone/m.dart", "macro")
            .arg("--enable-experiment=macros")
            .env("DARTFORGE_MACROS_API", api())
            .output()
            .unwrap();
        unchanged("lone macro");
    }
    let projects = names(&ours.join("projects"));
    assert_eq!(projects.len(), 1, "{projects:?}");
    assert!(
        ours.join("projects")
            .join(&projects[0])
            .join("macros")
            .is_dir()
    );

    // The other files of the shared folder.
    sandbox.compile(&option, "lone/a.dart", "plain");
    sandbox.compile(&option, "app/bin/main.dart", "app");
    unchanged("without macros");
    assert!(has_sdk(&sandbox.files("given/dartforge/dartforge")));
    assert!(ours.join(MARK).is_file());
    assert!(!given.join(MARK).exists() && !given.join("dartforge").join(MARK).exists());
}

/// In the user's cache folder, which nobody chose, what older versions left
/// goes when it is a month old; the rest stays, and so does everything when
/// another folder is given.
#[test]
fn what_older_versions_left_is_removed_only_from_the_default_folder() {
    let sandbox = Sandbox::new("older");
    let home = sandbox.root.join("home");
    let place = if cfg!(target_os = "macos") {
        home.join("Library/Caches/dartforge")
    } else if cfg!(windows) {
        home.join("dartforge")
    } else {
        home.join("xdg/dartforge")
    };
    let key = "0123456789abcdef".repeat(2);
    let left = [
        "lsp/reference-index-0123456789abcdef.bin".to_string(),
        format!("native/obj/01/{key}.obj"),
        format!("native/sdk/{key}/pronto"),
    ];
    let given = sandbox.root.join("given/dartforge");
    for dir in [&place, &given] {
        for file in left
            .iter()
            .map(String::as_str)
            .chain(["mine.txt", "lsp/mine.bin"])
        {
            old_file(dir, file);
        }
        make_old(dir);
    }
    let there = |dir: &Path| left.iter().filter(|f| dir.join(f).is_file()).count();
    // The sweep is once a day, when an entry is added.
    let again = |dir: &Path, options: &[&str]| {
        for _ in 0..2 {
            sandbox.compile(options, "lone/a.dart", "out");
            let ours = dir.join("dartforge");
            for name in names(&ours) {
                if name.starts_with("sdk-") {
                    std::fs::remove_file(ours.join(name)).unwrap();
                }
            }
            make_old(&ours.join(MARK));
        }
    };
    again(&place, &[]);
    assert_eq!(there(&place), 0);
    assert!(place.join("mine.txt").is_file() && place.join("lsp/mine.bin").is_file());
    let before = snapshot(&given, &given.join("dartforge"));
    again(&given, &["--cache-dir", given.to_str().unwrap()]);
    assert_eq!(before, snapshot(&given, &given.join("dartforge")));
}

/// A macro that runs: the project's `.dart_tool` takes no
/// folder, so what depends on it goes to the shared one.
#[test]
fn a_project_without_a_place_uses_the_shared_folder() {
    let dart = dartforge_elements::sdk::SdkLayout::discover()
        .and_then(|lib| Some(lib.parent()?.join("bin")))
        .map(|bin| bin.join(if cfg!(windows) { "dart.exe" } else { "dart" }))
        .expect("the Dart SDK");
    let sandbox = Sandbox::new("refused-project");
    let given = sandbox.root.join("given");
    fill(&given);
    make_old(&given);
    let ours = given.join("dartforge");
    let before = snapshot(&given, &ours);
    let app = sandbox.root.join("app");
    std::fs::write(app.join(".dart_tool/dartforge"), "not a folder").unwrap();
    let api_uri = url::Url::from_directory_path(api()).unwrap();
    std::fs::write(
        app.join(".dart_tool/package_config.json"),
        format!(
            r#"{{"configVersion":2,"packages":[{{"name":"app","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}},{{"name":"macros","rootUri":"{api_uri}","packageUri":"lib/","languageVersion":"3.6"}}]}}"#
        ),
    )
    .unwrap();
    std::fs::create_dir(app.join("lib")).unwrap();
    std::fs::write(
        app.join("lib/gives.dart"),
        "import 'package:macros/macros.dart';\n\nmacro class Gives implements ClassTypesMacro {\n  const Gives();\n  @override\n  Future<void> buildTypesForClass(\n      ClassDeclaration clazz, ClassTypeBuilder builder) async {\n    builder.declareType('Extra', DeclarationCode.fromString(\n        'class Extra { static const int value = 7; }'));\n  }\n}\n",
    )
    .unwrap();
    std::fs::write(
        app.join("lib/app.dart"),
        "import 'gives.dart';\n\n@Gives()\nclass Target {}\n\nint result() => Extra.value;\n",
    )
    .unwrap();
    std::fs::write(
        app.join("bin/main.dart"),
        "import 'package:app/app.dart';\n\nvoid main() => print(result());\n",
    )
    .unwrap();
    let output = sandbox
        .command(
            &["--cache-dir", given.to_str().unwrap()],
            "app/bin/main.dart",
            "macro",
        )
        // An experiment is for the current version: that of the package.
        .args(["--language-version", "3.6", "--enable-experiment=macros"])
        .env("DARTFORGE_MACROS_API", api())
        .env("DARTFORGE_MACROS_DART", dart)
        .output()
        .unwrap();
    success(&output);
    assert_eq!(names(&ours.join("projects")).len(), 1);
    assert_eq!(before, snapshot(&given, &ours));
}

fn api() -> PathBuf {
    dartforge_elements::config::canonicalize(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/macros"),
    )
    .unwrap()
}
