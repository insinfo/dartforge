# FE81, segunda parte, e FE95 (fecha a #199 e a #315): a parte de outra biblioteca não empresta os seus nomes

Entra depois do `fe81.diff` do lote 5, que publica o erro na diretiva. Aqui falta o resto: os nomes que só essa parte declara continuam visíveis.

Programa mínimo, `dart analyze` 3.6.2 e 3.14.5 contra o nosso:

```dart
// lib/l.dart
part 'q.dart';
var x = p;      // oficial: undefined_identifier em `p`

// lib/q.dart
part of 'other.dart';
int p = 1;
```

## 1. Causa
`load_lenient_` (`crates/elements/src/load.rs:1046` a `:1082`) chama `verify_part_of`, guarda o erro e **mesmo assim** põe a unidade em `libr.units`. Seguindo o programa: a diretiva de `l.dart` lê `q.dart`; `verify_part_of` (`:2251`) compara `other.dart` com `l.dart` e devolve `PART_OF_DIFFERENT_LIBRARY`; a linha `libr.units.insert(unit_idx + included, p_uid)` junta `q.dart` à biblioteca; `build_outline` declara `p` nela; `var x = p` resolve sem erro.

O outro lado já está certo: `analyze_canonical` (`crates/parity/src/analysis.rs:1971`) analisa como biblioteca própria a parte que ninguém inclui (`part_has_library`, `:1574`). Hoje ela é lida duas vezes, uma em cada biblioteca, e `unit_of` (`:2421`) fica com a última que encontra.

## 2. Oficial
Igual no analisador 6.11.0 (o do 3.6.2) e no 3.14.5:

- `PartIncludeWithFile.includedPart` só devolve a parte se `kind is PartFileKind && kind.isPartOf(container)` (`file_state.dart:2289` no 6.11.0; `:2125` no 3.14.5). Um arquivo sem `part of` também fica de fora.
- `isPartOf`: por nome, `container is LibraryFileKind && unlinked.name == container.name` (`:2384`; `:2217`); por endereço, `uriFile == container.file` (`:2442`; `:2272`); endereço que não resolve, `false` (`:2458`; `:2285`).
- A parte sem dona é analisada por `kind.library ?? kind.asLibrary` (`driver.dart:1335`; `:1358`).
- A mesma parte errada escrita duas vezes dá o erro de outra biblioteca nas duas linhas, e não `duplicate_part`: o teste de repetida só olha `_libraryFiles` (`library_analyzer.dart:1034` a `:1071` no 6.11.0; `:1168` a `:1205` no 3.14.5).

## 3. Regra
**No `analyze`, só é unidade da biblioteca a parte que diz pertencer a ela.** A outra sai do programa por ali; se foi pedida, entra como biblioteca própria ou pela sua dona.

Não vale para:
- **a compilação**: o CFE dá o erro na diretiva e não junta a parte (`source_compilation_unit.dart:914` a `:984`, 3.14.5). Nós juntamos e paramos no mesmo erro: nenhum programa muda de aceito para recusado, nem o contrário. **Uma exceção:** `part of '${x}.dart'` passava sem erro, e agora é recusado, como pelo CFE e pelo `dart analyze`;
- **as bibliotecas do SDK**, cujas partes têm um teste mais largo (`verify_part_of`, ramo `is_sdk`);
- **`import augment`**, que é experimento;
- **o caminho de reserva das consultas do editor** (`lsp/src/project.rs`), que monta o seu próprio `SdkLayout`. Só é usado quando o programa residente não responde; aí a consulta ainda acha os nomes da parte errada.

Três regras menores, da mesma causa (o lugar decide quem é a dona):
- **`file:` vale dentro de um pacote, só no `analyze`** (`by_file`): o analisador compara arquivos, e a compilação compara endereços. `part of 'file:///…/lib/l.dart'` é aceito pelo `dart analyze` e recusado pela VM.
- **`part of 'a.dart?q'`, `'a.dart/'`** e, fora de um pacote, `'a.dart#'` são aceitos pelo `dart analyze`, como em qualquer diretiva: `part_of_names` usa `file_of_directive`. `'a.dart#f'` não nomeia arquivo. A compilação recusa todos, como a VM (22 programas nas duas versões; em alguns o próprio CFE quebra, UP152).
- **`part  of`**, com mais de um espaço ou em duas linhas, também é parte (`is_part`, agora uma só função, em `elements/src/load.rs`, usada também pelo servidor de desenvolvimento).
- **FE95**: o editor guarda os erros de carga de uma biblioteca que não mudou e acha o arquivo pelo texto `caminho:posição: `. Cortar no primeiro `:` dava `C` no Windows, e o erro sumia.

## 4. Código a escrever

`target/tmp-lang/saved/fe81-names-after5/fe81-names.diff`, com o `.msg`. Aplica sobre eb8cf7fec com o lote 5 v21. **Não foi compilado nem testado.** Fora o texto de `PENDENCIAS.md`, é este:

~~~~diff
--- crates/cli/tests/analyze_publication.rs
@@ -225,3 +225,31 @@ fn a_part_of_another_library_is_reported() {
         assert_eq!(found, expected);
     }
 }
