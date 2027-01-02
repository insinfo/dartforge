//! Where the command line keeps its caches: never in the folder it runs in, nor
//! beside the program (CLI02). The executable is taken out of the Cargo folder,
//! whose builds keep theirs in it, and the user's home is a folder of the test.
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Mutex, MutexGuard};

/// One test at a time: a process that another thread starts while the executable is
/// copied keeps it open, and Linux does not run a file open for writing.
static ONE: Mutex<()> = Mutex::new(());

struct Sandbox {
    _one: MutexGuard<'static, ()>,
    root: PathBuf,
    exe: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        // A `TMPDIR` inside a Cargo folder would make the executable one of it.
        let mut temporary = std::env::temp_dir();
        if cfg!(unix) && temporary.iter().any(|part| part == "target") {
            temporary = PathBuf::from("/tmp");
        }
        let root = temporary.join(format!("df-cache-at-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["bin", "cwd", "home", "tmp", "app", "out"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        let root = dartforge_elements::config::canonicalize(&root).unwrap();
        let built = Path::new(env!("CARGO_BIN_EXE_dartforge"));
        let exe = root.join("bin").join(built.file_name().unwrap());
        if std::fs::hard_link(built, &exe).is_err() {
            std::fs::copy(built, &exe).unwrap();
        }
        let main = "void main() => print([1, 2].map((x) => x * 2).toList());\n";
        std::fs::write(root.join("app/main.dart"), main).unwrap();
        // What `compile-js` copies next to the program, which no test runs.
        std::fs::write(root.join("dart_sdk.js"), "").unwrap();
        Self { _one, root, exe }
    }

    /// The compilation of the program into `out/<out>`, run in `cwd`.
    fn command(&self, out: &str) -> Command {
        let sdk = dartforge_elements::sdk::SdkLayout::discover().expect("the Dart SDK");
        let sdk = dartforge_elements::config::canonicalize(&sdk).unwrap();
        let mut command = Command::new(&self.exe);
        command
            .args(["compile-js", "../app/main.dart", "-o"])
            .arg(self.root.join("out").join(out))
            .current_dir(self.root.join("cwd"))
            .env("DARTFORGE_SDK_LIB", sdk)
            .env("DARTFORGE_DART_SDK_JS", self.root.join("dart_sdk.js"))
            .env("HOME", self.root.join("home"))
            .env("LOCALAPPDATA", self.root.join("home"))
            .env("XDG_CACHE_HOME", self.root.join("home/xdg"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("TMP", self.root.join("tmp"))
            .env("TEMP", self.root.join("tmp"))
            .env_remove("DARTFORGE_CACHE_DIR")
            .env_remove("DARTFORGE_SDK_CACHE")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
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

    /// Nothing appeared where the user works.
    fn assert_untouched(&self) {
        assert_eq!(self.files("cwd"), Vec::<String>::new());
        assert_eq!(self.files("app"), ["main.dart"]);
    }

    /// The one analyzed SDK under `dir`, which has no unfinished file.
    fn assert_kept_in(&self, dir: &str) {
        let files = self.files(dir);
        let kept = files.iter().filter(|f| f.ends_with(".bin")).count();
        assert_eq!(kept, 1, "{files:?}");
        assert!(!files.iter().any(|f| f.contains(".bin.")), "{files:?}");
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

#[test]
fn the_cache_is_the_users_and_serves_every_folder() {
    let sandbox = Sandbox::new("user");
    success(&sandbox.command("cold").output().unwrap());
    sandbox.assert_untouched();
    sandbox.assert_kept_in("home");
    let written = sandbox.files("home");
    // The second time, and from another folder, nothing more is written.
    let mut again = sandbox.command("warm");
    success(
        &again
            .current_dir(sandbox.root.join("out"))
            .output()
            .unwrap(),
    );
    assert_eq!(sandbox.files("home"), written);
    assert_eq!(sandbox.files("tmp"), Vec::<String>::new());
    assert_eq!(sandbox.files("out/cold"), sandbox.files("out/warm"));
}

#[test]
fn the_variable_names_the_folder_unless_it_is_empty() {
    let sandbox = Sandbox::new("named");
    let given = sandbox.root.join("given");
    let mut command = sandbox.command("given");
    success(&command.env("DARTFORGE_CACHE_DIR", given).output().unwrap());
    sandbox.assert_kept_in("given");
    assert_eq!(sandbox.files("home"), Vec::<String>::new());
    let mut command = sandbox.command("empty");
    success(&command.env("DARTFORGE_CACHE_DIR", "").output().unwrap());
    sandbox.assert_kept_in("home");
    sandbox.assert_untouched();
}

#[test]
fn processes_at_once_share_an_empty_cache() {
    let sandbox = Sandbox::new("together");
    let names = ["p0", "p1", "p2", "p3"];
    let children = names.map(|name| sandbox.command(name).spawn().unwrap());
    for child in children {
        success(&child.wait_with_output().unwrap());
    }
    sandbox.assert_kept_in("home");
    sandbox.assert_untouched();
}

/// A home that does not exist, is not an absolute path or takes no files: the
/// cache goes to a folder of this user alone among the temporary files.
#[cfg(unix)]
#[test]
fn without_a_home_the_cache_is_a_private_folder() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    let sandbox = Sandbox::new("homeless");
    let temporary = sandbox.root.join("tmp");
    // A file where the folder of the user would be: not even root makes it.
    std::fs::write(sandbox.root.join("home/file"), "").unwrap();
    let file = sandbox.root.join("home/file");
    let homes = [None, Some(""), Some("home"), file.to_str()];
    for (number, home) in homes.into_iter().enumerate() {
        let mut command = sandbox.command(&format!("h{number}"));
        command.env_remove("XDG_CACHE_HOME").env_remove("HOME");
        if let Some(home) = home {
            command.env("HOME", home);
        }
        success(&command.output().unwrap());
        sandbox.assert_kept_in("tmp");
        sandbox.assert_untouched();
    }
    let owner = std::fs::metadata(&temporary).unwrap().uid();
    let private = temporary.join(format!("dartforge-cache-{owner}"));
    let mode = std::fs::metadata(&private).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    // A folder that others can write in, or a link, is not used: what is in it may
    // be of someone else.
    let elsewhere = sandbox.root.join("elsewhere");
    for linked in [false, true] {
        std::fs::remove_dir_all(&private).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();
        if linked {
            symlink(&elsewhere, &private).unwrap();
        } else {
            std::fs::create_dir(&private).unwrap();
            let open = std::fs::Permissions::from_mode(0o777);
            std::fs::set_permissions(&private, open).unwrap();
        }
        let mut command = sandbox.command("none");
        command.env_remove("XDG_CACHE_HOME").env_remove("HOME");
        success(&command.output().unwrap());
        assert_eq!(sandbox.files("tmp"), Vec::<String>::new());
        assert_eq!(sandbox.files("elsewhere"), Vec::<String>::new());
        sandbox.assert_untouched();
        if linked {
            std::fs::remove_file(&private).unwrap();
        }
    }
}
