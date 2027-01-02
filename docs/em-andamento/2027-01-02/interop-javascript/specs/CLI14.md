# CLI14 (#635): a pasta do executor das macros

Regra: **o executor de um programa com macros fica no `.dart_tool` do projeto, numa pasta com o nome do que ele importa; dois programas só usam a mesma pasta quando os arquivos dela são iguais.**

## 1. Causa provada
`emit_js/src/lib.rs` 1337–1344 e `cli/src/macros.rs` 142–152 e 162–167 (main e6bc84eea; iguais em 22e12c9ca) põem `bootstrap.dart` e `package_config.json` em `<pasta do arquivo de entrada>/.dart_tool/dartforge/macros`. `macros_host/src/vm.rs` 145–155 escreve os dois por cima do que houver, sem troca de nome, e só depois a VM os lê; `native.rs` 62–76 faz o mesmo, e 112–121 apaga os `executor-*` de outra chave. Daí:
1. dois programas da mesma pasta, compilados ao mesmo tempo, trocam o `bootstrap.dart` um do outro;
2. com o executor nativo, um programa apaga o executável do outro, e cada compilação refaz o seu;
3. aparece um `.dart_tool` em cada pasta com um programa (`web/`, `bin/`, `test/`), fora do do projeto.

Rodado com o binário publicado bc56af415 (`h7/cli14/race.sh`): `web/a.dart` usa a macro `Extra`, `web/b.dart` usa a `Other`, e a VM de `a` demora a começar (`slowdart.sh`, 6 s). Um depois do outro: `4:6` e `4:8`, certos. `b` enquanto `a` começa: `b` certo, e `a` é recusado, programa válido:
```
error: package:p/a.dart: application of @Extra: executor: macro package:p/extra.dart#Extra (constructor "") is not in the bootstrap at bytes 22..30
```
O `.dart_tool` apareceu em `p/web/`.

## 2. Oficial
As macros do SDK 3.6.2 não pedem uma pasta ao usuário, e o executor em arquivo é nosso: não há lugar oficial para copiar. O que as ferramentas do SDK e de pacotes geram para um projeto fica no `.dart_tool` que tem o `package_config.json`, em subpasta da ferramenta (`.dart_tool/pub`, `.dart_tool/build`, e o nosso `dartforge build`).

## 3. Onde vale e onde não
| `package_config.json` | Pasta |
|---|---|
| `<projeto>/.dart_tool/package_config.json`, achado ou dado | `<projeto>/.dart_tool/dartforge/macros/<16 hex>/` |
| dado com outro nome de pasta | ao lado do programa, como hoje, com `<16 hex>` |
| nenhum | idem |
Chave: blake3 do texto do bootstrap e do `package_config.json` gerado, que passa a ter só `configVersion` e `packages`. Mesmos dois textos, mesma pasta: nada a trocar.
Executor nativo: as pastas ficam em `native/`, e o executável direto em `native/executor-<chave>`, como hoje. A chave dele (`cache_key`: compilador, SDK, caminho e texto de cada arquivo carregado) deixa de contar o caminho do bootstrap, só o texto. Assim um `dart pub add` de um pacote que nenhuma macro usa muda a pasta e não recompila o executor. Um executável de outra chave não é mais apagado na hora: pode ser de outro programa, ou estar para começar.
Ficam 8 pastas e 8 executáveis, os últimos usados, e nada sai antes de 7 dias sem uso, porque a VM e o `compile-native` leem depois. Cada uso renova a data do arquivo (no máximo uma vez por dia), e a de uma pasta é a do arquivo mais novo dela (`last_use`). Os arquivos antigos, na raiz da pasta, não têm nome de chave e ficam: são do usuário apagar.
Não muda: `dartforge build` (`crates/build`), que já usa o `.dart_tool` do projeto e tem um só executor por projeto.