+
+/// The names that only a file of another library declares are not found, as with `dart
+/// analyze` 3.6.2 and 3.14.5; those of a part of this library are (FE81).
+#[test]
+fn names_of_a_part_of_another_library_are_not_found() {
+    let f = Fixture::new(
+        "part 'a.dart';\npart 'b.dart';\npart 'c.dart';\nvar x = a;\nvar y = b;\nvar z = c;\n",
+    );
+    std::fs::write(f.root.join("a.dart"), "part of 'other.dart';\nint a = 1;\n").unwrap();
+    std::fs::write(f.root.join("b.dart"), "part of 'main.dart';\nint b = 1;\n").unwrap();
+    std::fs::write(f.root.join("c.dart"), "int c = 1;\n").unwrap();
+    let found = report(&f.analyze(false));
+    let found: Vec<(&str, u64)> = (found["diagnostics"].as_array().unwrap().iter())
+        .map(|d| {
+            let line = &d["location"]["range"]["start"]["line"];
+            (d["code"].as_str().unwrap(), line.as_u64().unwrap())
+        })
+        .collect();
+    assert_eq!(
+        found,
+        [
+            ("part_of_different_library", 1),
+            ("part_of_non_part", 3),
+            ("undefined_identifier", 4),
+            ("undefined_identifier", 6),
+        ]
+    );
+}
--- crates/dev/src/generation.rs
@@ -221,8 +221,7 @@ impl GenerationStage for BuildStage {
         v.retain(|p| {
             (p.starts_with(&lib) || p.starts_with(&web))
                 && !hidden.contains(p)
-                && std::fs::read_to_string(p)
-                    .is_ok_and(|t| !t.lines().any(|l| l.trim_start().starts_with("part of")))
+                && std::fs::read_to_string(p).is_ok_and(|t| !dartforge_elements::load::is_part(&t))
         });
         v
     }
--- crates/elements/src/load.rs
@@ -59,6 +59,40 @@ pub fn string_lit_value(lit: &ast::StringLit) -> Option<String> {
     Some(out)
 }
 
