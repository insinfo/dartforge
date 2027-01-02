# CLI13 (#625): limite do cache do usuário (segunda parte da CLI02)

Regra: **cada tipo de entrada do cache do usuário guarda um número limitado, as usadas por último; só sai o que tem exatamente o nome que o compilador dá, e só dentro do cache do usuário.**

## 1. Causa provada
Entradas que nunca saem (main 7f503117c):
| Entrada | Quem escreve |
|---|---|
| `js-sdk-patches/<16>/…` e `sdk-overlay/<16>/…` | `elements/src/sdk_symbols.rs`, `write_in`: escreve e não remove nada |
| `lsp/reference-index-<16>.bin` | `lsp/src/semantic.rs` 2537–2546: `std::fs::write` direto, sem limite e sem troca de nome |
| `native/sdk_ids/<32>.tsv` | `emit_native/src/sdk_module.rs`, `sdk_class_ids` |
| `*.tmp`, `sdk-<16>.bin.<…>` de processo que morreu | os três acima e `sdk_cache.rs` |
Medido nesta máquina: 325 índices do LSP, 117 MB. Já têm limite e não mudam: `sdk-*.bin` (16), `native/obj`, `native/sdk`, `native/thinlto` (4 GB, 168 h).
A pasta das macros, que fica ao lado do arquivo de entrada, é outro defeito e tem a sua issue (CLI14): juntar os programas numa pasta só pede uma pasta por programa, como a revisão mostrou.

## 2. Oficial
O que é do usuário (`~/.dartServer`) o servidor de análise limita por tamanho: `EvictingFileByteStore` com 4 GB, os menos usados saem primeiro (3.14.5, `analysis_server.dart` 730 e 767; `file_byte_store.dart` 153). Aqui o limite é por número, porque as entradas de um tipo têm tamanho parecido.

## 3. Regra por tipo
| Tipo | Ficam | Descanso mínimo de quem sai | Por quê |
|---|---:|---|---|
| `sdk-*.bin` | 16 | nenhum | lido inteiro de uma vez (como hoje) |
| fontes corrigidas | 512 (uns 10 compiladores) | 7 dias | o compilador recebe o caminho e lê depois: o que foi usado há pouco não pode sair |
| índices do LSP | 32 | nenhum | lido inteiro; quem perde refaz |
| `sdk_ids` | 16 | nenhum | lido inteiro |
Uso: a leitura renova a data do arquivo, no máximo uma vez por dia; uma pasta tem a data do arquivo mais novo dela, e a sua própria se está vazia. A entrada que acabou de ser escrita nunca sai. A data é lida de novo antes de apagar. Inacabado: sai depois de um dia (o temporário de uma fonte corrigida está dentro da pasta da chave e sai com ela).
Onde não vale: o que `DARTFORGE_CACHE_DIR`, `DARTFORGE_NATIVE_CACHE` ou `CARGO_TARGET_DIR` nomeiam, mesmo dentro do cache do usuário, e `target/` (são de quem os fez); nome que não é nosso; links (não são seguidos nem apagados).

## 4. Lugares
Os do diff, no fim. `of_user` cobre `user_cache()` e a pasta particular dos temporários, sem criar nenhuma das duas. `limit_once`: a primeira compilação de uma versão nova escreve uns 50 arquivos; a pasta é percorrida uma vez, e não 50.
Não muda: texto gerado, `effects.tsv`, `ownership.tsv`, manifesto, `sdk_patches.rs`, `production_levels.tsv`, modos de memória, AOT, JIT, níveis, `--legacy-browsers`. A chave do SDK analisado inclui o texto de `sdk_cache.rs`: cada um é refeito uma vez.

APIs usadas: `distribution::{user_cache (73), private_folder}`, `SdkCache::{open,build_and_write}`, `memory::file_bytes` e `index_cache_path` (`lsp/src/semantic.rs` 2306), `IdTable::from_string`; da biblioteca: `File::set_modified`, `Metadata::modified`, `symlink_metadata`, `SystemTime::duration_since`, `Path::strip_prefix`.

