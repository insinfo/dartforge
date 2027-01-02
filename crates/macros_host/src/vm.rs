//! The **materialization** executor: runs the same macro — with our API
//! (`packages/macros`, pure Dart) — on a Dart VM, over the same `dfexec/1`
//! protocol, to write the augmentation into a file that the official SDK
//! accepts with the experimental flag (docs/MACROS-COMPATIBILIDADE.md). It is
//! the builder's path for `build_runner` and for compatibility with the
//! official toolchain. The JS compiler also uses it, by default, to run
//! applications straight from source; the D4 native executor is
//! [`crate::native`].
//!
//! The host generates the *bootstrap* (spec, "Macro execution"): a `main`
//! that imports the libraries of the applied macros and maps `uri#Class` →
//! constructor by *tear-off*, without mirrors; and a `package_config.json`
//! that is the project's own with `macros` pointing at our API.
use crate::applications::Application;
use crate::executor::DfexecExecutor;
use crate::protocol::ProcessChannel;
use dartforge_elements::user_cache::{Entry, Kept, is_key, used_in};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Where the VM and our API are.
#[derive(Debug, Clone)]
pub struct VmConfig {
    /// The `dart` executable.
    pub dart: PathBuf,
    /// The package root of our API (`packages/macros`).
    pub api: PathBuf,
    /// Where the folder with the bootstrap and the `package_config.json` goes
    /// ([`work_dir`]).
    pub work_dir: PathBuf,
}

/// Where the executors of the macros of the program `input` are kept: the `.dart_tool`
/// with its `package_config.json`, or the one beside a program without a project.
pub fn work_dir(input: &Path, project_package_config: Option<&Path>) -> PathBuf {
    let of_project = project_package_config
        .and_then(Path::parent)
        .filter(|dir| dir.ends_with(".dart_tool"));
    of_project
        .map_or_else(|| input.with_file_name(".dart_tool"), Path::to_path_buf)
        .join("dartforge/macros")
}

/// What a project keeps of its executors. The VM and `compile-native` read the files after
/// they were written, and the executable is started later, so none of the last days goes.
pub(crate) const KEPT: Kept = Kept {
    most: 8,
    rest: Duration::from_secs(7 * 24 * 60 * 60),
    name: |name| is_key(name, 16).then_some(Entry::Whole),
};

/// A name that no other compilation writes, in this process or in another, beside `path`.
pub(crate) fn unfinished(path: &Path) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}-{n}.tmp", std::process::id()));
    path.with_file_name(name)
}

/// What an executor starts from: two files of one folder.
pub(crate) struct Files {
    /// The bootstrap.
    pub main: PathBuf,
    /// The `package_config.json`.
    pub package_config: PathBuf,
}

/// Writes the bootstrap for `apps` and its `package_config.json`, in a folder of
/// `work_dir` with the name of what they say: two programs of a project, which may be
/// compiled at the same time, have the same folder only when they have the same files.
pub(crate) fn files(
    work_dir: &Path,
    api: &Path,
    apps: &[Application],
    project_package_config: Option<&Path>,
) -> Result<Files, String> {
    let main = bootstrap(apps);
    let config = package_config(project_package_config, api)?;
    let config = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    let mut key = blake3::Hasher::new();
    key.update(main.as_bytes());
    key.update(b"\0");
    key.update(config.as_bytes());
    let folder = work_dir.join(&key.finalize().to_hex()[..16]);
    let error = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::create_dir_all(&folder).map_err(|e| error(&folder, e))?;
    let write = |name: &str, text: &str| {
        let path = folder.join(name);
        let written = || std::fs::read_to_string(&path).is_ok_and(|t| t == text);
        if written() {
            used_in(&path);
            return Ok(path);
        }
        // Another compilation may read the file while this one writes it.
        let unfinished = unfinished(&path);
        let moved =
            std::fs::write(&unfinished, text).and_then(|()| std::fs::rename(&unfinished, &path));
        if let Err(e) = moved {
            let _ = std::fs::remove_file(&unfinished);
            // Windows does not replace a file that another compilation has open.
            if !written() {
                return Err(error(&path, e));
            }
        }
        KEPT.limit_in(work_dir, &path);
        Ok(path)
    };
    Ok(Files {
        main: write("bootstrap.dart", &main)?,
        package_config: write("package_config.json", &config)?,
    })
}

/// The bootstrap text for the macros of `apps`.
pub fn bootstrap(apps: &[Application]) -> String {
    let mut libraries: Vec<String> = Vec::new();
    let mut macros: Vec<(String, Vec<String>)> = Vec::new();
    for a in apps {
        let (uri, _) = a.macro_.split_once('#').unwrap_or((&a.macro_, ""));
        if !libraries.iter().any(|b| b == uri) {
            libraries.push(uri.to_string());
        }
        match macros.iter_mut().find(|(m, _)| *m == a.macro_) {
            Some((_, cs)) if !cs.contains(&a.constructor) => cs.push(a.constructor.clone()),
            Some(_) => {}
            None => macros.push((a.macro_.clone(), vec![a.constructor.clone()])),
        }
    }
    let mut s = String::from(
        "// Generated by DartForge: bootstrap of the macro executor (dfexec/1, macro.* service).\n\
         import 'package:macros/src/executor/service.dart';\n\
         import 'package:macros/src/executor/stdio_channel.dart';\n",
    );
    for (i, b) in libraries.iter().enumerate() {
        s.push_str(&format!("import '{b}' as m{i};\n"));
    }
    s.push_str("\nFuture<void> main() => serve({\n");
    for (m, constructors) in &macros {
        let (uri, class) = m.split_once('#').unwrap_or((m, ""));
        let i = libraries.iter().position(|b| b == uri).unwrap_or(0);
        s.push_str(&format!("  '{m}': {{\n"));
        for c in constructors {
            let tearoff = if c.is_empty() {
                format!("m{i}.{class}.new")
            } else {
                format!("m{i}.{class}.{c}")
            };
            let no_arguments = apps
                .iter()
                .filter(|a| a.macro_ == *m && a.constructor == *c)
                .all(|a| {
                    a.arguments
                        .get("positional")
                        .and_then(Value::as_array)
                        .is_some_and(Vec::is_empty)
                        && a.arguments
                            .get("named")
                            .and_then(Value::as_object)
                            .is_some_and(|n| n.is_empty())
                });
            if no_arguments {
                // The factory is only used as @Macro(): invoking the
                // constructor directly keeps the defaults without depending
                // on Function.apply, Symbol or Map.entries in the native
                // executor.
                s.push_str(&format!("    '{c}': (p, n) => {tearoff}(),\n"));
            } else {
                s.push_str(&format!(
                    "    '{c}': (p, n) => Function.apply({tearoff}, p, {{for (final e in n.entries) Symbol(e.key): e.value}}),\n"
                ));
            }
        }
        s.push_str("  },\n");
    }
    s.push_str("}, StdioChannel());\n");
    s
}

