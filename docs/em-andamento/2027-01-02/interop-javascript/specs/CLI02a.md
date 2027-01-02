# CLI02 (#16): o dartforge cria caches na pasta em que é executado (CLI02a: só o lugar)

A limpeza geral do que já existe (CLI02b) fica para depois e não entra aqui. Regra: **o compilador nunca cria arquivo de cache na pasta atual; o que só depende do SDK e do compilador fica num lugar por usuário.**

## 1. Causa provada
Binário publicado c609be332 copiado para fora de um `target/`, rodado numa pasta vazia: `dartforge compile-js ../lone/a.dart` e `dartforge-jsprod ../app/bin/main.dart -O2` deixam `cwd/target/dartforge/sdk-<chave>.bin`, `js-sdk-patches/` e `jsprod-sdk-<chave>.bin`. O programa, o projeto e a pasta do usuário não recebem nada.
`crates/elements/src/sdk_cache.rs`, `SdkCache::directory`: sem `DARTFORGE_CACHE_DIR` e sem `target` acima do executável, devolve o caminho relativo `target/dartforge`. Usam esse lugar: o SDK analisado (`open_or_build`), o SDK corrigido da produção (`emit_js/src/lib.rs`, `sdk_patches::apply`), o índice do runtime (`emit_js_production/src/cache.rs`) e as fontes sobrepostas do nativo (`elements/src/sdk.rs`, `sdk-overlay`).
Segunda entrada do mesmo defeito: `distribution::user_cache` aceita `HOME` vazio ou relativo e então também devolve um caminho relativo.

## 2. Oficial
O Dart guarda o que é de todos em pasta do usuário (`PUB_CACHE`, `~/.dartServer`) e nada na pasta atual. Os lugares por sistema são os que `user_cache` já usava na distribuição.

## 3. Regra
1. `DARTFORGE_CACHE_DIR` não vazio; senão o `target/` do executável (como hoje: testes e desenvolvimento não mudam); senão o cache do usuário; senão uma pasta só deste usuário nos temporários (`dartforge-cache-<uid>`, 0700, dono conferido, sem link); senão nenhum.
2. Sem nenhum: o SDK é analisado em memória; a produção e o nativo, que precisam de arquivo, param com uma mensagem que diz `DARTFORGE_CACHE_DIR`. O mesmo quando a pasta existe e um arquivo corrigido não pôde ser escrito (disco cheio): `sdk_patches::apply` devolve erro; no main ele só avisa e o programa sai compilado com o SDK sem as correções, isto é, errado.
3. A pasta ser gravável é conferida abrindo `CACHEDIR.TAG` para acrescentar (uma abertura, sem criar e apagar arquivo). Uma pasta filha que não aceita arquivo (criada por `sudo`) é tratada em `write_by_content`, que escreve na pasta particular.
4. Como versões do compilador agora dividem a pasta, a chave do SDK analisado cobre todas as fontes do front-end (`dartforge_frontend::SOURCES`, do `build.rs`), e não só três arquivos; e a raiz relativa do SDK entra também como absoluta.
5. Um `-D` diferente é outra chave, de uns 10 MB. Só no lugar do usuário (nunca em `DARTFORGE_CACHE_DIR` nem em `target/`), ficam os 16 `sdk-<16 hex>.bin` usados por último (a leitura renova a data uma vez por dia). Quem perde o arquivo só analisa de novo: ele é lido inteiro de uma vez, ninguém guarda o caminho.

Não vale para: `.dart_tool/dartforge` do projeto (motor de build, macros, testes), que é do projeto.

## 4. Lugares
| Lugar | Muda? |
|---|---|
| `elements`: `distribution.rs`, `sdk_cache.rs`, `sdk.rs`, `sdk_symbols.rs` | sim |
| `frontend`: `build.rs` novo, `lib.rs` | sim |
| `emit_js/src/lib.rs`, `emit_js_production/src/cache.rs` | só o pedido da pasta |
| `emit_js/src/sdk_patches.rs` (`apply` devolve `Result`) e os dois testes que a chamam | sim |
| `emit_native/src/cache.rs` | na distribuição, o mesmo `cache_folder` (antes: o do usuário, mesmo sem aceitar arquivo). `DARTFORGE_NATIVE_CACHE` e `CARGO_TARGET_DIR` vazios não contam (seriam a pasta atual), e um binário fora da máquina que o compilou usa o cache do usuário, e não um caminho daquela máquina |
| `dev`, `parity`, `lsp` (`open_or_build`, `SdkCache::path` dos testes) | não: mesma assinatura. O índice do LSP continua em `user_cache()/lsp` |
| texto gerado, `effects.tsv`, `ownership.tsv`, manifesto, `production_levels.tsv`, modos de memória, AOT, JIT, `-O1..-O4`, `--legacy-browsers` | não |
| CI e scripts | não: executáveis em `target/` ou com `DARTFORGE_CACHE_DIR` |

APIs usadas: `SdkCache::{open,build_and_write,hash,from_bytes_}` e `SdkLayout.root` (`elements/src/sdk_cache.rs`, `sdk.rs` 154), `distribution::user_cache` (68), `write_by_content` (`sdk_symbols.rs` 239), `config::canonicalize`, `SdkLayout::discover` (teste), `std::path::absolute`, `File::create_new`, `DirBuilderExt::mode`, `MetadataExt::{uid,mode}`.

## 5. Previsto
- Os 3 testes de `cache_location.rs` (4 em Unix) passam nos três sistemas; os das outras crates não mudam.
- Todo `sdk-*.bin` guardado é refeito uma vez, pela chave nova.
- Tempo: a chave deixa de somar 75 KB de texto (ganho de uns 0,1 ms); fora de um `target/` há uma abertura de arquivo a mais. Sem diferença mensurável.