## 5. Previsto
- Passam os 3 testes novos de `user_cache.rs` nos três sistemas (o de links só em Unix); os de `cache_location.rs` e do LSP não mudam.
- Com tudo no cache: uma leitura de metadados a mais por arquivo corrigido (uns 50, menos de 1 ms). Com a pasta cheia, a primeira escrita de uma versão nova percorre 512 entradas uma vez.

## 6. Teste de mesa
| Caso | Resultado |
|---|---|
| 325 índices, e a primeira busca de um projeto novo escreve o dele | ficam os 32 últimos, com o novo. Uma sessão que só lê não apaga nada |
| 600 fontes corrigidas, 300 usadas nesta semana | saem as 88 mais antigas, todas com mais de 7 dias |
| as 600 usadas nesta semana | nenhuma sai |
| dois processos limpam ao mesmo tempo | o segundo não acha o que apagar e segue |
| entrada velha que outro processo usa enquanto este limpa | `used` a datou, e a data é lida de novo antes de apagar: não sai. Sobra o instante entre as duas chamadas, e só para uma entrada sem uso há 7 dias numa pasta com mais de 512 |
| dois arquivos com o mesmo texto na mesma chave | vale a data do mais novo |
| pasta de chave vazia, de uma escrita que falhou | conta como entrada, com a data dela |
| forma antiga `<16>-classes.dart` | conta como entrada e sai com a idade |
| `photos/`, `sdk-abc.bin`, chave com maiúscula | ficam |
| relógio que voltou | as outras têm data no futuro: renovadas no próximo uso. A recém-escrita fica |
| disco só de leitura | nada é datado nem apagado, e nada falha |
| `dartforge-cache-501` nos temporários | limitada como o cache do usuário (hoje só `sdk-*.bin`) |
| `DARTFORGE_CACHE_DIR=~/.cache/dartforge/ci` | nada sai de lá |

Limite aceito: uma sessão aberta há mais de 7 dias sem recompilar, com mais de dez compiladores diferentes usados nesse tempo, pode não achar mais uma fonte corrigida.

Os quatro motivos de recusa: nenhuma assertiva existente mudou; falhar em apagar não esconde erro de compilação (só deixa a entrada); nenhuma otimização depende disto; a regra é por tipo de entrada, e não pelo índice do LSP.

## 7. Discussão
Uma revisão (sonnet, só leitura). Objeções e respostas:
| Objeção | Resposta |
|---|---|
| macros de dois programas na mesma pasta se atropelam | aceita; a parte das macros saiu daqui e virou CLI14 |
| pasta nomeada pelo usuário dentro do cache do usuário seria podada | aceita: `of_user` exclui o que as três variáveis nomeiam |
| a entrada recém-escrita pode sair com o relógio atrasado | aceita: `limit` recebe a entrada e nunca a apaga (teste) |
| entrada usada entre a listagem e a remoção | aceita: a data é lida de novo antes de apagar |
| `last_use` lia só o primeiro arquivo da pasta; duas fontes iguais dividem a chave; pasta vazia ficava para sempre | aceita: a data mais nova de todos, e a da pasta vazia (teste) |
| `dartforge-cache` sem número vale em qualquer sistema | aceita: a regra do nome fica ao lado de `private_folder`, por sistema |
| `SdkCache::directory()` não devolve o cache do usuário | recusada: a cópia lida era anterior à CLI02a, que está no main |