+/// Is the file a part (`part of`)? Looks at the directives before the first
+/// declaration, without a parse.
+///
+/// ```
+/// use dartforge_elements::load::is_part;
+/// assert!(is_part("// c\npart\n  of 'a.dart';\n"));
+/// assert!(!is_part("part 'of.dart';\n"));
+/// ```
+pub fn is_part(text: &str) -> bool {
+    let mut in_block = false;
+    let mut lines = text.lines();
+    while let Some(line) = lines.next() {
+        let t = line.trim();
+        if in_block {
+            if t.contains("*/") {
+                in_block = false;
+            }
+            continue;
+        }
+        if t.is_empty() || t.starts_with("//") || t.starts_with('@') || t.starts_with("#!") {
+            continue;
+        }
+        if t.starts_with("/*") {
+            in_block = !t.contains("*/");
+            continue;
+        }
+        let mut words = t
+            .split_whitespace()
+            .chain(lines.flat_map(str::split_whitespace));
+        return words.next() == Some("part") && words.next().is_some_and(|w| w.starts_with("of"));
+    }
+    false
+}
+
 /// Loads a program and accumulates diagnostics without aborting, returning
 /// the `Program` and a `Vec<Diagnostic>`.
 pub fn load_lenient(
@@ -543,6 +577,7 @@ fn load_lenient_(
             scope: HashMap::new(),
             prefixes: HashMap::new(),
             unit_parents: HashMap::new(),
+            foreign_parts: Vec::new(),
             representative: Default::default(),
             group_owner: Default::default(),
             unit_scopes: HashMap::new(),
@@ -592,6 +627,7 @@ fn load_lenient_(
                 scope: HashMap::new(),
                 prefixes: HashMap::new(),
                 unit_parents: HashMap::new(),
+                foreign_parts: Vec::new(),
                 representative: Default::default(),
                 group_owner: Default::default(),
                 unit_scopes: HashMap::new(),
@@ -1052,7 +1088,7 @@ fn load_lenient_(
                             place(&mut diagnostics[before..], base_path, Some(span));
                         }
                         if let Some(p_uid) = part_unit {
-                            let before = diagnostics.len();
+                            let checked = diagnostics.len();
                             if augmentation {
                                 verify_augment_library(
                                     &program,
@@ -1067,15 +1103,27 @@ fn load_lenient_(
                                 unit_id,
                                 directive_uri_span(&program.units[unit_id.0 as usize], dir_idx),
                                 &package_config,
+                                sdk.only_own_parts,
                                 interner,
                             ) {
                                 if d.code != Some(codes::compile_time_error::PART_OF_NON_PART) {
                                     for_the_analysis(&mut d, base_path);
                                 }
                                 let span = d.span;
-                                diagnostics.push(d.at(base_path.to_string_lossy(), span));
+                                let d = d.at(base_path.to_string_lossy(), span);
+                                if sdk.only_own_parts && written_in_program {
+                                    // The errors of its text belong to the library that has it.
+                                    diagnostics.truncate(before);
+                                    diagnostics.push(d);
+                                    program.units.truncate(p_uid.0 as usize);
+                                    program.libraries[lib_id.0 as usize]
+                                        .foreign_parts
+                                        .push((canonical_part, part_uri));
+                                    continue;
+                                }
+                                diagnostics.push(d);
                             }
-                            place(&mut diagnostics[before..], &canonical_part, None);
+                            place(&mut diagnostics[checked..], &canonical_part, None);
                             // The SDK stays in the usual discovery order (the same as the SDK cache's):
                             // there are no augmentations there.
                             let libr = &mut program.libraries[lib_id.0 as usize];
@@ -1932,6 +1980,7 @@ fn get_or_create_library(
             scope: HashMap::new(),
             prefixes: HashMap::new(),
             unit_parents: HashMap::new(),
+            foreign_parts: Vec::new(),
             representative: Default::default(),
             group_owner: Default::default(),
             unit_scopes: HashMap::new(),
@@ -2357,8 +2406,15 @@ fn verify_augment_library(
 }
 
 /// Whether `part of 'uri'`, written in `part`, names the file `including`. The official
-/// front end compares URIs: one file that two packages reach is two files.
-fn part_of_names(uri: &str, part: &Unit, including: &Unit, config: &PackageConfig) -> bool {
+/// front end compares URIs: one file that two packages reach is two files. With `by_file`,
+/// as in `dart analyze`, it is one.
+fn part_of_names(
+    uri: &str,
+    part: &Unit,
+    including: &Unit,
+    config: &PackageConfig,
+    by_file: bool,
+) -> bool {
     let named = match resolve_relative_to_package(&part.uri, uri) {
         Some(named) => named,
         None => package_address(uri).into_owned(),
@@ -2371,14 +2427,20 @@ fn part_of_names(uri: &str, part: &Unit, including: &Unit, config: &PackageConfi
         Some(rest.split('/').next().unwrap_or(rest).to_string())
     };
     // The same file with another spelling (`./a.dart`, an escape, a generated file).
-    if package(&named) != package(&including.uri) {
+    if !by_file && package(&named) != package(&including.uri) {
         return false;
     }
     let path = if named.starts_with("package:") {
         config.resolve_package_uri(&named).ok()
     } else {
         let dir = part.path.as_deref().and_then(Path::parent);
-        Some(file_of_uri(dir.unwrap_or(Path::new(".")), &named))
+        let dir = dir.unwrap_or(Path::new("."));
+        // The analyzer reads the address as that of any directive (`a.dart?q`, `a.dart/`).
+        Some(if by_file {
+            file_of_directive(dir, &named, false)
+        } else {
+            file_of_uri(dir, &named)
+        })
     };
     let is_including = |path: &Path| {
         including
@@ -2391,7 +2453,9 @@ fn part_of_names(uri: &str, part: &Unit, including: &Unit, config: &PackageConfi
 
 /// The error of the `part` directive that names `part_unit_id`, when that file does not
 /// say that it is a part of the library `lib_id` (`_resolvePartDirective`,
-/// `library_analyzer.dart`); `including` is the file with the directive.
+/// `library_analyzer.dart`); `including` is the file with the directive, and `by_file`
+/// is that of [`part_of_names`].
+#[allow(clippy::too_many_arguments)]
 fn verify_part_of(
     program: &Program,
     part_unit_id: UnitId,
@@ -2399,6 +2463,7 @@ fn verify_part_of(
     including: UnitId,
     span: Span,
     config: &PackageConfig,
+    by_file: bool,
     interner: &Interner,
 ) -> Option<Diagnostic> {
     let part = &program.units[part_unit_id.0 as usize];
@@ -2416,16 +2481,16 @@ fn verify_part_of(
         ));
     };
     if let Some(uri) = uri {
-        let uri = string_lit_value(uri)?;
-        let of_this_library = if library.is_sdk {
-            uri == library.uri
-                || library
-                    .units
-                    .iter()
-                    .any(|u| part_of_names(&uri, part, &program.units[u.0 as usize], config))
-        } else {
-            part_of_names(&uri, part, including, config)
-        };
+        let names = |uri: &str, unit: &Unit| part_of_names(uri, part, unit, config, by_file);
+        // An address with an interpolation names no file.
+        let of_this_library = string_lit_value(uri).is_some_and(|uri| {
+            if library.is_sdk {
+                let mut units = library.units.iter();
+                uri == library.uri || units.any(|u| names(&uri, &program.units[u.0 as usize]))
+            } else {
+                names(&uri, including)
+            }
+        });
         return (!of_this_library).then(|| {
             Diagnostic::with_code(
                 codes::compile_time_error::PART_OF_DIFFERENT_LIBRARY,
--- crates/elements/src/model.rs
@@ -544,6 +544,10 @@ pub struct Library {
     /// The file that included each part (or augmentation) of the library: the
     /// parts tree (`part` inside `part`, `parts-with-imports`).
     pub unit_parents: HashMap<UnitId, UnitId>,
+    /// The files that a `part` directive of this library names and that are not
+    /// parts of it, with their URIs ([`crate::sdk::SdkLayout::only_own_parts`]). They
+    /// are no units of this library, but a change in one may make it a part.
+    pub foreign_parts: Vec<(std::path::PathBuf, String)>,
     /// The scope of each unit when some part has its own imports
     /// (`parts-with-imports`): a file's imports apply to it and to its parts,
     /// and the inner ones hide the outer ones. Empty when only the library file
--- crates/elements/src/sdk.rs
@@ -138,6 +138,11 @@ pub struct SdkLayout {
     /// `dart compile js`: on in every compilation. Off, the file is one
     /// library: the analysis, as `dart analyze`, and the builders.
     pub libraries_by_uri: bool,
+    /// A file whose `part of` names another library is no unit of the library that
+    /// includes it, and its names are not visible there: on for the analysis
+    /// (`PartIncludeWithFile.includedPart`). A compilation keeps the unit, and the error
+    /// of the directive stops it.
+    pub only_own_parts: bool,
 }
 
 /// Command-line language options: `--language-version x.y` (the current
@@ -290,6 +295,7 @@ impl SdkLayout {
             refuses_private_imports: false,
             disk_names: false,
             libraries_by_uri: false,
+            only_own_parts: false,
         })
     }
 
@@ -380,6 +386,7 @@ impl SdkLayout {
             refuses_private_imports: false,
             disk_names: false,
             libraries_by_uri: false,
+            only_own_parts: false,
         })
     }
 
--- crates/elements/tests/unit_tests.rs
@@ -736,6 +736,7 @@ fn part_of_names_the_file_that_includes_it() {
             other,
         ),
         ("", "part of 'a.dart';\n".to_string(), other),
+        ("", "part of '${x}.dart';\n".to_string(), other),
         // The library is `package:p/a.dart`, whatever its file is.
         (
             "",
@@ -752,6 +753,68 @@ fn part_of_names_the_file_that_includes_it() {
     }
 }
 
+/// For the analysis, `part of` names a file, whatever address it has: a part inside a
+/// package may name its library by the `file:` address, as in `dart analyze` 3.6.2 and
+/// 3.14.5. A part of another library is no unit (FE81).
+#[test]
+fn part_of_names_a_file_for_the_analysis() {
+    let dir = tempdir().unwrap();
+    let mut sdk = empty_sdk(dir.path());
+    sdk.only_own_parts = true;
+    let proj = dir.path().canonicalize().unwrap().join("proj");
+    fs::create_dir_all(proj.join("lib")).unwrap();
+    let config = proj.join("package_config.json");
+    fs::write(
+        &config,
+        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"./","packageUri":"lib/","languageVersion":"3.6"}]}"#,
+    )
+    .unwrap();
+    let main = proj.join("lib/a.dart");
+    fs::write(&main, "part 'p.dart';\n").unwrap();
+    let own = url::Url::from_file_path(&main).unwrap();
+    for (part_of, accepted) in [
+        (own.as_str(), true),
+        ("PACKAGE:p/a.dart", true),
+        ("a.dart?q", true),
+        ("a.dart/", true),
+        ("a.dart#", false),
+        ("b.dart", false),
+        ("${x}.dart", false),
+    ] {
+        fs::write(proj.join("lib/p.dart"), format!("part of '{part_of}';\n")).unwrap();
+        let mut names = Interner::new();
+        let (program, errors) =
+            dartforge_elements::load::load_lenient(&main, &sdk, Some(&config), &mut names);
+        assert_eq!(errors.is_empty(), accepted, "{part_of}: {errors:?}");
+        let library = program
+            .libraries
+            .iter()
+            .find(|l| l.uri == "package:p/a.dart")
+            .unwrap();
+        let (units, foreign) = if accepted { (2, 0) } else { (1, 1) };
+        assert_eq!(library.units.len(), units, "{part_of}");
+        assert_eq!(library.foreign_parts.len(), foreign, "{part_of}");
+    }
+    // Outside a package, where the empty fragment is none.
+    let main = proj.join("bin/a.dart");
+    fs::create_dir_all(proj.join("bin")).unwrap();
+    fs::write(&main, "part 'p.dart';\n").unwrap();
+    for (part_of, accepted) in [
+        ("a.dart?", true),
+        ("a.dart#", true),
+        ("a.dart?q", true),
+        ("a.dart/", true),
+        ("a.dart#f", false),
+        ("package:p/a.dart", false),
+    ] {
+        fs::write(proj.join("bin/p.dart"), format!("part of '{part_of}';\n")).unwrap();
+        let mut names = Interner::new();
+        let (_, errors) =
+            dartforge_elements::load::load_lenient(&main, &sdk, Some(&config), &mut names);
+        assert_eq!(errors.is_empty(), accepted, "{part_of}: {errors:?}");
+    }
+}
+
 /// A file that two packages reach (`q` is a link to `p`) is two files for `part of`; the
 /// results are those of the VM of 3.6.2 and of 3.14.5.
 #[cfg(unix)]
--- crates/emit_native/src/source.rs
@@ -110,6 +110,7 @@ pub fn split_core_parts(program: &mut Program) -> Option<LibraryId> {
             .filter(|(u, _)| units.contains(u))
             .map(|(u, p)| (*u, *p))
             .collect(),
+        foreign_parts: Vec::new(),
         representative: Default::default(),
         group_owner: Default::default(),
         unit_scopes: origin
--- crates/parity/src/analysis.rs
@@ -611,6 +611,13 @@ impl Resident {
                 first = first.min(u.library.0 as usize);
             }
         }
+        // A file that is no part of the library that names it may become one.
+        for (i, l) in (program.libraries.iter().enumerate()).skip(frozen.libraries) {
+            if (l.foreign_parts.iter()).any(|(p, _)| changed.contains(&*key_of(p))) {
+                first = first.min(i);
+                break;
+            }
+        }
         if first >= program.libraries.len() {
             first = entry.min(program.libraries.len().saturating_sub(1));
         }
@@ -1498,29 +1505,7 @@ fn canonical(p: &Path) -> PathBuf {
     c.unwrap_or_else(|| p.to_path_buf())
 }
 
-/// Is the file a part (`part of`)? Looks at the directives before the first
-/// declaration.
-pub fn is_part(text: &str) -> bool {
-    let mut in_block = false;
-    for line in text.lines() {
-        let t = line.trim();
-        if in_block {
-            if t.contains("*/") {
-                in_block = false;
-            }
-            continue;
-        }
-        if t.is_empty() || t.starts_with("//") || t.starts_with('@') || t.starts_with("#!") {
-            continue;
-        }
-        if t.starts_with("/*") {
-            in_block = !t.contains("*/");
-            continue;
-        }
-        return t.starts_with("part of");
-    }
-    false
-}
+pub use dartforge_elements::load::is_part;
 
 /// The `package:` address of `uri`, a relative one in a directive of a file of
 /// the directory `base`, when that directory is in the `lib/` of a package.
@@ -1540,7 +1525,7 @@ fn uri_in_package(
 }
 
 /// The path of a directive URI written in a file of the directory `base`, found
-/// as the loading does; `dart:` and the other schemes have none.
+/// as the loading does; `dart:` and the schemes other than `file:` have none.
 fn resolve_directive_uri(
     uri: &str,
     base: &Path,
@@ -1550,7 +1535,10 @@ fn resolve_directive_uri(
     if uri.starts_with("package:") {
         return config?.resolve_package_uri(uri).ok();
     }
-    if dartforge_elements::load::has_scheme(uri) {
+    let file = uri
+        .get(..5)
+        .is_some_and(|s| s.eq_ignore_ascii_case("file:"));
+    if dartforge_elements::load::has_scheme(uri) && !file {
         return None;
     }
     if let Some(named) = uri_in_package(uri, base, config) {
@@ -1768,6 +1756,7 @@ impl Engine {
     pub fn new(sdk_lib: &Path) -> Result<Engine, String> {
         let mut sdk = SdkLayout::load(sdk_lib, "dartdevc")?;
         sdk.disk_names = true;
+        sdk.only_own_parts = true;
         // `dart analyze` uses no compilation profile: it sees every public
         // library of the platform, from source and without patches. Those the
         // DDC profile lacks (`dart:ffi`, `dart:mirrors`, `dart:cli`,
@@ -2109,7 +2098,7 @@ impl Engine {
                         .path
                         .as_deref()
                         .is_some_and(|f| !key(f).starts_with(root))
-                })
+                }) && (lib.foreign_parts.iter()).all(|(f, _)| !key(f).starts_with(root))
         };
         let (interner, mut units, slot, program_bytes, mut resident_counter) = match resident {
             Some(r) => {
@@ -2293,8 +2282,9 @@ impl Engine {
                                 .load_diags
                                 .into_iter()
                                 .filter(|d| {
+                                    // `path:offset: text`; a drive has a `:` too.
                                     d.message
-                                        .split_once(':')
+                                        .split_once(&format!(":{}: ", d.span.start))
                                         .is_some_and(|(p, _)| kept.contains(p))
                                 })
                                 .collect();
@@ -2544,13 +2534,15 @@ impl Engine {
                     analysis.report(k, d, phase::DIRECTIVES);
                     continue;
                 }
-                if texts.contains_key(&directive_key(&text, &base, config.as_ref())) {
-                    // An open document not saved yet: it exists for the editor.
+                // An open document, maybe not saved yet, exists for the editor.
+                let open = texts.contains_key(&directive_key(&text, &base, config.as_ref()));
+                if open && !part {
                     continue;
                 }
-                if let Some(d) =
+                let missing = (!open).then(|| {
                     self.directive_without_target(&text, &base, config.as_ref(), lit.span, part)
-                {
+                });
+                if let Some(d) = missing.flatten() {
                     analysis.report(k, d, phase::DIRECTIVES);
                 } else if part
                     && let Some(target_uri) =
@@ -3885,10 +3877,14 @@ impl Engine {
         if part {
             return None;
         }
-        if let Some(u) = loaded
-            && !u.uri.is_empty()
+        let loaded = loaded.map(|u| &u.uri).or_else(|| {
+            let mut foreign = program.libraries.iter().flat_map(|l| &l.foreign_parts);
+            foreign.find(|(p, _)| key(p) == k).map(|(_, uri)| uri)
+        });
+        if let Some(uri) = loaded
+            && !uri.is_empty()
         {
-            return Some(u.uri.clone());
+            return Some(uri.clone());
         }
         if dartforge_elements::load::has_scheme(uri) {
             return Some(uri.to_string());
@@ -4460,6 +4456,87 @@ mod tests {
         std::fs::remove_dir_all(&root).unwrap();
     }
 
+    /// A file that names another library, or none, is no part of the one that includes
+    /// it, and a change of its `part of` in the editor reloads that library (FE81).
+    #[test]
+    fn resident_sees_a_file_become_a_part() {
+        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
+            "../../target/tmp-agent/engine-foreign-part-{}",
+            std::process::id()
+        ));
+        let _ = std::fs::remove_dir_all(&root);
+        for dir in ["sdk/lib/core", "lib", ".dart_tool"] {
+            std::fs::create_dir_all(root.join(dir)).unwrap();
+        }
+        std::fs::write(
+            root.join("sdk/lib/libraries.json"),
+            r#"{"dartdevc":{"libraries":{"core":{"uri":"core/core.dart","patches":[]}}}}"#,
+        )
+        .unwrap();
+        std::fs::write(
+            root.join("sdk/lib/core/core.dart"),
+            "class Object {} class bool {} class num {} class int extends num {} class Null {}",
+        )
+        .unwrap();
+        let packages = root.join(".dart_tool/package_config.json");
+        std::fs::write(
+            &packages,
+            r#"{"configVersion":2,"packages":[{"name":"x","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
+        )
+        .unwrap();
+        let (l, q) = (root.join("lib/l.dart"), root.join("lib/q.dart"));
+        std::fs::write(&l, "part 'q.dart';\nvar x = p;\n").unwrap();
+        let foreign = "part of 'other.dart';\nint p = 1;\n";
+        std::fs::write(&q, foreign).unwrap();
+        let engine = Engine::new(&root.join("sdk/lib")).unwrap();
+        let mut resident = Resident::new();
+        let batch = std::slice::from_ref(&l);
+        let none = HashMap::new();
+        let shown = |r: &AnalysisResult| {
+            let mut v: Vec<(usize, usize, String)> = (r.files[&key(&l)].diags.iter())
+                .map(|d| (d.span.start, d.span.end, d.message.clone()))
+                .collect();
+            v.sort();
+            v
+        };
+        let saved = engine
+            .analyze_with(&root, batch, Some(&packages), &none, &|| false)
+            .unwrap();
+        for (text, errors) in [
+            (foreign, 2),
+            ("part of 'l.dart';\nint p = 1;\n", 0),
+            ("int p = 1;\n", 2),
+            (foreign, 2),
+        ] {
+            let texts = HashMap::from([(key(&q), text.to_string())]);
+            let kept = engine
+                .analyze_resident(
+                    &mut resident,
+                    &root,
+                    batch,
+                    Some(&packages),
+                    &texts,
+                    &|| false,
+                )
+                .unwrap();
+            let fresh = engine
+                .analyze_with(&root, batch, Some(&packages), &texts, &|| false)
+                .unwrap();
+            let found = shown(&kept);
+            assert_eq!(found, shown(&fresh), "{text}");
+            assert_eq!(found.len(), errors, "{text}: {found:?}");
+            if text == foreign {
+                assert_eq!(found, shown(&saved));
+            }
+            if errors > 0 {
+                assert!(found[0].2.contains("'package:x/q.dart'"), "{found:?}");
+            }
+        }
+        let sdk = SdkLayout::load(&root.join("sdk/lib"), "dartdevc").unwrap();
+        let _ = std::fs::remove_file(dartforge_elements::SdkCache::path(&sdk, "dartdevc"));
+        std::fs::remove_dir_all(&root).unwrap();
+    }
+
     /// API changes in the package reload only what follows the frozen prefix
     /// (the SDK and a library outside the package): the prefix's elements,
     /// types and hierarchy stay, and every batch publishes what an analysis
--- crates/types/tests/subtyping_cases.rs
@@ -38,6 +38,7 @@ impl TestHarness {
             scope: HashMap::new(),
             prefixes: HashMap::new(),
             unit_parents: HashMap::new(),
+            foreign_parts: Vec::new(),
             representative: Default::default(),
             group_owner: Default::default(),
             unit_scopes: HashMap::new(),
@@ -125,6 +126,7 @@ impl TestHarness {
             scope: HashMap::new(),
             prefixes: HashMap::new(),
             unit_parents: HashMap::new(),
+            foreign_parts: Vec::new(),
             representative: Default::default(),
             group_owner: Default::default(),
             unit_scopes: HashMap::new(),
--- docs/BUGS-DART-UPSTREAM.md
@@ -145,6 +145,7 @@ buscas desse dia só apareceram as *issues* citadas. Buscar de novo antes de abr
 | UP123 | analyzer | programa inválido aceito | argumentos de tipo escritos num valor de função que pode ser nulo (`f<int>` com `T Function<T>(T)? f`): os compiladores recusam, o `dart analyze` não | continua no 3.14.5 | não buscado |
 | UP139 | dart2js | resultado errado sem aviso | `button.runtimeType == div.runtimeType` dá `true` com `-O1` e `-O2` quando o programa não cita as classes dos dois elementos | continua no 3.14.5 | não achado |
 | UP136 | Compilador comum (CFE) | programa válido recusado | fábrica que redireciona para um alias por um prefixo de import (`= p.Alias.make`): "Couldn't find constructor" | continua no 3.14.5 | — |
+| UP152 | CFE | parada do compilador | `import` ou `part of` com um endereço de arquivo que tem consulta ou fragmento (`a.dart?x`) dá "Crash when compiling" em vez de um erro na diretiva | continua no 3.14.5 | não buscado |
 
 ## Texto para as issues
 
@@ -2689,6 +2690,28 @@ class Target implements Source { Target(); Target.named(); }
 - **Notes:** UP30 and UP31 are other defects of the redirection to an alias. We did not look for the cause in the source.
 - *Origem:* investigação do JS237, 01/01/2027.
 
+### UP152
+
+**CFE: a file address with a query or a fragment stops the compiler instead of giving an error**
+
+`bin/main.dart`:
+
+```dart
+import 'a.dart?x';
+void main() => print(a);
+```
+
+`bin/a.dart`:
+
+```dart
+int a = 1;
+```
+
+- **Expected:** an error at the directive, as for a file that does not exist. `dart analyze` 3.6.2 and 3.14.5 accepts the program and reads `a.dart`. Inside a package, the same address gives a clean error: `Package URIs must not have a query part`.
+- **Actual:** `dart run` 3.6.2 and 3.14.5 print `Crash when compiling file:///.../a.dart?x`, `Unsupported operation: Cannot extract a file path from a URI with a query component` and a stack trace. `part of 'l.dart?x'` and `part of 'l.dart#x'` do the same.
+- **Notes:** `_IoFileSystemEntity.readAsBytes` (`pkg/front_end/lib/src/api_prototype/standard_file_system.dart`) calls `File.fromUri` with the address, and `_Uri.toFilePath` throws.
+- *Origem:* revisão da FE80 e da FE81, 01/01/2027.
+
 ## Como repetir
 
 - **VM:** `dart run main.dart`. O UP01 precisa de limite de memória e de tempo:
~~~~

### APIs, definição aberta
| Uso | Onde | O que confere |
|---|---|---|
| `verify_part_of` | `elements/src/load.rs:2251` no main, `:2440` no diff | `Option<Diagnostic>`, valor próprio: não segura `program` |
| `load_unit` | `elements/src/load.rs:1649` | põe uma só unidade, a última de `program.units`, nos dois caminhos (`:1682`, `:1736`) |
| `written_in_program` | `elements/src/load.rs:968` | `!augmentation && !is_sdk` |
| `for_the_analysis`, `place` | `elements/src/load.rs:1239`, `:1226` | o texto com arquivo e posição é o que a análise lê (`analysis.rs:2445`) |
| `Diagnostic::at` | `diagnostics/src/lib.rs:445` | `(self, impl Into<Box<str>>, Span) -> Self`; `Cow<str>` já é usado ali |
| `key_of` | `parity/src/analysis.rs:1484` | `(&Path) -> Cow<Path>`; `changed` é `HashSet<PathBuf>`, mesma busca do laço vizinho |
| `part_without_part_of` | `parity/src/analysis.rs:3835` | acha `PART_OF_NON_PART` pelo texto ou pelo disco (`:3873`); o endereço vinha da unidade, e agora vem de `foreign_parts` |
| `lay_out_with` | `elements/src/frozen.rs:215` | move `Library` inteira: o campo vai junto. `Program::truncate` corta as bibliotecas, e o campo também |
| `Vec::truncate` | `std` | retira a última unidade, e só ela |
| `string_lit_value` | `elements/src/load.rs:50` | `None` quando há interpolação; agora `None` é "não nomeia arquivo" |
| `str::get(..5)`, `eq_ignore_ascii_case` | `core` | `None` fora de uma fronteira de caractere: não entra em pânico |
| `for_the_analysis`, `load_unit` e a edição no editor | `elements/src/load.rs:1295`, `:1881`; `parity/src/analysis.rs:742`, `:846` (linhas do diff) | todos escrevem `{caminho}:{d.span.start}: {texto}`: é o formato que a FE95 procura |

## 5. Lugares
| Lugar | Muda? |
|---|---|
| `elements`: `sdk.rs`, `model.rs`, `load.rs` | sim |
| `parity/src/analysis.rs`: `Engine::new`, `Resident::cut` | sim |
| `emit_native/src/source.rs`, `types/tests/subtyping_cases.rs` | só o campo novo no construtor |
| quem percorre `program.units` (inferência, `raw_cycles`, `static_weak_references`, `Index`, `unit_of`) | não: a unidade não está lá. Deixá-la fora da biblioteca, mas no programa, obrigaria a mudar todos |
| cache do SDK (`sdk_cache.rs`) | não: só bibliotecas do SDK, com o campo vazio |
| cache de unidades do editor | a unidade retirada não volta ao cache; é lida outra vez na próxima carga. Só em projeto com esse erro |
| `effects.tsv`, contratos, `ownership.tsv`, `selected_sdk_manifest.json`, `sdk_patches.rs`, `production_levels.tsv`, quatro modos de memória, AOT, JIT, `--optimize`, -O1 a -O4, legacy | não |
| Windows | o caminho é comparado por `same_file` e `key`, como os outros |

## 6. Resultado previsto
- Um nome só da parte errada vira o erro de nome que não existe em `l.dart`. Dentro da parte, os nomes de `l.dart` também.
- Um `import` de `l.dart` usado só pela parte passa a `unused_import`, **se `l.dart` não tiver um erro de nome que não existe** (ali o aviso é calado, aqui e no oficial: `f_import` e `g_import_only` abaixo). Um nome privado usado só por ela passa a `unused_element`.
- Os erros do texto da parte aparecem uma vez, na análise dela, e só se o arquivo foi pedido.
- No editor, as consultas que o programa residente responde seguem a mesma regra: ir para a definição de um nome da parte errada não acha nada, o completar não o oferece, e renomear um nome de `l.dart` não toca na parte.
- Um arquivo sem `part of` aberto no editor passa a ter o seu erro mostrado na diretiva; hoje ele some.
- Projeto em que toda parte confirma a sua biblioteca: nenhuma diferença, nem no texto nem no tempo (um teste de campo por parte errada).

**O que as ferramentas oficiais dizem** (27 projetos, `dart analyze` 3.6.2 e 3.14.5; rodado):

| Forma | Oficial | Nosso hoje |
|---|---|---|
| parte de outra biblioteca, por endereço, por nome, ou de biblioteca sem nome | erro na diretiva e nome que não existe | só os erros dentro da parte |
| a mesma parte errada em duas linhas | dois erros de outra biblioteca, nenhum `duplicate_part` | nenhum |
| parte errada com o mesmo nome declarado | sem `duplicate_definition` | dava `duplicate_definition` |
| parte de uma só das duas bibliotecas que a incluem | só a outra tem os erros | nenhum erro |
| classe, `export` e `import` que dependem da parte errada | `extends_non_class`, `undefined_function`, e o importador não vê o nome | os nomes eram vistos |
| `part of 'file:///…'`, `'PACKAGE:…'`, `part  of` e em duas linhas | aceito | dava `own` como nome que não existe na parte |
| `part of '${x}.dart'` | erro na diretiva, nome que não existe | só o erro da parte |

As duas versões só diferem no código de dois casos (biblioteca sem nome, e arquivo com `library` no lugar de `part of`), e ali o lote 5 já segue a 3.14.5.

**Risco principal:** uma parte certa que `verify_part_of` não reconheça deixaria de emprestar os nomes, e um erro viraria muitos. O teste é o mesmo que o lote 5 já publica, conferido em 17 formas de endereço; os casos vizinhos (FE32, FE33, FE64, FE66, FE67, FE85) estão no main com teste.

## 7. Teste de mesa
Em `crates/cli/tests/analyze_publication.rs`, `names_of_a_part_of_another_library_are_not_found`: `l.dart` com a parte errada, com a certa e com um arquivo sem `part of`; a lista de erros inteira, com linha.

Em `crates/parity/src/analysis.rs`, `resident_sees_a_file_become_a_part`, no molde de `resident_context_shares_the_program_between_batches` (`:4377`), pedindo só `l.dart`: `q.dart` é de outra biblioteca, depois de `l.dart`, depois não é parte, e volta. Em cada passo `analyze_resident` e `analyze_with` dão a mesma lista, com `package:x/q.dart` no texto. Sem a mudança em `cut`, o segundo passo falha.

Em `crates/elements/tests/unit_tests.rs`, `part_of_names_a_file_for_the_analysis` (sete endereços dentro de um pacote, com o número de unidades, e seis fora) e uma linha nova em `part_of_names_the_file_that_includes_it` (interpolação, na compilação). O exemplo da documentação de `is_part` cobre `part` e `of` em linhas separadas.

**Mesa, passo a passo, do programa mínimo:** `l.dart` lê `q.dart`; `load_unit` põe a unidade no fim de `program.units`; `verify_part_of` resolve `other.dart` para `package:p/other.dart`, que não é `package:p/l.dart` nem o mesmo arquivo, e devolve o erro; como `only_own_parts` está ligado, os erros do texto de `q.dart` saem, fica o da diretiva, a unidade sai, e `q.dart` entra em `foreign_parts`. `build_outline` não vê `p`, e `var x = p` dá `undefined_identifier`. Se `q.dart` passa a dizer `part of 'l.dart'` no editor, `cut` acha o caminho em `foreign_parts` e recarrega a partir de `l.dart`.

**Mesa da FE95:** texto `C:\p\l.dart:5: The part …`, com `span.start` 5: procura `:5: `, e o pedaço antes é `C:\p\l.dart`. Com `/p/l.dart:5: …` o pedaço é `/p/l.dart`, como hoje. Falta rodar no Windows.

Nenhum destes testes rodou: o código não foi compilado.

## 8. Discussão
Revisores: sonnet (`FE81-NOMES.sonnet.md`) e astra63 (`FE81-NOMES.astra63.md`).

| Objeção | Resposta |
|---|---|
| `PART_OF_NON_PART` trocaria `package:x/q.dart` por `file:///…` no texto | **Aceita.** `foreign_parts` guarda também o endereço, e `part_without_part_of` o lê |
| Com o arquivo aberto no editor, os nomes sumiriam sem erro na diretiva | **Aceita.** O desvio dos arquivos abertos só vale para `import` e `export`, e para a falta do arquivo |
| As consultas do editor também usam o programa da análise | **Aceita.** A ficha dizia o contrário. Comportamento descrito no ponto 6; não há teste próprio |
| Biblioteca de fora do pacote que inclui um arquivo de dentro ficaria congelada | **Aceita.** `frozen` confere `foreign_parts` |
| O teste do editor dependia da ordem das bibliotecas | **Aceita.** Agora pede só `l.dart` |
| Publicar `PART_OF_NON_PART` pela carga e apagar `part_without_part_of` | **Recusada.** Essa função também responde por `part 'dart:…'`, que a carga trata como arquivo que falta. Os dois pontos que motivaram a ideia foram corrigidos |
| Parte dentro de parte, por nome | **Não se aplica.** É experimento, desligado nos dois SDKs |
| astra63, A: `part of 'file:///…/l.dart'` é aceito pelo analisador, e a parte sumiria | **Aceita.** `by_file`, com teste. Rodado: o `dart analyze` das duas versões aceita |
| astra63, B: `PACKAGE:p/l.dart` | **Já corrigido** pela FE80 do lote 5 (`package_address`), que ele não via. Entrou no teste |
| astra63, C: biblioteca de fora da pasta analisada ficava congelada | **Aceita.** `frozen` confere `foreign_parts`. O teste do editor não cobre essa forma, com duas raízes |
| astra63, 3.1: interpolação devolvia "sem erro", e os nomes ficavam | **Aceita.** Nenhum endereço é "não é desta biblioteca" |
| astra63, 3.1: parte dentro de parte, por nome | **Não se aplica.** É experimento, desligado nos dois SDKs |
| astra63, 3.2: erro calado com o arquivo aberto, e endereço `file:` no texto | **Aceita**, as duas (as mesmas do sonnet) |
| astra63, 3.3: consultas do editor | **Aceita.** Política única: os nomes da parte errada não são oferecidos. O caminho de reserva (`project.rs`) fica como está, escrito no ponto 3 |
| astra63, 3.4: parte que não existe e é criada depois | **Fora desta mudança.** O defeito já existia e não piora; o arquivo criado entra na próxima carga |
| astra63, 3.5: `part_files` guarda a parte recusada | **Sem efeito.** A tabela só serve para uma mensagem sem código, que a análise não publica, e não tira a parte da sua dona |
| astra63, 3.6: o `:` da letra do disco no Windows | **Aceita.** É a FE95 (#315), no mesmo diff |
| astra63, 3.7: a base não tinha o `fe81.diff` | **Não se aplica.** O lote 5 entra antes |
| astra63, 4: `unused_import` é condicional | **Aceita.** Previsão corrigida, e rodada |
| astra63, 4: "projeto certo não paga nada" | **Aceita.** Paga um vetor vazio por biblioteca e uma passada sobre vetores vazios por edição |
| astra63, 4: o CFE não junta a parte recusada | **Aceita.** Texto corrigido; o resultado é o mesmo, porque o erro para a compilação |
| astra63, 5: decisão de dona separada do erro | **Recusada como forma, aceita no efeito.** Depois da 3.1, `verify_part_of` só devolve "sem erro" quando um endereço ou nome confirma a dona |