## 6. Teste de mesa
| Caso | Lugar |
|---|---|
| executável em `target/release` | `target/dartforge` (igual) |
| fora, `HOME` normal | `~/Library/Caches/dartforge` ou `~/.cache/dartforge`; pasta atual vazia |
| `DARTFORGE_CACHE_DIR=""` | como se não existisse |
| `HOME` ausente, vazio, relativo, ou arquivo | pasta particular |
| contêiner com `HOME=/` e usuário qualquer | `/.cache` não se cria: pasta particular |
| cache do usuário criado antes por `sudo` | o `CACHEDIR.TAG` do root não abre: pasta particular |
| `/tmp/dartforge-cache-<uid>` de outra pessoa, aberta a todos, ou link | recusada: nenhuma pasta |
| quatro processos ao mesmo tempo, cache vazio | cada um escreve o seu temporário e troca o nome; sobra um arquivo |
| disco cheio | o arquivo do SDK não se escreve: aviso e leitura das fontes, como hoje, sem deixar o temporário; correção da produção que não se escreve: tenta a pasta particular e, se também não der, erro |

Os quatro motivos de recusa: nenhuma assertiva existente mudou; a falta de pasta é erro com mensagem, e não retorno calado; nenhuma condição liga ou desliga otimização; a correção é do lugar, e não do programa da issue.

## 7. Objeções da revisão anterior e resposta
- Chave sem o parser nem a raiz: incluídos (3.4). O conteúdo dos `.dart` do SDK continua representado por `version` e `libraries.json`, como no main.
- `-D` enche o cache: limite de 16 (3.5).
- SDK corrigido em memória quando não se escreve: resolvido com a pasta particular; sem ela, erro claro.
- Raiz gravável com filha que não é: 3.3.
- Regras de remoção, nomes de entradas, macros, `thinlto`, pastas sem marca: CLI02b. Aqui só se remove `sdk-<16 hex>.bin` na pasta do usuário.
- `DARTFORGE_NATIVE_CACHE`, `CARGO_TARGET_DIR` e a distribuição: ordem do nativo intacta.
- `changed_sdk.rs`: a assinatura de `apply` não mudou. Processos filhos herdam o ambiente; não há opção nova de linha de comando.

## 8. Revisão desta versão (um modelo, sem executar) e resposta
- **Aviso em vez de parar quando a correção não se escreve** (`apply`): aceito; agora é erro. Era do main, mas a ficha prometia parar.
- **`-D` diferentes expulsam o SDK usado todo dia**: aceito; a ordem é a do último uso.
- **Cache do usuário cheio e só de leitura na distribuição nativa**: fica como está. Um cache montado só para leitura se indica com `DARTFORGE_NATIVE_CACHE`, que é usado sem conferir nada.
- **`DARTFORGE_NATIVE_CACHE` vazio; caminho da máquina que compilou**: aceitos. `CARGO_TARGET_DIR` relativo é o do próprio Cargo e fica.
- **`SdkCache::path` sem pasta devolvia nome relativo**: aceito; só os testes a chamam, e agora nunca é a pasta atual.
- **Chave**: a fonte de `sdk_cache.rs` entrou. O resto do que se guarda (`UnitRole`) segue a regra de sempre, `FORMAT`. O índice `jsprod-sdk` só existe com `--sdk-ddc` e a chave dele já tem o texto todo.
- **Limite de 4 índices por usuário**: só com `--sdk-ddc`; fica.
- **"Text file busy" no Linux se o executável tiver de ser copiado**: aceito; os testes do arquivo rodam um por vez.
- **`getuid` por `extern "C"`**: não; a crate recusa `unsafe`, e a sonda só roda no caminho raro.

Conferido: `names.py` 1 nome a olhar (`DirBuilder`, do `std`), `rustfmt` limpo. Não compilado nem rodado: o código não está no main.
## Diff (base c40508564)