## Diff
```diff
diff --git a/crates/elements/src/distribution.rs b/crates/elements/src/distribution.rs
index edca710b8..c100452f9 100644
--- a/crates/elements/src/distribution.rs
+++ b/crates/elements/src/distribution.rs
@@ -153,3 +153,14 @@ pub fn private_folder() -> Option<PathBuf> {
     let dir = std::env::temp_dir().join("dartforge-cache");
     (dir.is_absolute() && std::fs::create_dir_all(&dir).is_ok()).then_some(dir)
 }
+
+/// Whether `path` is in a folder with the name of [`private_folder`].
+pub(crate) fn in_private_folder(path: &Path) -> bool {
+    let inside = path.strip_prefix(std::env::temp_dir()).ok();
+    let name = inside.and_then(|p| p.components().next()?.as_os_str().to_str());
+    let user = name.and_then(|name| name.strip_prefix("dartforge-cache"));
+    user.is_some_and(|user| match user.strip_prefix('-') {
+        Some(number) => !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()),
+        None => user.is_empty() && cfg!(not(unix)),
+    })
+}
diff --git a/crates/elements/src/lib.rs b/crates/elements/src/lib.rs
index 3d9358352..c95d4d8aa 100644
--- a/crates/elements/src/lib.rs
+++ b/crates/elements/src/lib.rs
@@ -32,6 +32,7 @@ pub mod sdk_discovery;
 pub mod sdk_symbols;
 pub mod switches;
 pub mod unit_cache;
+pub mod user_cache;
 
 pub use config::*;
 pub use load::*;
diff --git a/crates/elements/src/sdk_cache.rs b/crates/elements/src/sdk_cache.rs
index 8e6840ae7..a7d24e485 100644
--- a/crates/elements/src/sdk_cache.rs
+++ b/crates/elements/src/sdk_cache.rs
@@ -21,17 +21,29 @@
 use crate::load::string_lit_value;
 use crate::model::UnitRole;
 use crate::sdk::SdkLayout;
+use crate::user_cache::{Entry, Kept, is_key};
 use dartforge_frontend::ast::{Ast, CompilationUnit, DirectiveKind};
 use dartforge_intern::Interner;
 use serde::{Deserialize, Serialize};
 use std::collections::HashMap;
 use std::path::{Path, PathBuf};
+use std::time::Duration;
 
 /// Format version; changing it invalidates every cache.
 const FORMAT: u32 = 5; // 5: `Ast::loop_metadata`; 4: `Ast::local_metadata`; 3: patch parts with the `Patch` role (main had already gone to 2)
 
-/// How many analyzed SDKs the user's directory keeps, of some 10 MB each.
-const MOST_SDKS: usize = 16;
+/// The analyzed SDKs in the user's directory, of some 10 MB each: each version of the
+/// compiler, set of `-D` and SDK has its own. The whole file is read at once.
+const IN_USER_CACHE: Kept = Kept {
+    most: 16,
+    rest: Duration::ZERO,
+    name: |name| match name.strip_prefix("sdk-")?.split_once(".bin")? {
+        (key, "") => is_key(key, 16).then_some(Entry::Whole),
+        (key, unfinished) => {
+            (is_key(key, 16) && unfinished.starts_with('.')).then_some(Entry::Unfinished)
+        }
+    },
+};
 
 /// An already analyzed SDK unit.
 #[derive(Serialize, Deserialize)]
@@ -328,60 +340,15 @@ impl SdkCache {
             return built.map(|c| (c, false));
         };
         let path = dir.join(format!("sdk-{}.bin", Self::hash(sdk, target)));
-        let of_user = Self::named_directory().is_none();
         if let Some(c) = Self::open(&path) {
-            if of_user {
-                Self::used(&path);
-            }
+            crate::user_cache::used(&path);
             return Ok((c, true));
         }
         let built = Self::build_and_write(sdk, &path)?;
-        if of_user {
-            Self::keep_newest(&dir, &path);
-        }
+        IN_USER_CACHE.limit(&dir, &path);
         Ok((built, false))
     }
 
-    /// Dates a file of the user's directory that is read, once a day, for
-    /// [`Self::keep_newest`].
-    fn used(path: &Path) {
-        let now = std::time::SystemTime::now();
-        let old = |m: std::fs::Metadata| {
-            let age = now.duration_since(m.modified().ok()?).ok()?;
-            (age.as_secs() > 24 * 60 * 60).then_some(())
-        };
-        if std::fs::metadata(path).ok().and_then(old).is_some()
-            && let Ok(file) = std::fs::File::options().append(true).open(path)
-        {
-            let _ = file.set_modified(now);
-        }
-    }
-
-    /// Keeps the [`MOST_SDKS`] last used SDKs of the user's directory: each version
-    /// of the compiler, set of `-D` and SDK has its own, and nobody looks at that
-    /// directory. `written` stays.
-    fn keep_newest(dir: &Path, written: &Path) {
-        let is_ours = |path: &Path| {
-            let name = path.file_name().and_then(|name| name.to_str());
-            name.and_then(|name| name.strip_prefix("sdk-")?.strip_suffix(".bin"))
-                .is_some_and(|key| key.len() == 16 && key.bytes().all(|b| b.is_ascii_hexdigit()))
-        };
-        let mut found: Vec<_> = std::fs::read_dir(dir)
-            .into_iter()
-            .flatten()
-            .filter_map(|entry| {
-                let path = entry.ok()?.path();
-                let date = std::fs::metadata(&path).and_then(|m| m.modified()).ok()?;
-                (is_ours(&path) && path != written).then_some((date, path))
-            })
-            .collect();
-        found.sort();
-        let extra = (found.len() + 1).saturating_sub(MOST_SDKS);
-        for (_, path) in &found[..extra] {
-            let _ = std::fs::remove_file(path);
-        }
-    }
-
     /// Interns the cache's symbols into `interner`, in the original order. Fails
     /// (returns `false`) if `interner` already had other symbols and the ids do
     /// not match — in that case the cache cannot be used in this load.
diff --git a/crates/elements/src/sdk_symbols.rs b/crates/elements/src/sdk_symbols.rs
index 70fe12ace..78d87819e 100644
--- a/crates/elements/src/sdk_symbols.rs
+++ b/crates/elements/src/sdk_symbols.rs
@@ -249,6 +249,21 @@ pub fn write_by_content(
     })
 }
 
+/// The corrected files in the user's directory: some 50 for each version of the
+/// compiler and of the SDK, and 5 MB. A compilation reads them after all were made, so
+/// none of the last days goes. An entry was `<key>-<file>`, and now is `<key>/<file>`.
+const IN_USER_CACHE: crate::user_cache::Kept = crate::user_cache::Kept {
+    most: 512,
+    rest: std::time::Duration::from_secs(7 * 24 * 60 * 60),
+    name: |name| {
+        let old = name
+            .split_once('-')
+            .filter(|(_, file)| file.ends_with(".dart"));
+        let key = old.map_or(name, |(key, _)| key);
+        crate::user_cache::is_key(key, 16).then_some(crate::user_cache::Entry::Whole)
+    },
+};
+
 fn write_in(dir: &std::path::Path, file: &str, text: &str) -> Option<std::path::PathBuf> {
     use std::hash::{Hash, Hasher};
     use std::sync::atomic::{AtomicU64, Ordering};
@@ -258,6 +273,7 @@ fn write_in(dir: &std::path::Path, file: &str, text: &str) -> Option<std::path::
     let path = dir.join(format!("{:016x}", h.finish())).join(file);
     let written = || std::fs::read_to_string(&path).is_ok_and(|t| t == text);
     if written() {
+        crate::user_cache::used(&path);
         return Some(path);
     }
     std::fs::create_dir_all(path.parent()?).ok()?;
@@ -271,6 +287,7 @@ fn write_in(dir: &std::path::Path, file: &str, text: &str) -> Option<std::path::
             return None;
         }
     }
+    IN_USER_CACHE.limit_once(dir, &path);
     Some(path)
 }
 
diff --git a/crates/elements/src/user_cache.rs b/crates/elements/src/user_cache.rs
new file mode 100644
index 000000000..a7d605d13
--- /dev/null
+++ b/crates/elements/src/user_cache.rs
@@ -0,0 +1,255 @@
+//! The limit of what the compiler keeps in the user's cache
+//! ([`crate::distribution::user_cache`]): each version of it, each SDK and each project
+//! leaves its own entries there, and nobody looks at that folder (CLI13). What
+//! `DARTFORGE_CACHE_DIR` names, and the `target/` of a build, are of who made them.
+
+use std::path::{Path, PathBuf};
+use std::sync::{Mutex, PoisonError};
+use std::time::{Duration, SystemTime};
+
+const DAY: Duration = Duration::from_secs(24 * 60 * 60);
+
+/// What a name of a folder of the cache is.
+pub enum Entry {
+    /// A finished entry.
+    Whole,
+    /// The file that a process writes before it gives it the name of the entry.
+    Unfinished,
+}
+
+/// The entries of one kind that a folder of the user's cache keeps.
+pub struct Kept {
+    /// How many stay, the last used ones.
+    pub most: usize,
+    /// How long nobody used one that goes. Zero where each use reads the whole entry at
+    /// once; [`used`] dates an entry once a day, so less than that says nothing.
+    pub rest: Duration,
+    /// What the compiler calls so. `None`: the entry is not ours, and stays.
+    pub name: fn(&str) -> Option<Entry>,
+}
+
+/// Whether `text` is a key of `digits` hexadecimal digits, as the compiler writes it.
+pub fn is_key(text: &str, digits: usize) -> bool {
+    text.len() == digits && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
+}
+
+/// Whether `path` is in the cache of the user, or in the folder that takes its place
+/// ([`crate::distribution::private_folder`]), and in none that the user named. Nothing is
+/// made for the question.
+fn of_user(path: &Path) -> bool {
+    let named = [
+        "DARTFORGE_CACHE_DIR",
+        "DARTFORGE_NATIVE_CACHE",
+        "CARGO_TARGET_DIR",
+    ];
+    let named = (named.iter().filter_map(std::env::var_os))
+        .any(|dir| !dir.is_empty() && path.starts_with(dir));
+    !named
+        && (crate::distribution::user_cache().is_some_and(|cache| path.starts_with(cache))
+            || crate::distribution::in_private_folder(path))
+}
+
+/// Dates `file`, a file of the user's cache that is read, for [`Kept::limit`].
+pub fn used(file: &Path) {
+    if of_user(file) {
+        date(file, SystemTime::now());
+    }
+}
+
+fn date(file: &Path, now: SystemTime) {
+    let old = std::fs::metadata(file)
+        .and_then(|m| m.modified())
+        // A date in the future is the one of a wrong clock.
+        .is_ok_and(|date| now.duration_since(date).map_or(true, |age| age > DAY));
+    if old && let Ok(file) = std::fs::File::options().append(true).open(file) {
+        let _ = file.set_modified(now);
+    }
+}
+
+/// When `entry` was last used: the date of a file, and the newest one of the files inside a
+/// folder, or its own when it has none. `None` for a link, which is not ours.
+fn last_use(entry: &Path) -> Option<SystemTime> {
+    let found = std::fs::symlink_metadata(entry).ok()?;
+    if !found.is_dir() {
+        return found.is_file().then(|| found.modified().ok())?;
+    }
+    let inside = std::fs::read_dir(entry).into_iter().flatten().flatten();
+    (inside.filter_map(|e| last_use(&e.path())).max()).or_else(|| found.modified().ok())
+}
+
+impl Kept {
+    /// Removes from `dir`, after the new entry `written`, those that are too many. Does
+    /// nothing outside the user's cache. What cannot be removed stays for the next time.
+    pub fn limit(&self, dir: &Path, written: &Path) {
+        if of_user(dir) {
+            self.limit_at(dir, written, SystemTime::now());
+        }
+    }
+
+    /// [`Kept::limit`] where a run makes many entries: only after the first one.
+    pub fn limit_once(&self, dir: &Path, written: &Path) {
+        static DONE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
+        let mut done = DONE.lock().unwrap_or_else(PoisonError::into_inner);
+        if !done.iter().any(|d| d == dir) {
+            done.push(dir.to_path_buf());
+            drop(done);
+            self.limit(dir, written);
+        }
+    }
+
+    fn limit_at(&self, dir: &Path, written: &Path, now: SystemTime) {
+        let mut whole: Vec<(SystemTime, PathBuf)> = Vec::new();
+        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
+            let Some(kind) = entry.file_name().to_str().and_then(self.name) else {
+                continue;
+            };
+            let path = entry.path();
+            // A clock that went back may have made it the oldest one.
+            if written.starts_with(&path) {
+                continue;
+            }
+            let Some(date) = last_use(&path) else {
+                continue;
+            };
+            match kind {
+                Entry::Whole => whole.push((date, path)),
+                // A process that died left it.
+                Entry::Unfinished => {
+                    if now.duration_since(date).is_ok_and(|age| age > DAY) {
+                        remove(&path);
+                    }
+                }
+            }
+        }
+        whole.sort();
+        let extra = (whole.len() + 1).saturating_sub(self.most);
+        for (date, path) in whole.iter().take(extra) {
+            // Another process may have used it since.
+            if now.duration_since(*date).is_ok_and(|age| age >= self.rest)
+                && last_use(path) == Some(*date)
+            {
+                remove(path);
+            }
+        }
+    }
+}
+
+fn remove(entry: &Path) {
+    let _ = if entry.is_dir() {
+        std::fs::remove_dir_all(entry)
+    } else {
+        std::fs::remove_file(entry)
+    };
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    const KEPT: Kept = Kept {
+        most: 3,
+        rest: Duration::from_secs(7 * 24 * 60 * 60),
+        name: |name| match name.split_once('.') {
+            None => is_key(name, 16).then_some(Entry::Whole),
+            Some((key, "tmp")) => is_key(key, 16).then_some(Entry::Unfinished),
+            Some(_) => None,
+        },
+    };
+
+    /// A folder of the test with files, each one as old as it says, in days.
+    fn folder(name: &str, now: SystemTime, files: &[(&str, u32)]) -> PathBuf {
+        let root = std::env::temp_dir().join(format!("df-kept-{name}-{}", std::process::id()));
+        let _ = std::fs::remove_dir_all(&root);
+        for (file, days) in files {
+            let path = root.join(file);
+            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
+            let written = std::fs::File::create(&path).unwrap();
+            written.set_modified(now - DAY * *days).unwrap();
+        }
+        root
+    }
+
+    fn names(root: &Path) -> Vec<String> {
+        let entries = std::fs::read_dir(root).unwrap();
+        let mut names: Vec<_> = entries
+            .map(|e| e.unwrap().file_name().into_string().unwrap())
+            .collect();
+        names.sort();
+        names
+    }
+
+    #[test]
+    fn the_last_used_entries_stay_and_only_ours_go() {
+        let now = SystemTime::now();
+        let root = folder(
+            "old",
+            now,
+            &[
+                ("0000000000000001/a/b.dart", 40),
+                ("0000000000000002/b.dart", 30),
+                ("0000000000000003/b.dart", 50),
+                ("0000000000000004/b.dart", 10),
+                ("0000000000000005", 400),
+                // Not names of the compiler.
+                ("000000000000000A/b.dart", 90),
+                ("00000000000000001/b.dart", 90),
+                ("photos/b.jpg", 90),
+                ("0000000000000001.dart", 90),
+                // Another file with the same text, used today.
+                ("0000000000000003/c.dart", 0),
+                // A process that died, and one that writes now.
+                ("0000000000000006.tmp", 2),
+                ("0000000000000007.tmp", 0),
+            ],
+        );
+        // The new one is the oldest for a clock that went back.
+        KEPT.limit_at(&root, &root.join("0000000000000005"), now);
+        let left = [
+            "00000000000000001",
+            "0000000000000001.dart",
+            "0000000000000003",
+            "0000000000000004",
+            "0000000000000005",
+            "0000000000000007.tmp",
+            "000000000000000A",
+            "photos",
+        ];
+        assert_eq!(names(&root), left);
+        std::fs::remove_dir_all(&root).unwrap();
+    }
+
+    #[test]
+    fn what_was_used_in_the_last_days_stays() {
+        let now = SystemTime::now();
+        let keys: Vec<String> = (0..9).map(|n| format!("{n:016x}")).collect();
+        let files: Vec<(&str, u32)> = keys.iter().map(|k| (k.as_str(), 6)).collect();
+        let root = folder("recent", now, &files);
+        let written = root.join(&keys[0]);
+        KEPT.limit_at(&root, &written, now);
+        assert_eq!(names(&root), keys);
+        // The use of one of them dates it, and two days later the others are too old.
+        date(&root.join(&keys[4]), now);
+        KEPT.limit_at(&root, &written, now + DAY * 2);
+        let left = names(&root);
+        assert_eq!(left.len(), 3);
+        assert!(left.contains(&keys[0]) && left.contains(&keys[4]));
+        std::fs::remove_dir_all(&root).unwrap();
+    }
+
+    #[cfg(unix)]
+    #[test]
+    fn nothing_goes_through_a_link() {
+        let now = SystemTime::now();
+        let root = folder("link", now, &[("elsewhere/b.dart", 90)]);
+        let cache = root.join("cache");
+        std::fs::create_dir(&cache).unwrap();
+        let links: Vec<String> = (0..5).map(|n| format!("{n:016x}")).collect();
+        for link in &links {
+            std::os::unix::fs::symlink(root.join("elsewhere"), cache.join(link)).unwrap();
+        }
+        KEPT.limit_at(&cache, &root, now);
+        assert_eq!(names(&cache), links);
+        assert_eq!(names(&root.join("elsewhere")), ["b.dart"]);
+        std::fs::remove_dir_all(&root).unwrap();
+    }
+}
diff --git a/crates/emit_native/src/sdk_module.rs b/crates/emit_native/src/sdk_module.rs
index bfa644a3a..2884ca800 100644
--- a/crates/emit_native/src/sdk_module.rs
+++ b/crates/emit_native/src/sdk_module.rs
@@ -15,6 +15,7 @@
 use crate::generator::{Format, Generation, Generator};
 use dartforge_elements::environment::{CompilationEnvironment, EnvironmentTarget};
 use dartforge_elements::sdk::SdkLayout;
+use dartforge_elements::user_cache::{Entry, Kept, is_key};
 use std::path::{Path, PathBuf};
 
 mod context_calls;
@@ -399,6 +400,18 @@ fn load_source_libraries(
     Ok((program, interner))
 }
 
+/// The id tables in the user's directory, of some 100 KB each, read whole.
+const IDS_IN_USER_CACHE: Kept = Kept {
+    most: 16,
+    rest: std::time::Duration::ZERO,
+    name: |name| match name.split_once('.')? {
+        (key, "tsv") => is_key(key, 32).then_some(Entry::Whole),
+        (key, unfinished) => {
+            (is_key(key, 32) && unfinished.ends_with(".tmp")).then_some(Entry::Unfinished)
+        }
+    },
+};
+
 /// The id table of the source SDK classes (`context::IdTable`),
 /// computed once per content of the SDK, of the overlay and of the compiler,
 /// and kept in `<cache native>/sdk_ids/<key>.tsv`. The program uses it to
@@ -443,7 +456,10 @@ pub fn sdk_class_ids(
         .ok()
         .and_then(|t| IdTable::from_string(&t))
     {
-        Some(t) => t,
+        Some(t) => {
+            dartforge_elements::user_cache::used(&file);
+            t
+        }
         None => {
             let lib_dir_c = lib_dir.to_path_buf();
             let t = std::thread::Builder::new()
@@ -476,6 +492,7 @@ pub fn sdk_class_ids(
             if std::fs::rename(&tmp, &file).is_err() {
                 let _ = std::fs::remove_file(&tmp);
             }
+            IDS_IN_USER_CACHE.limit(&dir, &file);
             t
         }
     };
diff --git a/crates/lsp/src/semantic.rs b/crates/lsp/src/semantic.rs
index e285bce5e..10e30121c 100644
--- a/crates/lsp/src/semantic.rs
+++ b/crates/lsp/src/semantic.rs
@@ -10,6 +10,7 @@ use dartforge_elements::{
     load::load_lenient_outline,
     model::{Program, UnitId},
     sdk::SdkLayout,
+    user_cache::{Entry, Kept, is_key},
 };
 use dartforge_intern::Interner;
 use url::Url;
@@ -2302,6 +2303,33 @@ fn run_index_child(exe: &std::path::Path, request: &IndexRequest) -> Option<Vec<
     output.status.success().then_some(output.stdout)
 }
 
+/// The indexes in the user's directory, one for each project that was opened.
+const IN_USER_CACHE: Kept = Kept {
+    most: 32,
+    rest: std::time::Duration::ZERO,
+    name: |name| match name.strip_prefix("reference-index-")?.split_once(".bin")? {
+        (key, "") => is_key(key, 16).then_some(Entry::Whole),
+        (key, unfinished) => {
+            (is_key(key, 16) && unfinished.starts_with('.')).then_some(Entry::Unfinished)
+        }
+    },
+};
+
+/// Keeps `index` in `path`, whole or not at all: another editor may read it.
+fn keep_index(path: &std::path::Path, index: &[u8]) {
+    let Some(dir) = path.parent() else {
+        return;
+    };
+    let _ = std::fs::create_dir_all(dir);
+    let unfinished = path.with_extension(format!("bin.{}", std::process::id()));
+    let moved =
+        std::fs::write(&unfinished, index).and_then(|()| std::fs::rename(&unfinished, path));
+    if moved.is_err() {
+        let _ = std::fs::remove_file(&unfinished);
+    }
+    IN_USER_CACHE.limit(dir, path);
+}
+
 /// Where the index of `root` is kept between sessions (the user's cache).
 fn index_cache_path(root: &std::path::Path, sdk: &std::path::Path) -> Option<std::path::PathBuf> {
     let key = format!("{}\n{}", root.display(), sdk.display());
@@ -2325,7 +2353,9 @@ fn load_cached_index(
     documents: &DocumentStore,
     entry: &std::path::Path,
 ) -> Option<crate::reference_index::ReferenceIndex> {
-    let bytes = crate::memory::file_bytes(&index_cache_path(root, sdk)?)?;
+    let path = index_cache_path(root, sdk)?;
+    let bytes = crate::memory::file_bytes(&path)?;
+    dartforge_elements::user_cache::used(&path);
     let index = crate::reference_index::ReferenceIndex::decode(&bytes)?;
     if index.root != root || !index.package_configuration_current(entry) {
         return None;
@@ -2539,8 +2569,7 @@ impl SemanticAnalyzer {
                 std::thread::spawn(move || {
                     let bytes = run_index_child(&exe, &request);
                     if let (Some(b), Some(c)) = (&bytes, cache) {
-                        let _ = c.parent().map(std::fs::create_dir_all);
-                        let _ = std::fs::write(c, b);
+                        keep_index(&c, b);
                     }
                     let _ = sender.send(bytes);
                 });
```