## 4. Lugares
Os do diff. Quem usa `VmConfig`/`NativeConfig`: `emit_js`, `cli/src/macros.rs` e três testes (`json_codable.rs` 273 e 335, `measurement.rs` 71), que passam uma pasta própria e continuam iguais: a segunda compilação devolve o mesmo executável. `git grep dartforge/macros`: os dois chamadores, `scripts/probe-macros-aot.ps1` (ajustado) e dois documentos (ajustados). O `.gitignore` que o `dart create` faz já cobre `.dart_tool`.
Não toca: `effects.tsv`, `ownership.tsv`, `selected_sdk_manifest.json`, `sdk_patches.rs`, `production_levels.tsv`, modos de memória, AOT, JIT, `--optimize`, texto do JS. Programa sem macro não passa por aqui.
Windows: `rename` não troca um arquivo aberto por outro processo; se o texto que está lá é o certo, ou o executável existe, a falha não é erro.

APIs usadas (main e6bc84eea): `Kept`, `Entry`, `is_key`, `limit_at`, `date` (`elements/src/user_cache.rs` 13, 21, 32, 100, 59); `package_config` e `bootstrap` (`macros_host/src/vm.rs` 97 e 32); `Application` (`applications.rs` 53); `PackageConfig::discover` (`elements::config`).

## 5. Previsto
`race.sh` com o compilador novo: `4:6` e `4:8` nas duas rodadas, nenhum `.dart_tool` em `p/web`, duas pastas em `p/.dart_tool/dartforge/macros`. Teste novo `each_bootstrap_has_its_own_folder`; os do crate, iguais. Tempo: uma leitura a mais de cada arquivo e uma listagem só quando algo é escrito.

## 6. Teste de mesa
`a` e `b` ao mesmo tempo: textos diferentes, chaves diferentes, nenhum arquivo em comum. Dois processos com o mesmo programa: cada um escreve no seu `.<pid>-<n>.tmp` e troca o nome; o segundo troca por texto igual, ou no Windows falha e confere o texto. Executor nativo, dois processos: dois provisórios com nomes diferentes (processo e contador), o segundo nome vence ou é dispensado.
Macro editada entre duas compilações: mesma pasta, executável de chave nova; o antigo fica até o limite.
`dart pub get` de outra versão, sem pacote novo: mesmos dois textos.

Os quatro motivos de recusa: nenhum teste antigo muda; o erro de escrita continua erro, e só é dispensado depois de conferir o conteúdo; nenhuma condição é apertada; a regra vale para todo programa com macro, e não para o caso da issue.

## 7. Discussão
Uma revisão (sonnet). Confirmou a causa. Objeções:
| Objeção | Resposta |
|---|---|
| `dart pub add` muda o `package_config.json`, a pasta e o executável: recompila o executor nativo, o que hoje não acontece | Aceita. O executável saiu da pasta da chave e a chave dele não conta o caminho do bootstrap; o `package_config.json` gerado só leva `configVersion` e `packages` |
| A limpeza ainda apaga o executável de outro compilador ou de outra versão da macro, entre `compile` e o início | Aceita. Nenhum executável sai antes de 7 dias sem uso |
| Duas threads do mesmo processo usam o mesmo `.tmp` | Aceita, embora nenhum chamador faça isso: um contador junto do número do processo |
| `used_in` data o arquivo, e o limite olha a pasta | Não procede: `last_use` (`user_cache.rs` 71) usa a data do arquivo mais novo da pasta; o teste `the_last_used_entries_stay_and_only_ours_go` cobre. A cópia que o revisor leu é anterior a esse arquivo |
| Num workspace todos os pacotes dividem as 8 pastas | É assim; quem passa de 8 só perde o que não usa há 7 dias |
| Caminho com `..` dá outra pasta | Só custa uma pasta a mais; o executável muda de chave só se o caminho de um arquivo carregado mudar, como hoje |

Nada disto foi compilado: diff fora do main. `rustfmt` e `names.py` limpos.