~~~diff
diff --git a/crates/cli/tests/cache_location.rs b/crates/cli/tests/cache_location.rs
new file mode 100644
index 000000000..515058a8a
--- /dev/null
+++ b/crates/cli/tests/cache_location.rs
@@ -0,0 +1,210 @@
+//! Where the command line keeps its caches: never in the folder it runs in, nor
+//! beside the program (CLI02). The executable is taken out of the Cargo folder,
+//! whose builds keep theirs in it, and the user's home is a folder of the test.
+use std::path::{Path, PathBuf};
+use std::process::{Command, Output, Stdio};
+use std::sync::{Mutex, MutexGuard};
+
+/// One test at a time: a process that another thread starts while the executable is
+/// copied keeps it open, and Linux does not run a file open for writing.
+static ONE: Mutex<()> = Mutex::new(());
+
+struct Sandbox {
+    _one: MutexGuard<'static, ()>,
+    root: PathBuf,
+    exe: PathBuf,
+}
+
+impl Sandbox {
+    fn new(name: &str) -> Self {
+        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
+        // A `TMPDIR` inside a Cargo folder would make the executable one of it.
+        let mut temporary = std::env::temp_dir();
+        if cfg!(unix) && temporary.iter().any(|part| part == "target") {
+            temporary = PathBuf::from("/tmp");
+        }
+        let root = temporary.join(format!("df-cache-at-{name}-{}", std::process::id()));
+        let _ = std::fs::remove_dir_all(&root);
+        for dir in ["bin", "cwd", "home", "tmp", "app", "out"] {
+            std::fs::create_dir_all(root.join(dir)).unwrap();
+        }
+        let root = dartforge_elements::config::canonicalize(&root).unwrap();
+        let built = Path::new(env!("CARGO_BIN_EXE_dartforge"));
+        let exe = root.join("bin").join(built.file_name().unwrap());
+        if std::fs::hard_link(built, &exe).is_err() {
+            std::fs::copy(built, &exe).unwrap();
+        }
+        let main = "void main() => print([1, 2].map((x) => x * 2).toList());\n";
+        std::fs::write(root.join("app/main.dart"), main).unwrap();
+        // What `compile-js` copies next to the program, which no test runs.
+        std::fs::write(root.join("dart_sdk.js"), "").unwrap();
+        Self { _one, root, exe }
+    }
+
+    /// The compilation of the program into `out/<out>`, run in `cwd`.
+    fn command(&self, out: &str) -> Command {
+        let sdk = dartforge_elements::sdk::SdkLayout::discover().expect("the Dart SDK");
+        let sdk = dartforge_elements::config::canonicalize(&sdk).unwrap();
+        let mut command = Command::new(&self.exe);
+        command
+            .args(["compile-js", "../app/main.dart", "-o"])
+            .arg(self.root.join("out").join(out))
+            .current_dir(self.root.join("cwd"))
+            .env("DARTFORGE_SDK_LIB", sdk)
+            .env("DARTFORGE_DART_SDK_JS", self.root.join("dart_sdk.js"))
+            .env("HOME", self.root.join("home"))
+            .env("LOCALAPPDATA", self.root.join("home"))
+            .env("XDG_CACHE_HOME", self.root.join("home/xdg"))
+            .env("TMPDIR", self.root.join("tmp"))
+            .env("TMP", self.root.join("tmp"))
+            .env("TEMP", self.root.join("tmp"))
+            .env_remove("DARTFORGE_CACHE_DIR")
+            .env_remove("DARTFORGE_SDK_CACHE")
+            .stdout(Stdio::piped())
+            .stderr(Stdio::piped());
+        command
+    }
+
+    /// Every file under `dir`, relative to it.
+    fn files(&self, dir: &str) -> Vec<String> {
+        let base = self.root.join(dir);
+        let mut found = Vec::new();
+        let mut open = vec![base.clone()];
+        while let Some(dir) = open.pop() {
+            for entry in std::fs::read_dir(&dir).unwrap() {
+                let path = entry.unwrap().path();
+                if path.is_dir() {
+                    open.push(path);
+                } else {
+                    let relative = path.strip_prefix(&base).unwrap();
+                    found.push(relative.to_string_lossy().replace('\\', "/"));
+                }
+            }
+        }
+        found.sort();
+        found
+    }
+
+    /// Nothing appeared where the user works.
+    fn assert_untouched(&self) {
+        assert_eq!(self.files("cwd"), Vec::<String>::new());
+        assert_eq!(self.files("app"), ["main.dart"]);
+    }
+
+    /// The one analyzed SDK under `dir`, which has no unfinished file.
+    fn assert_kept_in(&self, dir: &str) {
+        let files = self.files(dir);
+        let kept = files.iter().filter(|f| f.ends_with(".bin")).count();
+        assert_eq!(kept, 1, "{files:?}");
+        assert!(!files.iter().any(|f| f.contains(".bin.")), "{files:?}");
+    }
+}
+
+impl Drop for Sandbox {
+    fn drop(&mut self) {
+        let _ = std::fs::remove_dir_all(&self.root);
+    }
+}
+
+fn success(output: &Output) {
+    let stderr = String::from_utf8_lossy(&output.stderr);
+    assert!(output.status.success(), "{stderr}");
+    assert!(!stderr.contains("cache"), "{stderr}");
+}
+
+#[test]
+fn the_cache_is_the_users_and_serves_every_folder() {
+    let sandbox = Sandbox::new("user");
+    success(&sandbox.command("cold").output().unwrap());
+    sandbox.assert_untouched();
+    sandbox.assert_kept_in("home");
+    let written = sandbox.files("home");
+    // The second time, and from another folder, nothing more is written.
+    let mut again = sandbox.command("warm");
+    success(
+        &again
+            .current_dir(sandbox.root.join("out"))
+            .output()
+            .unwrap(),
+    );
+    assert_eq!(sandbox.files("home"), written);
+    assert_eq!(sandbox.files("tmp"), Vec::<String>::new());
+    assert_eq!(sandbox.files("out/cold"), sandbox.files("out/warm"));
+}
+
+#[test]
+fn the_variable_names_the_folder_unless_it_is_empty() {
+    let sandbox = Sandbox::new("named");
+    let given = sandbox.root.join("given");
+    let mut command = sandbox.command("given");
+    success(&command.env("DARTFORGE_CACHE_DIR", given).output().unwrap());
+    sandbox.assert_kept_in("given");
+    assert_eq!(sandbox.files("home"), Vec::<String>::new());
+    let mut command = sandbox.command("empty");
+    success(&command.env("DARTFORGE_CACHE_DIR", "").output().unwrap());
+    sandbox.assert_kept_in("home");
+    sandbox.assert_untouched();
+}
+
+#[test]
+fn processes_at_once_share_an_empty_cache() {
+    let sandbox = Sandbox::new("together");
+    let names = ["p0", "p1", "p2", "p3"];
+    let children = names.map(|name| sandbox.command(name).spawn().unwrap());
+    for child in children {
+        success(&child.wait_with_output().unwrap());
+    }
+    sandbox.assert_kept_in("home");
+    sandbox.assert_untouched();
+}
+
+/// A home that does not exist, is not an absolute path or takes no files: the
+/// cache goes to a folder of this user alone among the temporary files.
+#[cfg(unix)]
+#[test]
+fn without_a_home_the_cache_is_a_private_folder() {
+    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
+    let sandbox = Sandbox::new("homeless");
+    let temporary = sandbox.root.join("tmp");
+    // A file where the folder of the user would be: not even root makes it.
+    std::fs::write(sandbox.root.join("home/file"), "").unwrap();
+    let file = sandbox.root.join("home/file");
+    let homes = [None, Some(""), Some("home"), file.to_str()];
+    for (number, home) in homes.into_iter().enumerate() {
+        let mut command = sandbox.command(&format!("h{number}"));
+        command.env_remove("XDG_CACHE_HOME").env_remove("HOME");
+        if let Some(home) = home {
+            command.env("HOME", home);
+        }
+        success(&command.output().unwrap());
+        sandbox.assert_kept_in("tmp");
+        sandbox.assert_untouched();
+    }
+    let owner = std::fs::metadata(&temporary).unwrap().uid();
+    let private = temporary.join(format!("dartforge-cache-{owner}"));
+    let mode = std::fs::metadata(&private).unwrap().permissions().mode();
+    assert_eq!(mode & 0o777, 0o700);
+    // A folder that others can write in, or a link, is not used: what is in it may
+    // be of someone else.
+    let elsewhere = sandbox.root.join("elsewhere");
+    for linked in [false, true] {
+        std::fs::remove_dir_all(&private).unwrap();
+        std::fs::create_dir_all(&elsewhere).unwrap();
+        if linked {
+            symlink(&elsewhere, &private).unwrap();
+        } else {
+            std::fs::create_dir(&private).unwrap();
+            let open = std::fs::Permissions::from_mode(0o777);
+            std::fs::set_permissions(&private, open).unwrap();
+        }
+        let mut command = sandbox.command("none");
+        command.env_remove("XDG_CACHE_HOME").env_remove("HOME");
+        success(&command.output().unwrap());
+        assert_eq!(sandbox.files("tmp"), Vec::<String>::new());
+        assert_eq!(sandbox.files("elsewhere"), Vec::<String>::new());
+        sandbox.assert_untouched();
+        if linked {
+            std::fs::remove_file(&private).unwrap();
+        }
+    }
+}
diff --git a/crates/dev/src/lib.rs b/crates/dev/src/lib.rs
index 6158bdae6..9bb995eec 100644
--- a/crates/dev/src/lib.rs
+++ b/crates/dev/src/lib.rs
@@ -526,7 +526,7 @@ impl Session {
     /// resolves its outline.
     fn load(&mut self, rel: &mut Report) -> Result<World, Failure> {
         let t = Instant::now();
-        // The SDK comes from the artifact in `target/dartforge` on the first
+        // The SDK comes from the artifact in the cache directory on the first
         // compilation; afterwards its units are already in the session cache.
         let sdk_cache = if self.units.is_empty() {
             SdkCache::open_or_build(&self.sdk, "dartdevc")
diff --git a/crates/elements/src/distribution.rs b/crates/elements/src/distribution.rs
index 5a14e4ce8..edca710b8 100644
--- a/crates/elements/src/distribution.rs
+++ b/crates/elements/src/distribution.rs
@@ -16,7 +16,9 @@
 //! In a development tree there is no marker, and each query falls back to
 //! the environment variables and the repository (see the callers).
 
+use std::io::Write;
 use std::path::{Path, PathBuf};
+use std::sync::OnceLock;
 
 /// The name of the file that marks the root of a distribution.
 pub const MARKER: &str = "dartforge-distribution.json";
@@ -66,16 +68,88 @@ pub fn llvm_tool(name_: &str) -> Option<PathBuf> {
 
 /// The user's cache directory for dartforge: `%LOCALAPPDATA%` on Windows,
 /// `~/Library/Caches` on macOS, `$XDG_CACHE_HOME` or `~/.cache` elsewhere.
+/// Only an absolute path counts: another one, or an empty variable, would be a
+/// place inside the current directory.
 pub fn user_cache() -> Option<PathBuf> {
+    let named = |variable: &str| {
+        let path = PathBuf::from(std::env::var_os(variable)?);
+        path.is_absolute().then_some(path)
+    };
     let base = if cfg!(windows) {
-        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
+        named("LOCALAPPDATA")
     } else if cfg!(target_os = "macos") {
-        std::env::var_os("HOME").map(|h| Path::new(&h).join("Library/Caches"))
+        named("HOME").map(|home| home.join("Library/Caches"))
     } else {
-        std::env::var_os("XDG_CACHE_HOME")
-            .filter(|d| !d.is_empty())
-            .map(PathBuf::from)
-            .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache")))
+        named("XDG_CACHE_HOME").or_else(|| named("HOME").map(|home| home.join(".cache")))
     }?;
     Some(base.join("dartforge"))
 }
+
+/// The folder of what the compiler keeps between runs and no project owns:
+/// [`user_cache`], made when it is missing, or [`private_folder`] where nothing can
+/// be written in it. `None` without either.
+pub fn cache_folder() -> Option<&'static Path> {
+    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
+    FOLDER
+        .get_or_init(|| {
+            user_cache()
+                .filter(|dir| takes_files(dir))
+                .or_else(private_folder)
+        })
+        .as_deref()
+}
+
+/// What tells backup programs that a folder can be made again
+/// (<https://bford.info/cachedir/>).
+const CACHE_TAG: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55\n";
+
+/// Whether `dir`, made when it is missing, takes files of this user. The tag stays
+/// open to whoever made the folder: one that `sudo` left in the user's home, or
+/// that of a read-only disk, does not open.
+fn takes_files(dir: &Path) -> bool {
+    let tag = dir.join("CACHEDIR.TAG");
+    let open = || {
+        let mut options = std::fs::OpenOptions::new();
+        options.append(true).create(true).open(&tag)
+    };
+    let opened = open().or_else(|_| std::fs::create_dir_all(dir).and_then(|()| open()));
+    let Ok(mut file) = opened else {
+        return false;
+    };
+    file.metadata().is_ok_and(|m| m.len() > 0) || file.write_all(CACHE_TAG).is_ok()
+}
+
+/// The cache of a user without a home that takes files (a container that runs with
+/// any user number, a service): a folder among the temporary files, the same one
+/// every time. Only this user can write in it, so nothing read from it is of
+/// another one; `None` when a folder with its name is not like that.
+#[cfg(unix)]
+pub fn private_folder() -> Option<PathBuf> {
+    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
+    let temporary = std::env::temp_dir();
+    if !temporary.is_absolute() {
+        return None;
+    }
+    // The number of this user is that of the files it makes.
+    let (probe, file) = (0..64).find_map(|attempt| {
+        let name = format!(".dartforge-{}-{attempt}", std::process::id());
+        let path = temporary.join(name);
+        let file = std::fs::File::create_new(&path).ok()?;
+        Some((path, file))
+    })?;
+    let user = file.metadata().map(|m| m.uid());
+    let _ = std::fs::remove_file(probe);
+    let user = user.ok()?;
+    let dir = temporary.join(format!("dartforge-cache-{user}"));
+    let _ = std::fs::DirBuilder::new().mode(0o700).create(&dir);
+    let found = std::fs::symlink_metadata(&dir).ok()?;
+    (found.is_dir() && found.uid() == user && found.mode() & 0o077 == 0).then_some(dir)
+}
+
+/// The cache of a user without a home that takes files. The temporary files of
+/// Windows are already of one user.
+#[cfg(not(unix))]
+pub fn private_folder() -> Option<PathBuf> {
+    let dir = std::env::temp_dir().join("dartforge-cache");
+    (dir.is_absolute() && std::fs::create_dir_all(&dir).is_ok()).then_some(dir)
+}
diff --git a/crates/elements/src/sdk.rs b/crates/elements/src/sdk.rs
index abe3838df..5e78bc9d9 100644
--- a/crates/elements/src/sdk.rs
+++ b/crates/elements/src/sdk.rs
@@ -662,7 +662,9 @@ impl SdkLayout {
                 self.platform_features(),
             )?;
         }
-        let dir = crate::SdkCache::directory().join("sdk-overlay");
+        let dir = crate::SdkCache::directory()
+            .ok_or("no folder for the sources of the SDK: set DARTFORGE_CACHE_DIR")?
+            .join("sdk-overlay");
         crate::sdk_symbols::write_by_content(&dir, original, &text)
             .ok_or_else(|| format!("could not write in {}", dir.display()))
     }
diff --git a/crates/elements/src/sdk_cache.rs b/crates/elements/src/sdk_cache.rs
index 19385db90..8e6840ae7 100644
--- a/crates/elements/src/sdk_cache.rs
+++ b/crates/elements/src/sdk_cache.rs
@@ -1,5 +1,5 @@
 //! Cache of the analyzed SDK: the units (`source + AST`) of each `dart:x`,
-//! serialized once into `target/dartforge/sdk-<hash>.bin`.
+//! serialized once into `sdk-<hash>.bin`, in [`SdkCache::directory`].
 //!
 //! What is saved is reading and parsing ~180 SDK files on every compilation;
 //! the outline (`build_outline`) and type resolution still run over the
@@ -14,9 +14,10 @@
 //! and in parallel, the closure of everything it will need.
 //!
 //! Invalidation: the file name carries a hash of `libraries.json`, of the
-//! SDK's `version` file, of the section name (`dartdevc`) and of `ast.rs`
-//! itself (any change to the tree changes the hash). A file that does not
-//! decode is ignored and rebuilt.
+//! SDK's `version` file, of the section name (`dartdevc`) and of the sources of
+//! the front end (another parser may make another tree from the same text, and
+//! the versions of the compiler of one user share the directory). A file that
+//! does not decode is ignored and rebuilt.
 use crate::load::string_lit_value;
 use crate::model::UnitRole;
 use crate::sdk::SdkLayout;
@@ -29,6 +30,9 @@ use std::path::{Path, PathBuf};
 /// Format version; changing it invalidates every cache.
 const FORMAT: u32 = 5; // 5: `Ast::loop_metadata`; 4: `Ast::local_metadata`; 3: patch parts with the `Patch` role (main had already gone to 2)
 
+/// How many analyzed SDKs the user's directory keeps, of some 10 MB each.
+const MOST_SDKS: usize = 16;
+
 /// An already analyzed SDK unit.
 #[derive(Serialize, Deserialize)]
 pub struct UnitCache {
@@ -147,7 +151,12 @@ impl SdkCache {
         // path, and two SDKs with the same `libraries.json` in different
         // directories (a simulated test SDK, for example) would produce the same
         // hash with paths that no longer exist.
+        // A relative one names another SDK in another directory.
         mix(sdk.root.to_string_lossy().as_bytes());
+        if sdk.root.is_relative() {
+            let root = std::path::absolute(&sdk.root).unwrap_or_default();
+            mix(root.to_string_lossy().as_bytes());
+        }
         mix(&std::fs::read(sdk.root.join("libraries.json")).unwrap_or_default());
         mix(&std::fs::read(sdk.root.join("../version")).unwrap_or_default());
         // The language version the units were parsed with, when it is not the
@@ -164,35 +173,42 @@ impl SdkCache {
             mix(original.to_string_lossy().as_bytes());
             mix(&std::fs::read(new_).unwrap_or_default());
         }
-        mix(include_str!("../../frontend/src/ast.rs").as_bytes());
-        mix(include_str!("../../frontend/src/text.rs").as_bytes());
-        mix(include_str!("../../frontend/src/features.rs").as_bytes());
+        mix(dartforge_frontend::SOURCES.as_bytes());
+        mix(include_str!("sdk_cache.rs").as_bytes());
         format!("{h:016x}")
     }
 
     /// Cache directory: `DARTFORGE_CACHE_DIR`; otherwise the `target/` the
     /// executable runs from (`target/release/dartforge.exe`, tests in
-    /// `target/debug/deps/`) plus `dartforge/`; otherwise `target/dartforge` in
-    /// the current directory.
-    pub fn directory() -> PathBuf {
-        if let Some(d) = std::env::var_os("DARTFORGE_CACHE_DIR") {
-            return PathBuf::from(d);
-        }
-        if let Ok(exe) = std::env::current_exe() {
-            let mut p = exe.as_path();
-            while let Some(parent) = p.parent() {
-                if parent.file_name().is_some_and(|n| n == "target") {
-                    return parent.join("dartforge");
-                }
-                p = parent;
-            }
+    /// `target/debug/deps/`) plus `dartforge/`; otherwise that of the user
+    /// ([`crate::distribution::cache_folder`]), one for every project. `None` when
+    /// the user has none, and never a place in the current directory.
+    pub fn directory() -> Option<PathBuf> {
+        Self::named_directory()
+            .or_else(|| crate::distribution::cache_folder().map(Path::to_path_buf))
+    }
+
+    /// The directory of `DARTFORGE_CACHE_DIR` or of the build that made the
+    /// executable.
+    fn named_directory() -> Option<PathBuf> {
+        if let Some(d) = std::env::var_os("DARTFORGE_CACHE_DIR").filter(|d| !d.is_empty()) {
+            return Some(PathBuf::from(d));
         }
-        PathBuf::from("target").join("dartforge")
+        let exe = std::env::current_exe().ok()?;
+        let target = exe
+            .ancestors()
+            .skip(1)
+            .find(|d| d.file_name().is_some_and(|n| n == "target"))?;
+        Some(target.join("dartforge"))
     }
 
-    /// Path of the cache file for this SDK and section.
+    /// Path of the cache file for this SDK and section. Without a
+    /// [`SdkCache::directory`] there is no such file.
     pub fn path(sdk: &SdkLayout, target: &str) -> PathBuf {
-        Self::directory().join(format!("sdk-{}.bin", Self::hash(sdk, target)))
+        let name = format!("sdk-{}.bin", Self::hash(sdk, target));
+        Self::directory()
+            .unwrap_or_else(std::env::temp_dir)
+            .join(name)
     }
 
     /// Reads and decodes the header of `path`; `None` if it does not exist or
@@ -207,6 +223,31 @@ impl SdkCache {
     ///
     /// Returns the cache ready for use (without rereading the file).
     pub fn build_and_write(sdk: &SdkLayout, path: &Path) -> Result<SdkCache, String> {
+        let bytes = Self::build(sdk)?;
+        if let Some(dir) = path.parent() {
+            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
+        }
+        // Atomic write: another process, or another thread, may be reading or writing the file.
+        let tmp = path.with_extension(format!(
+            "bin.{}.{:?}",
+            std::process::id(),
+            std::thread::current().id()
+        ));
+        let written = std::fs::write(&tmp, &bytes);
+        if written.is_err() || std::fs::rename(&tmp, path).is_err() {
+            let _ = std::fs::remove_file(&tmp);
+        }
+        written.map_err(|e| format!("{}: {e}", tmp.display()))?;
+        Self::of_built(bytes)
+    }
+
+    fn of_built(bytes: Vec<u8>) -> Result<SdkCache, String> {
+        Self::from_bytes_(bytes)
+            .ok_or_else(|| "freshly built SDK cache does not decode".to_string())
+    }
+
+    /// The contents of the file: the whole SDK analyzed.
+    fn build(sdk: &SdkLayout) -> Result<Vec<u8>, String> {
         let mut interner = Interner::new();
         let mut names_: Vec<&String> = sdk.libraries.keys().collect();
         names_.sort();
@@ -262,48 +303,83 @@ impl SdkCache {
             }
             libraries.push((name_.clone(), blob, deps));
         }
-        let bytes = {
-            let cab = Header {
-                format: FORMAT,
-                symbols: interner.texts().collect(),
-                libraries: libraries
-                    .iter()
-                    .map(|(n, b, d)| {
-                        (
-                            n.as_str(),
-                            b.as_slice(),
-                            d.iter().map(String::as_str).collect(),
-                        )
-                    })
-                    .collect(),
-            };
-            postcard::to_allocvec(&cab).map_err(|e| format!("serializing the SDK cache: {e}"))?
+        let cab = Header {
+            format: FORMAT,
+            symbols: interner.texts().collect(),
+            libraries: libraries
+                .iter()
+                .map(|(n, b, d)| {
+                    (
+                        n.as_str(),
+                        b.as_slice(),
+                        d.iter().map(String::as_str).collect(),
+                    )
+                })
+                .collect(),
         };
-        if let Some(dir) = path.parent() {
-            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
-        }
-        // Atomic write: another process, or another thread, may be reading or writing the file.
-        let tmp = path.with_extension(format!(
-            "bin.{}.{:?}",
-            std::process::id(),
-            std::thread::current().id()
-        ));
-        std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
-        if std::fs::rename(&tmp, path).is_err() {
-            let _ = std::fs::remove_file(&tmp);
-        }
-        Self::from_bytes_(bytes)
-            .ok_or_else(|| "freshly written SDK cache does not decode".to_string())
+        postcard::to_allocvec(&cab).map_err(|e| format!("serializing the SDK cache: {e}"))
     }
 
     /// Opens the cache of `sdk` (at [`SdkCache::path`]) or builds and writes
-    /// it. `Err` only when not even the SDK could be analyzed.
+    /// it, unless there is no directory for it.
     pub fn open_or_build(sdk: &SdkLayout, target: &str) -> Result<(SdkCache, bool), String> {
-        let path = Self::path(sdk, target);
+        let Some(dir) = Self::directory() else {
+            let built = Self::build(sdk).and_then(Self::of_built);
+            return built.map(|c| (c, false));
+        };
+        let path = dir.join(format!("sdk-{}.bin", Self::hash(sdk, target)));
+        let of_user = Self::named_directory().is_none();
         if let Some(c) = Self::open(&path) {
+            if of_user {
+                Self::used(&path);
+            }
             return Ok((c, true));
         }
-        Self::build_and_write(sdk, &path).map(|c| (c, false))
+        let built = Self::build_and_write(sdk, &path)?;
+        if of_user {
+            Self::keep_newest(&dir, &path);
+        }
+        Ok((built, false))
+    }
+
+    /// Dates a file of the user's directory that is read, once a day, for
+    /// [`Self::keep_newest`].
+    fn used(path: &Path) {
+        let now = std::time::SystemTime::now();
+        let old = |m: std::fs::Metadata| {
+            let age = now.duration_since(m.modified().ok()?).ok()?;
+            (age.as_secs() > 24 * 60 * 60).then_some(())
+        };
+        if std::fs::metadata(path).ok().and_then(old).is_some()
+            && let Ok(file) = std::fs::File::options().append(true).open(path)
+        {
+            let _ = file.set_modified(now);
+        }
+    }
+
+    /// Keeps the [`MOST_SDKS`] last used SDKs of the user's directory: each version
+    /// of the compiler, set of `-D` and SDK has its own, and nobody looks at that
+    /// directory. `written` stays.
+    fn keep_newest(dir: &Path, written: &Path) {
+        let is_ours = |path: &Path| {
+            let name = path.file_name().and_then(|name| name.to_str());
+            name.and_then(|name| name.strip_prefix("sdk-")?.strip_suffix(".bin"))
+                .is_some_and(|key| key.len() == 16 && key.bytes().all(|b| b.is_ascii_hexdigit()))
+        };
+        let mut found: Vec<_> = std::fs::read_dir(dir)
+            .into_iter()
+            .flatten()
+            .filter_map(|entry| {
+                let path = entry.ok()?.path();
+                let date = std::fs::metadata(&path).and_then(|m| m.modified()).ok()?;
+                (is_ours(&path) && path != written).then_some((date, path))
+            })
+            .collect();
+        found.sort();
+        let extra = (found.len() + 1).saturating_sub(MOST_SDKS);
+        for (_, path) in &found[..extra] {
+            let _ = std::fs::remove_file(path);
+        }
     }
 
     /// Interns the cache's symbols into `interner`, in the original order. Fails
diff --git a/crates/elements/src/sdk_symbols.rs b/crates/elements/src/sdk_symbols.rs
index 24d8ee650..70fe12ace 100644
--- a/crates/elements/src/sdk_symbols.rs
+++ b/crates/elements/src/sdk_symbols.rs
@@ -235,12 +235,21 @@ fn function_name(ast: &ast::Ast, f: ast::FunctionId, names: &Interner) -> Option
 /// Writes `text` to `dir/<hash>/<file>` unless it is already there, and
 /// returns the path. Concurrent compilations, in several processes or threads of
 /// one, write the same bytes: each one has its own temporary file, and the
-/// rename makes the write atomic.
+/// rename makes the write atomic. Where `dir` does not take the file, it goes to
+/// the folder of this user among the temporary ones: without the text the program
+/// would not be compiled, or would be compiled wrong.
 pub fn write_by_content(
     dir: &std::path::Path,
     file: &str,
     text: &str,
 ) -> Option<std::path::PathBuf> {
+    write_in(dir, file, text).or_else(|| {
+        let private = crate::distribution::private_folder()?;
+        write_in(&private.join(dir.file_name()?), file, text)
+    })
+}
+
+fn write_in(dir: &std::path::Path, file: &str, text: &str) -> Option<std::path::PathBuf> {
     use std::hash::{Hash, Hasher};
     use std::sync::atomic::{AtomicU64, Ordering};
     static WRITES: AtomicU64 = AtomicU64::new(0);
diff --git a/crates/emit_js/src/lib.rs b/crates/emit_js/src/lib.rs
index 0f6e7a7c3..e52ad5077 100644
--- a/crates/emit_js/src/lib.rs
+++ b/crates/emit_js/src/lib.rs
@@ -1087,14 +1087,12 @@ pub fn compile_with_options<R>(
     if let SdkBodies::Inferred { legacy_browsers } = sdk_bodies
         && std::env::var("DARTFORGE_JSPROD_SDK_PATCHES").map_or(true, |v| v != "0")
     {
-        sdk_patches::apply(
-            &mut sdk,
-            &dartforge_elements::SdkCache::directory().join("js-sdk-patches"),
-            legacy_browsers,
-        );
+        let dir = dartforge_elements::SdkCache::directory()
+            .ok_or("no folder for the corrected SDK: set DARTFORGE_CACHE_DIR")?;
+        sdk_patches::apply(&mut sdk, &dir.join("js-sdk-patches"), legacy_browsers)?;
     }
     rel.phase("SDK layout", t);
-    // Cache of the analyzed SDK (`target/dartforge/sdk-<hash>.bin`); the first
+    // Cache of the analyzed SDK (`sdk-<hash>.bin` in the cache directory); the first
     // compilation builds it. `DARTFORGE_SDK_CACHE=0` turns it off.
     let t = Instant::now();
     let cache = if std::env::var("DARTFORGE_SDK_CACHE").is_ok_and(|v| v == "0") {
diff --git a/crates/emit_js/src/sdk_patches.rs b/crates/emit_js/src/sdk_patches.rs
index 8b5c6fb62..d8a5d4d3a 100644
--- a/crates/emit_js/src/sdk_patches.rs
+++ b/crates/emit_js/src/sdk_patches.rs
@@ -5039,7 +5039,12 @@ fn switched_off(switch: Option<&str>) -> bool {
 /// are written once, by content, under `dir`. With `legacy_browsers`, also
 /// `LEGACY_PATCHES`. A patch that is not applied is a warning, unless it is of
 /// another version.
-pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
+///
+/// # Errors
+///
+/// A corrected file that cannot be written: without it the program would be compiled
+/// with the SDK as it is, and be wrong.
+pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) -> Result<(), String> {
     let mut by_file: Vec<(&str, Vec<Edit>)> = Vec::new();
     let legacy = if legacy_browsers { LEGACY_PATCHES } else { &[] };
     let legacy = legacy.iter().map(|p| (p, search_of(p)));
@@ -5084,19 +5089,15 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
         let Some(text) = text else {
             continue;
         };
-        match write_by_content(dir, file, &text) {
-            Some(path) => {
-                patched.push(original.clone());
-                sdk.replacements.insert(original, path);
-            }
-            None => eprintln!(
-                "warning: {file}: the corrections cannot be written in {}",
-                dir.display()
-            ),
-        }
+        let path = write_by_content(dir, file, &text).ok_or_else(|| {
+            let dir = dir.display();
+            format!("{file}: the corrections cannot be written in {dir}: set DARTFORGE_CACHE_DIR")
+        })?;
+        patched.push(original.clone());
+        sdk.replacements.insert(original, path);
     }
     if switched_off(NATIVE_TEXT) {
-        return;
+        return Ok(());
     }
     // The superclass exists only in a patched `interceptors.dart`.
     let interceptors =
@@ -5109,12 +5110,12 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
                 "warning: {}: {e}: the browser's classes were not corrected",
                 source.display()
             );
-            return;
+            return Ok(());
         }
     };
     // The correction that declares it was named above.
     if !has_superclass {
-        return;
+        return Ok(());
     }
     let mut without = Vec::new();
     for file in WEB_LIBRARIES {
@@ -5140,15 +5141,11 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
             continue;
         }
         let text = text.replace(WEB_SUPERCLASS.0, WEB_SUPERCLASS.1);
-        match write_by_content(dir, file, &text) {
-            Some(path) => {
-                sdk.replacements.insert(original, path);
-            }
-            None => eprintln!(
-                "warning: {file}: the corrections cannot be written in {}",
-                dir.display()
-            ),
-        }
+        let path = write_by_content(dir, file, &text).ok_or_else(|| {
+            let dir = dir.display();
+            format!("{file}: the corrections cannot be written in {dir}: set DARTFORGE_CACHE_DIR")
+        })?;
+        sdk.replacements.insert(original, path);
     }
     if !without.is_empty() {
         eprintln!(
@@ -5157,6 +5154,7 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
             WEB_SUPERCLASS.0
         );
     }
+    Ok(())
 }
 
 /// Recover the canonical source only for a byte-exact current compiler overlay.
@@ -5539,7 +5537,7 @@ mod tests {
         };
         let mut sdk = dartforge_elements::sdk::SdkLayout::load(&lib, "dartdevc").unwrap();
         let dir = tempfile::tempdir().unwrap();
-        super::apply(&mut sdk, dir.path(), false);
+        super::apply(&mut sdk, dir.path(), false).unwrap();
         for file in super::WEB_LIBRARIES {
             let original = super::normalize(&sdk.root.join(file));
             let text = std::fs::read_to_string(&sdk.replacements[&original]).unwrap();
diff --git a/crates/emit_js/tests/changed_sdk.rs b/crates/emit_js/tests/changed_sdk.rs
index 3eed94d27..a386a55c8 100644
--- a/crates/emit_js/tests/changed_sdk.rs
+++ b/crates/emit_js/tests/changed_sdk.rs
@@ -122,7 +122,8 @@ fn the_changed_files_of_the_sdk_have_no_new_diagnostic() {
         let dir = tempfile::tempdir().unwrap();
         let patched = |legacy_browsers| {
             let mut changed = SdkLayout::load(&lib, "dartdevc").unwrap();
-            dartforge_emit_js::sdk_patches::apply(&mut changed, dir.path(), legacy_browsers);
+            dartforge_emit_js::sdk_patches::apply(&mut changed, dir.path(), legacy_browsers)
+                .unwrap();
             changed
         };
         let control = with_a_mistake(patched(false), dir.path());
diff --git a/crates/emit_js_production/src/cache.rs b/crates/emit_js_production/src/cache.rs
index b1ba2c2bc..a33123649 100644
--- a/crates/emit_js_production/src/cache.rs
+++ b/crates/emit_js_production/src/cache.rs
@@ -89,8 +89,8 @@ fn check_hash(text: &str) -> u64 {
     fnv(0x84222325cbf29ce4, &[text.as_bytes()])
 }
 
-/// The cache directory (the same as the Dart SDK cache).
-pub fn directory() -> PathBuf {
+/// The cache directory (the same as the Dart SDK cache), if there is one.
+pub fn directory() -> Option<PathBuf> {
     dartforge_elements::sdk_cache::SdkCache::directory()
 }
 
@@ -206,7 +206,7 @@ pub fn load_in(dir: Option<&Path>, text: &str, per_member: bool) -> (SdkIndex, O
 /// `DARTFORGE_JSPROD_CACHE=0`.
 pub fn load(text: &str, per_member: bool) -> (SdkIndex, Origin) {
     let enabled = !std::env::var("DARTFORGE_JSPROD_CACHE").is_ok_and(|v| v == "0");
-    let dir = enabled.then(directory);
+    let dir = enabled.then(directory).flatten();
     load_in(dir.as_deref(), text, per_member)
 }
 
diff --git a/crates/emit_native/src/cache.rs b/crates/emit_native/src/cache.rs
index a115da0bb..a4639a2db 100644
--- a/crates/emit_native/src/cache.rs
+++ b/crates/emit_native/src/cache.rs
@@ -115,7 +115,7 @@ fn host_name() -> Option<Vec<u8>> {
 /// `DARTFORGE_NATIVE_CACHE`; in the distribution, the user cache
 /// (`~/.cache/dartforge/native`…); in a development tree,
 /// `$CARGO_TARGET_DIR/native_cache` or `target/native_cache` of the repository
-/// that compiled this binary.
+/// that compiled this binary; outside that repository, the user cache too.
 pub fn native_cache_dir() -> PathBuf {
     let base = host_cache_dir();
     if crate::target::is_cross() {
@@ -126,18 +126,27 @@ pub fn native_cache_dir() -> PathBuf {
 }
 
 fn host_cache_dir() -> PathBuf {
-    if let Some(d) = std::env::var_os("DARTFORGE_NATIVE_CACHE") {
+    // An empty variable would be the current directory.
+    let named = |variable: &str| std::env::var_os(variable).filter(|d| !d.is_empty());
+    let of_user = || Some(dartforge_elements::distribution::cache_folder()?.join("native"));
+    if let Some(d) = named("DARTFORGE_NATIVE_CACHE") {
         return PathBuf::from(d);
     }
     if dartforge_elements::distribution::root().is_some()
-        && let Some(c) = dartforge_elements::distribution::user_cache()
+        && let Some(c) = of_user()
     {
-        return c.join("native");
+        return c;
     }
-    if let Some(t) = std::env::var_os("CARGO_TARGET_DIR") {
+    if let Some(t) = named("CARGO_TARGET_DIR") {
         return PathBuf::from(t).join("native_cache");
     }
-    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/native_cache")
+    let sources = Path::new(env!("CARGO_MANIFEST_DIR"));
+    let of_build = || sources.join("../../target/native_cache");
+    if sources.is_dir() {
+        of_build()
+    } else {
+        of_user().unwrap_or_else(of_build)
+    }
 }
 
 pub struct RuntimeCache {
diff --git a/crates/frontend/build.rs b/crates/frontend/build.rs
new file mode 100644
index 000000000..f0bf6faac
--- /dev/null
+++ b/crates/frontend/build.rs
@@ -0,0 +1,31 @@
+//! The key of the sources of the front end, for whoever keeps its trees on disk.
+use std::path::{Path, PathBuf};
+
+fn files(dir: &Path, found: &mut Vec<PathBuf>) {
+    for entry in std::fs::read_dir(dir).expect("the sources") {
+        let path = entry.expect("the sources").path();
+        if path.is_dir() {
+            files(&path, found);
+        } else {
+            found.push(path);
+        }
+    }
+}
+
+fn main() {
+    println!("cargo::rerun-if-changed=src");
+    println!("cargo::rerun-if-changed=build.rs");
+    let mut found = Vec::new();
+    files(Path::new("src"), &mut found);
+    found.sort();
+    // FNV-1a, which does not change with the version of Rust.
+    let mut key: u64 = 0xcbf2_9ce4_8422_2325;
+    for path in found {
+        let name = path.to_string_lossy().replace('\\', "/");
+        let text = std::fs::read(&path).expect("a source");
+        for byte in name.bytes().chain([0]).chain(text).chain([0]) {
+            key = (key ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
+        }
+    }
+    println!("cargo::rustc-env=DARTFORGE_FRONTEND_SOURCES={key:016x}");
+}
diff --git a/crates/frontend/src/lib.rs b/crates/frontend/src/lib.rs
index bc0fc16e2..e4fb2de89 100644
--- a/crates/frontend/src/lib.rs
+++ b/crates/frontend/src/lib.rs
@@ -29,3 +29,7 @@ pub use dartforge_diagnostics::{Diagnostic, Span};
 pub use dartforge_intern::{Interner, SymbolId};
 pub use features::{Feature, LanguageVersion, LibraryFeatures};
 pub use text::DartStr;
+
+/// The key of the sources of this crate (`build.rs`): a tree kept on disk is the
+/// one this parser makes only when it was written under the same key.
+pub const SOURCES: &str = env!("DARTFORGE_FRONTEND_SOURCES");
~~~
