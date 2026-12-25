//! Where the command line keeps its caches: the folder it runs in and the
//! sources never receive a file (CLI02). The executable is taken out of the
//! Cargo build folder, whose caches stay in it, and the user's home is a
//! folder of the test.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Sandbox {
    root: PathBuf,
    exe: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("df-cache-at-{name}-{}", std::process::id()));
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