```diff
diff --git a/crates/cli/src/macros.rs b/crates/cli/src/macros.rs
index e7a2d009a..b830f73d8 100644
--- a/crates/cli/src/macros.rs
+++ b/crates/cli/src/macros.rs
@@ -132,6 +132,7 @@ pub fn run(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error::Error>
     if native && dart.is_some() {
         return Err("use --dart or --native, not both".into());
     }
+    let work_dir = dartforge_macros_host::vm::work_dir(&input, packages.as_deref());
     let mut executor: Box<dyn MacroExecutor> = match &dart {
         None if native => {
             if !cfg!(feature = "native") {
@@ -139,16 +140,11 @@ pub fn run(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error::Error>
             }
             let api =
                 find_api(api).ok_or("the macro API (packages/macros) was not found: use --api")?;
-            let root = input.parent().unwrap_or(Path::new("."));
             let cfg = dartforge_macros_host::native::NativeConfig {
                 compiler: std::env::current_exe()?,
                 sdk_lib: sdk.root.clone(),
                 api,
-                work_dir: root
-                    .join(".dart_tool")
-                    .join("dartforge")
-                    .join("macros")
-                    .join("native"),
+                work_dir: work_dir.join("native"),
             };
             Box::new(dartforge_macros_host::native::start(
                 &cfg,
@@ -159,11 +155,10 @@ pub fn run(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error::Error>
         Some(d) => {
             let api =
                 find_api(api).ok_or("the macro API (packages/macros) was not found: use --api")?;
-            let root = input.parent().unwrap_or(Path::new("."));
             let cfg = dartforge_macros_host::vm::VmConfig {
                 dart: d.clone(),
                 api,
-                work_dir: root.join(".dart_tool").join("dartforge").join("macros"),
+                work_dir,
             };
             Box::new(dartforge_macros_host::vm::start(
                 &cfg,
diff --git a/crates/elements/src/user_cache.rs b/crates/elements/src/user_cache.rs
index a7d605d13..bd3a39dab 100644
--- a/crates/elements/src/user_cache.rs
+++ b/crates/elements/src/user_cache.rs
@@ -52,10 +52,16 @@ fn of_user(path: &Path) -> bool {
 /// Dates `file`, a file of the user's cache that is read, for [`Kept::limit`].
 pub fn used(file: &Path) {
     if of_user(file) {
-        date(file, SystemTime::now());
+        used_in(file);
     }
 }
 
+/// [`used`] for a folder of the compiler outside the user's cache
+/// ([`Kept::limit_in`]).
+pub fn used_in(file: &Path) {
+    date(file, SystemTime::now());
+}
+
 fn date(file: &Path, now: SystemTime) {
     let old = std::fs::metadata(file)
         .and_then(|m| m.modified())
@@ -82,10 +88,16 @@ impl Kept {
     /// nothing outside the user's cache. What cannot be removed stays for the next time.
     pub fn limit(&self, dir: &Path, written: &Path) {
         if of_user(dir) {
-            self.limit_at(dir, written, SystemTime::now());
+            self.limit_in(dir, written);
         }
     }
 
+    /// [`Kept::limit`] for a folder of the compiler outside the user's cache, such as
+    /// one in the `.dart_tool` of a project.
+    pub fn limit_in(&self, dir: &Path, written: &Path) {
+        self.limit_at(dir, written, SystemTime::now());
+    }
+
     /// [`Kept::limit`] where a run makes many entries: only after the first one.
     pub fn limit_once(&self, dir: &Path, written: &Path) {
         static DONE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
diff --git a/crates/emit_js/src/lib.rs b/crates/emit_js/src/lib.rs
index d250a975b..d5a41a896 100644
--- a/crates/emit_js/src/lib.rs
+++ b/crates/emit_js/src/lib.rs
@@ -1334,17 +1334,17 @@ pub fn compile_with_options<R>(
                         std::path::PathBuf::from(exe)
                     }
                 });
+            let package_config_path = packages
+                .map(std::path::Path::to_path_buf)
+                .or_else(|| dartforge_elements::config::PackageConfig::discover(entry));
             let cfg = dartforge_macros_host::vm::VmConfig {
                 dart,
                 api,
-                work_dir: entry
-                    .parent()
-                    .unwrap_or(std::path::Path::new("."))
-                    .join(".dart_tool/dartforge/macros"),
+                work_dir: dartforge_macros_host::vm::work_dir(
+                    entry,
+                    package_config_path.as_deref(),
+                ),
             };
-            let package_config_path = packages
-                .map(std::path::Path::to_path_buf)
-                .or_else(|| dartforge_elements::config::PackageConfig::discover(entry));
             // Native executor (D4): the bootstrap compiled by `compile-native` of
             // the given `dartforge`, with no Dart VM.
             match std::env::var_os("DARTFORGE_MACROS_NATIVE") {
diff --git a/crates/macros_host/src/native.rs b/crates/macros_host/src/native.rs
index 45dba3cde..6e81123b8 100644
--- a/crates/macros_host/src/native.rs
+++ b/crates/macros_host/src/native.rs
@@ -12,8 +12,25 @@
 use crate::applications::Application;
 use crate::executor::DfexecExecutor;
 use crate::protocol::ProcessChannel;
+use dartforge_elements::user_cache::{Entry, Kept, is_key, used_in};
 use std::path::{Path, PathBuf};
 
+/// The executables of a project. One with an old key may be of another program, or about
+/// to start.
+const KEPT: Kept = Kept {
+    name: |name| {
+        let (key, rest) = name.strip_prefix("executor-")?.split_at_checked(16)?;
+        if !is_key(key, 16) {
+            None
+        } else if rest == std::env::consts::EXE_SUFFIX {
+            Some(Entry::Whole)
+        } else {
+            rest.contains(".tmp").then_some(Entry::Unfinished)
+        }
+    },
+    ..crate::vm::KEPT
+};
+
 /// Who compiles, and where.
 #[derive(Debug, Clone)]
 pub struct NativeConfig {
@@ -23,8 +40,8 @@ pub struct NativeConfig {
     pub sdk_lib: PathBuf,
     /// The package root of our API (`packages/macros`).
     pub api: PathBuf,
-    /// Where to write the bootstrap, the `package_config.json` and the
-    /// executable.
+    /// Where the executable goes, and the folder with its bootstrap and its
+    /// `package_config.json` ([`crate::vm::work_dir`]).
     pub work_dir: PathBuf,
 }
 
@@ -59,39 +76,26 @@ pub fn compile(
     project_package_config: Option<&Path>,
 ) -> Result<PathBuf, String> {
     let error = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
-    std::fs::create_dir_all(&cfg.work_dir).map_err(|e| error(&cfg.work_dir, e))?;
-    let main = cfg.work_dir.join("bootstrap.dart");
-    let text = crate::vm::bootstrap(apps);
-    if std::fs::read_to_string(&main).ok().as_deref() != Some(text.as_str()) {
-        std::fs::write(&main, &text).map_err(|e| error(&main, e))?;
-    }
-    let pc = cfg.work_dir.join("package_config.json");
-    let json = serde_json::to_string_pretty(&crate::vm::package_config(
-        project_package_config,
-        &cfg.api,
-    )?)
-    .unwrap_or_default();
-    if std::fs::read_to_string(&pc).ok().as_deref() != Some(json.as_str()) {
-        std::fs::write(&pc, &json).map_err(|e| error(&pc, e))?;
-    }
-    let key = cache_key(cfg, &main, &pc)?;
+    let files = crate::vm::files(&cfg.work_dir, &cfg.api, apps, project_package_config)?;
+    let key = cache_key(cfg, &files.main, &files.package_config)?;
     let exe = cfg
         .work_dir
         .join(format!("executor-{key}{}", std::env::consts::EXE_SUFFIX));
     if exe.is_file() {
+        used_in(&exe);
         return Ok(exe);
     }
-    let provisional = cfg.work_dir.join(format!(
-        "executor-{key}.tmp{}",
-        std::env::consts::EXE_SUFFIX
-    ));
+    // Another compilation may be making the same executable.
+    let mut provisional = crate::vm::unfinished(&exe).into_os_string();
+    provisional.push(std::env::consts::EXE_SUFFIX);
+    let provisional = PathBuf::from(provisional);
     let output = std::process::Command::new(&cfg.compiler)
         .arg("compile-native")
-        .arg(&main)
+        .arg(&files.main)
         .arg("-o")
         .arg(&provisional)
         .arg("--packages")
-        .arg(&pc)
+        .arg(&files.package_config)
         .arg("--sdk")
         .arg(&cfg.sdk_lib)
         // Macros belong to language 3.6 (the experiment was dropped from the
@@ -109,16 +113,14 @@ pub fn compile(
             String::from_utf8_lossy(&output.stderr)
         ));
     }
-    std::fs::rename(&provisional, &exe).map_err(|e| error(&exe, e))?;
-    // Executables with old keys are of no use anymore.
-    if let Ok(ls) = std::fs::read_dir(&cfg.work_dir) {
-        for e in ls.flatten() {
-            let n = e.file_name().to_string_lossy().to_string();
-            if n.starts_with("executor-") && !n.contains(&key) {
-                let _ = std::fs::remove_file(e.path());
-            }
+    if let Err(e) = std::fs::rename(&provisional, &exe) {
+        let _ = std::fs::remove_file(&provisional);
+        // Windows does not replace one that another compilation made and runs.
+        if !exe.is_file() {
+            return Err(error(&exe, e));
         }
     }
+    KEPT.limit_in(&cfg.work_dir, &exe);
     Ok(exe)
 }
 
@@ -148,9 +150,15 @@ fn cache_key(cfg: &NativeConfig, main: &Path, pc: &Path) -> Result<String, Strin
         .collect();
     files.sort();
     files.dedup();
+    let canonical = |p: &Path| dartforge_elements::config::canonicalize(p).ok();
+    let bootstrap = canonical(main);
     for a in files {
         let bytes = std::fs::read(a).map_err(|e| format!("{}: {e}", a.display()))?;
-        h.update(a.to_string_lossy().as_bytes());
+        // The folder of the bootstrap has the name of all the packages, and a package
+        // that no macro uses changes nothing here.
+        if a.file_name() != main.file_name() || canonical(a) != bootstrap {
+            h.update(a.to_string_lossy().as_bytes());
+        }
         h.update(b"\0");
         h.update(blake3::hash(&bytes).as_bytes());
     }
diff --git a/crates/macros_host/src/vm.rs b/crates/macros_host/src/vm.rs
index 4303ac798..61d2d24e0 100644
--- a/crates/macros_host/src/vm.rs
+++ b/crates/macros_host/src/vm.rs
@@ -14,8 +14,11 @@
 use crate::applications::Application;
 use crate::executor::DfexecExecutor;
 use crate::protocol::ProcessChannel;
+use dartforge_elements::user_cache::{Entry, Kept, is_key, used_in};
 use serde_json::{Value, json};
 use std::path::{Path, PathBuf};
+use std::sync::atomic::{AtomicU32, Ordering};
+use std::time::Duration;
 
 /// Where the VM and our API are.
 #[derive(Debug, Clone)]
@@ -24,10 +27,93 @@ pub struct VmConfig {
     pub dart: PathBuf,
     /// The package root of our API (`packages/macros`).
     pub api: PathBuf,
-    /// Where to write the bootstrap and the `package_config.json`.
+    /// Where the folder with the bootstrap and the `package_config.json` goes
+    /// ([`work_dir`]).
     pub work_dir: PathBuf,
 }
 
+/// Where the executors of the macros of the program `input` are kept: the `.dart_tool`
+/// with its `package_config.json`, or the one beside a program without a project.
+pub fn work_dir(input: &Path, project_package_config: Option<&Path>) -> PathBuf {
+    let of_project = project_package_config
+        .and_then(Path::parent)
+        .filter(|dir| dir.ends_with(".dart_tool"));
+    of_project
+        .map_or_else(|| input.with_file_name(".dart_tool"), Path::to_path_buf)
+        .join("dartforge/macros")
+}
+
+/// What a project keeps of its executors. The VM and `compile-native` read the files after
+/// they were written, and the executable is started later, so none of the last days goes.
+pub(crate) const KEPT: Kept = Kept {
+    most: 8,
+    rest: Duration::from_secs(7 * 24 * 60 * 60),
+    name: |name| is_key(name, 16).then_some(Entry::Whole),
+};
+
+/// A name that no other compilation writes, in this process or in another, beside `path`.
+pub(crate) fn unfinished(path: &Path) -> PathBuf {
+    static NEXT: AtomicU32 = AtomicU32::new(0);
+    let n = NEXT.fetch_add(1, Ordering::Relaxed);
+    let mut name = path.file_name().unwrap_or_default().to_os_string();
+    name.push(format!(".{}-{n}.tmp", std::process::id()));
+    path.with_file_name(name)
+}
+
+/// What an executor starts from: two files of one folder.
+pub(crate) struct Files {
+    /// The bootstrap.
+    pub main: PathBuf,
+    /// The `package_config.json`.
+    pub package_config: PathBuf,
+}
+
+/// Writes the bootstrap for `apps` and its `package_config.json`, in a folder of
+/// `work_dir` with the name of what they say: two programs of a project, which may be
+/// compiled at the same time, have the same folder only when they have the same files.
+pub(crate) fn files(
+    work_dir: &Path,
+    api: &Path,
+    apps: &[Application],
+    project_package_config: Option<&Path>,
+) -> Result<Files, String> {
+    let main = bootstrap(apps);
+    let config = package_config(project_package_config, api)?;
+    let config = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
+    let mut key = blake3::Hasher::new();
+    key.update(main.as_bytes());
+    key.update(b"\0");
+    key.update(config.as_bytes());
+    let folder = work_dir.join(&key.finalize().to_hex()[..16]);
+    let error = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
+    std::fs::create_dir_all(&folder).map_err(|e| error(&folder, e))?;
+    let write = |name: &str, text: &str| {
+        let path = folder.join(name);
+        let written = || std::fs::read_to_string(&path).is_ok_and(|t| t == text);
+        if written() {
+            used_in(&path);
+            return Ok(path);
+        }
+        // Another compilation may read the file while this one writes it.
+        let unfinished = unfinished(&path);
+        let moved =
+            std::fs::write(&unfinished, text).and_then(|()| std::fs::rename(&unfinished, &path));
+        if let Err(e) = moved {
+            let _ = std::fs::remove_file(&unfinished);
+            // Windows does not replace a file that another compilation has open.
+            if !written() {
+                return Err(error(&path, e));
+            }
+        }
+        KEPT.limit_in(work_dir, &path);
+        Ok(path)
+    };
+    Ok(Files {
+        main: write("bootstrap.dart", &main)?,
+        package_config: write("package_config.json", &config)?,
+    })
+}
+
 /// The bootstrap text for the macros of `apps`.
 pub fn bootstrap(apps: &[Application]) -> String {
     let mut libraries: Vec<String> = Vec::new();
@@ -121,7 +207,8 @@ pub fn package_config(project: Option<&Path>, api: &Path) -> Result<Value, Strin
         .ok_or("package_config without 'packages'")?;
     ps.retain(|p| p["name"] != "macros" && p["name"] != "_macros");
     ps.push(json!({"name": "macros", "rootUri": file_uri(api, true), "packageUri": "lib/", "languageVersion": "3.6"}));
-    Ok(cfg)
+    // What else `dart pub get` writes, as its version, says nothing to the VM.
+    Ok(json!({"configVersion": cfg["configVersion"], "packages": cfg["packages"]}))
 }
 
 fn file_uri(p: &Path, directory: bool) -> String {
@@ -147,17 +234,61 @@ pub fn start(
     apps: &[Application],
     project_package_config: Option<&Path>,
 ) -> Result<DfexecExecutor<ProcessChannel>, String> {
-    std::fs::create_dir_all(&cfg.work_dir)
-        .map_err(|e| format!("{}: {e}", cfg.work_dir.display()))?;
-    let main = cfg.work_dir.join("bootstrap.dart");
-    std::fs::write(&main, bootstrap(apps)).map_err(|e| format!("{}: {e}", main.display()))?;
-    let pc = cfg.work_dir.join("package_config.json");
-    let json = package_config(project_package_config, &cfg.api)?;
-    std::fs::write(&pc, serde_json::to_string_pretty(&json).unwrap_or_default())
-        .map_err(|e| format!("{}: {e}", pc.display()))?;
+    let files = files(&cfg.work_dir, &cfg.api, apps, project_package_config)?;
     let mut cmd = std::process::Command::new(&cfg.dart);
     cmd.arg("--enable-experiment=macros")
-        .arg(format!("--packages={}", pc.display()))
-        .arg(&main);
+        .arg(format!("--packages={}", files.package_config.display()))
+        .arg(&files.main);
     Ok(DfexecExecutor::new(ProcessChannel::start(cmd)?))
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::applications::{Group, Target};
+    use dartforge_diagnostics::Span;
+
+    fn application(macro_: &str) -> Application {
+        Application {
+            library: String::new(),
+            target: Target::Library(String::new()),
+            group: Group::Library,
+            macro_: macro_.to_string(),
+            constructor: String::new(),
+            arguments: json!({"positional": [], "named": {}}),
+            unit: String::new(),
+            span: Span { start: 0, end: 0 },
+        }
+    }
+
+    #[test]
+    fn each_bootstrap_has_its_own_folder() {
+        let root = tempfile::tempdir().unwrap();
+        let config = root.path().join(".dart_tool/package_config.json");
+        std::fs::create_dir(config.parent().unwrap()).unwrap();
+        std::fs::write(&config, r#"{"configVersion": 2, "packages": []}"#).unwrap();
+        let (a, b) = (
+            root.path().join("bin/a.dart"),
+            root.path().join("web/b.dart"),
+        );
+        let base = work_dir(&a, Some(&config));
+        assert_eq!(base, root.path().join(".dart_tool/dartforge/macros"));
+        assert_eq!(work_dir(&b, Some(&config)), base);
+        // Without a project, beside the program.
+        let alone = root.path().join("bin/.dart_tool/dartforge/macros");
+        assert_eq!(work_dir(&a, None), alone);
+        assert_eq!(work_dir(&a, Some(&root.path().join("cfg.json"))), alone);
+
+        let api = root.path().join("macros");
+        let of = |name: &str| files(&base, &api, &[application(name)], Some(&config)).unwrap();
+        let hello = of("package:p/m.dart#Hello");
+        let text = std::fs::read_to_string(&hello.main).unwrap();
+        let bye = of("package:p/m.dart#Bye");
+        assert_ne!(hello.main.parent(), bye.main.parent());
+        assert_eq!(std::fs::read_to_string(&hello.main).unwrap(), text);
+        assert_eq!(of("package:p/m.dart#Hello").main, hello.main);
+        let entries = |dir: &Path| std::fs::read_dir(dir).unwrap().count();
+        assert_eq!(entries(hello.main.parent().unwrap()), 2);
+        assert_eq!(entries(&base), 2);
+    }
+}
diff --git a/docs/MACROS-COMPATIBILIDADE.md b/docs/MACROS-COMPATIBILIDADE.md
index c8d5153f6..3d4a59918 100644
--- a/docs/MACROS-COMPATIBILIDADE.md
+++ b/docs/MACROS-COMPATIBILIDADE.md
@@ -47,7 +47,8 @@ dartforge macros <entrada.dart> --materialize [--shape 3.6|current] --dart <dart
   recarregado, a montagem) com o executor de materialização — a nossa API
   numa VM Dart (`macros_host::vm`, o mesmo protocolo `dfexec/1` do executor
   nativo; o *bootstrap* e o `package_config.json` com `macros` apontando para
-  a nossa API são gerados em `.dart_tool/dartforge/macros/`);
+  a nossa API são gerados em `.dart_tool/dartforge/macros/<chave>/`, no
+  `.dart_tool` do projeto, e a chave é o que os dois dizem);
 * grava, para cada biblioteca com aplicação, `x.macro.dart` ao lado de
   `x.dart`, e diz a diretiva que a biblioteca precisa;
 * sem `--materialize`, imprime o texto.
diff --git a/docs/MACROS-PROTOCOLO.md b/docs/MACROS-PROTOCOLO.md
index 0b9ede272..34805a745 100644
--- a/docs/MACROS-PROTOCOLO.md
+++ b/docs/MACROS-PROTOCOLO.md
@@ -86,7 +86,7 @@ JS embutido nem runtime de terceiros. `int` tem a semântica da VM (64 bits).
 | `Indisponivel` | diagnóstico quando nenhum executor foi configurado; não é o caminho normal do JS com macro |
 | `ExecutorDfexec<C: Canal>` | o cliente `macro.*` sobre qualquer canal: processo (`CanalDeProcesso`), gravação (`CanalGravador`) ou sessão gravada (`CanalGravado`, o executor falso dos testes) |
 | `vm::iniciar` | executor de materialização e caminho padrão de `compile-js`/`jsprod`: executa a nossa API numa VM Dart (MACROS-COMPATIBILIDADE.md) e recarrega a augmentation em memória |
-| `nativo::iniciar` | **o executor nativo (D4)**: o mesmo bootstrap e o mesmo `package_config.json`, compilados pelo `dartforge compile-native` (o `emit_native`, com `--language-version 3.6 --enable-experiment=macros`) num executável em cache em `.dart_tool/dartforge/macros/nativo`; `dartforge macros --native`, e `DARTFORGE_MACROS_NATIVE=<dartforge com a feature nativo>` no `compile-js`/`jsprod` |
+| `nativo::iniciar` | **o executor nativo (D4)**: o mesmo bootstrap e o mesmo `package_config.json`, compilados pelo `dartforge compile-native` (o `emit_native`, com `--language-version 3.6 --enable-experiment=macros`) num executável em cache em `.dart_tool/dartforge/macros/native`; `dartforge macros --native`, e `DARTFORGE_MACROS_NATIVE=<dartforge com a feature nativo>` no `compile-js`/`jsprod` |
 
 **Executor nativo (B06, 2026-09-27)**: `macros_host::nativo` compila
 `packages/macros` (a API, o `executor/service.dart` e o `stdio_channel.dart`) e
diff --git a/scripts/probe-macros-aot.ps1 b/scripts/probe-macros-aot.ps1
index 40021b1ed..ce3dda7b7 100644
--- a/scripts/probe-macros-aot.ps1
+++ b/scripts/probe-macros-aot.ps1
@@ -5,8 +5,7 @@ $trabalho = Join-Path $raiz 'target/macros-aot-probe'
 $binario = Join-Path $raiz 'target/release/dartforge.exe'
 $dart = (Get-Command dart).Source
 $entrada = Join-Path $caso 'main.dart'
-$bootstrap = Join-Path $caso '.dart_tool/dartforge/macros/bootstrap.dart'
-$pacotes = Join-Path $caso '.dart_tool/dartforge/macros/package_config.json'
+$executores = Join-Path $caso '.dart_tool/dartforge/macros'
 $log = Join-Path $trabalho 'compile-native.txt'
 
 New-Item -ItemType Directory -Force -Path $trabalho | Out-Null
@@ -24,9 +23,12 @@ try {
 finally {
     Pop-Location
 }
-if (!(Test-Path -LiteralPath $bootstrap) -or !(Test-Path -LiteralPath $pacotes)) {
-    throw 'bootstrap ou package_config do dfexec/1 ausente'
-}
+# A pasta do executor tem como nome a chave do que ele importa.
+$bootstrap = Get-ChildItem -Path (Join-Path $executores '*/bootstrap.dart') |
+    Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName
+if (!$bootstrap) { throw 'bootstrap do dfexec/1 ausente' }
+$pacotes = Join-Path (Split-Path -Parent $bootstrap) 'package_config.json'
+if (!(Test-Path -LiteralPath $pacotes)) { throw 'package_config do dfexec/1 ausente' }
 
 & $binario compile-native $bootstrap -o (Join-Path $trabalho 'invalido.exe') `
     --enable-experiment=desconhecido *> (Join-Path $trabalho 'parser.txt')
```