/// The project's `package_config.json` with `macros` replaced by our API.
pub fn package_config(project: Option<&Path>, api: &Path) -> Result<Value, String> {
    let mut cfg: Value = match project {
        Some(p) => {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let mut v = dartforge_elements::config::package_config_json(&text)
                .map_err(|e| format!("{}: {e}", p.display()))?;
            // The project's relative URIs become absolute: the new file lives
            // in another directory.
            let base = p.parent().unwrap_or(Path::new("."));
            if let Some(ps) = v.get_mut("packages").and_then(Value::as_array_mut) {
                for pk in ps.iter_mut() {
                    if let Some(r) = pk.get("rootUri").and_then(Value::as_str)
                        && let Some(abs) = dartforge_elements::config::package_folder(base, r)
                    {
                        pk["rootUri"] = json!(abs.to_string());
                    }
                }
            }
            v
        }
        None => json!({"configVersion": 2, "packages": []}),
    };
    let ps = cfg["packages"]
        .as_array_mut()
        .ok_or("package_config without 'packages'")?;
    ps.retain(|p| p["name"] != "macros" && p["name"] != "_macros");
    ps.push(json!({"name": "macros", "rootUri": file_uri(api, true), "packageUri": "lib/", "languageVersion": "3.6"}));
    // What else `dart pub get` writes, as its version, says nothing to the VM.
    Ok(json!({"configVersion": cfg["configVersion"], "packages": cfg["packages"]}))
}

fn file_uri(p: &Path, directory: bool) -> String {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut s = abs.to_string_lossy().replace('\\', "/");
    if let Some(r) = s.strip_prefix("//?/") {
        s = r.to_string();
    }
    if directory && !s.ends_with('/') {
        s.push('/');
    }
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

/// Writes the bootstrap and starts the VM with it. The channel is that of
/// any process that speaks `dfexec/1`.
pub fn start(
    cfg: &VmConfig,
    apps: &[Application],
    project_package_config: Option<&Path>,
) -> Result<DfexecExecutor<ProcessChannel>, String> {
    let files = files(&cfg.work_dir, &cfg.api, apps, project_package_config)?;
    let mut cmd = std::process::Command::new(&cfg.dart);
    cmd.arg("--enable-experiment=macros")
        .arg(format!("--packages={}", files.package_config.display()))
        .arg(&files.main);
    Ok(DfexecExecutor::new(ProcessChannel::start(cmd)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applications::{Group, Target};
    use dartforge_diagnostics::Span;

    fn application(macro_: &str) -> Application {
        Application {
            library: String::new(),
            target: Target::Library(String::new()),
            group: Group::Library,
            macro_: macro_.to_string(),
            constructor: String::new(),
            arguments: json!({"positional": [], "named": {}}),
            unit: String::new(),
            span: Span { start: 0, end: 0 },
        }
    }

    #[test]
    fn each_bootstrap_has_its_own_folder() {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join(".dart_tool/package_config.json");
        std::fs::create_dir(config.parent().unwrap()).unwrap();
        std::fs::write(&config, r#"{"configVersion": 2, "packages": []}"#).unwrap();
        let (a, b) = (
            root.path().join("bin/a.dart"),
            root.path().join("web/b.dart"),
        );
        let base = work_dir(&a, Some(&config));
        assert_eq!(base, root.path().join(".dart_tool/dartforge/macros"));
        assert_eq!(work_dir(&b, Some(&config)), base);
        // Without a project, beside the program.
        let alone = root.path().join("bin/.dart_tool/dartforge/macros");
        assert_eq!(work_dir(&a, None), alone);
        assert_eq!(work_dir(&a, Some(&root.path().join("cfg.json"))), alone);

        let api = root.path().join("macros");
        let of = |name: &str| files(&base, &api, &[application(name)], Some(&config)).unwrap();
        let hello = of("package:p/m.dart#Hello");
        let text = std::fs::read_to_string(&hello.main).unwrap();
        let bye = of("package:p/m.dart#Bye");
        assert_ne!(hello.main.parent(), bye.main.parent());
        assert_eq!(std::fs::read_to_string(&hello.main).unwrap(), text);
        assert_eq!(of("package:p/m.dart#Hello").main, hello.main);
        let entries = |dir: &Path| std::fs::read_dir(dir).unwrap().count();
        assert_eq!(entries(hello.main.parent().unwrap()), 2);
        assert_eq!(entries(&base), 2);
    }
}
