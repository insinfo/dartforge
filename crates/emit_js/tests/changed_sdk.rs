//! The files of the Dart SDK that DartForge changes (`sdk_patches`, `native_sdk/`)
//! have no error of types and no warning that the original file does not have:
//! a compilation says which correction the SDK does not take, and nothing of what the
//! corrected files have wrong.

use dartforge_elements::model::LibraryId;
use dartforge_elements::sdk::SdkLayout;
use dartforge_types::table::{CoreTypes, TypeTable};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// What the analysis of the whole SDK of `sdk` says of `files`: the text and the
/// line of each diagnostic, by file.
fn diagnostics(sdk: &SdkLayout, files: &[PathBuf]) -> BTreeMap<PathBuf, Vec<(String, String)>> {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("main.dart");
    let mut names: Vec<&String> = (sdk.libraries.keys())
        .filter(|n| !n.starts_with('_') && !sdk.user_import_errors.contains_key(*n))
        .collect();
    names.sort();
    let imports: String = names
        .iter()
        .map(|n| format!("import 'dart:{n}';\n"))
        .collect();
    std::fs::write(&entry, format!("{imports}void main() {{}}\n")).unwrap();
    let mut interner = dartforge_intern::Interner::new();
    let (program, _) = dartforge_elements::load::load_lenient(&entry, sdk, None, &mut interner);
    let mut table = TypeTable::new();
    table.for_compile = true;
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, declared, declared_units) =
        dartforge_types::resolve_outline_with_units(&program, &interner, &mut table, &core);
    let all: Vec<LibraryId> = (0..program.libraries.len() as u32).map(LibraryId).collect();
    let (_, bodies, body_units) = dartforge_types::infer_library_bodies_with_units(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &all,
        true,
    );
    let mut found: BTreeMap<PathBuf, Vec<(String, String)>> = BTreeMap::new();
    let mut read = 0;
    for unit in &program.units {
        let Some(path) = unit.path.as_deref() else {
            continue;
        };
        read += usize::from(files.iter().any(|f| f == path));
    }
    assert!(read > 0, "no changed file was read: {files:?}");
    let units = declared_units.into_iter().map(Some).chain(body_units);
    for (unit, d) in units.zip(declared.into_iter().chain(bodies)) {
        let unit = unit.expect("the unit of a diagnostic of the SDK");
        let path = PathBuf::from(program.unit_path(unit));
        if files.contains(&path) {
            let source = &program.unit(unit).source;
            let start = source[..d.span.start].rfind('\n').map_or(0, |i| i + 1);
            let line = source[start..].lines().next().unwrap_or("");
            found
                .entry(path)
                .or_default()
                .push((d.message.to_string(), line.trim().to_string()));
        }
    }
    found
}

/// For each SDK of `changed`, the diagnostics of its changed files that `original`
/// does not have.
fn introduced(original: &SdkLayout, changed: &[SdkLayout]) -> Vec<Vec<String>> {
    let files = |sdk: &SdkLayout| sdk.replacements.keys().cloned().collect::<Vec<_>>();
    let all: Vec<PathBuf> = changed.iter().flat_map(files).collect();
    let before = diagnostics(original, &all);
    (changed.iter())
        .map(|sdk| {
            let files = files(sdk);
            assert!(!files.is_empty());
            let mut before = before.clone();
            let mut out = Vec::new();
            for (file, found) in diagnostics(sdk, &files) {
                let known = before.entry(file.clone()).or_default();
                for d in found {
                    if let Some(i) = known.iter().position(|k| *k == d) {
                        known.swap_remove(i);
                    } else {
                        out.push(format!("{}: {}: {}", file.display(), d.0, d.1));
                    }
                }
            }
            out
        })
        .collect()
}

/// `changed` with a mistake of types in the file of the tear-off of `toString`:
/// the function that `JS` returns has no type.
fn with_a_mistake(mut changed: SdkLayout, dir: &Path) -> SdkLayout {
    let (_, patched) = (changed.replacements.iter_mut())
        .find(|(original, _)| original.ends_with("private/ddc_runtime/operations.dart"))
        .expect("the changed operations.dart");
    let text = std::fs::read_to_string(&*patched).unwrap();
    let typed: Vec<_> = text.match_indices("final tear = JS<").collect();
    assert_eq!(typed.len(), 1, "the tear-off of toString");
    let start = typed[0].0 + "final tear = JS".len();
    let end = start + text[start..].find("('!', ").unwrap();
    *patched = dir.join("operations_with_a_mistake.dart");
    std::fs::write(&*patched, format!("{}{}", &text[..start], &text[end..])).unwrap();
    changed
}

/// The first file that the WebAssembly target takes from the SDK. Dart 3.14 does not
/// have it: its patches of `dart:io` and `dart:isolate` are in `_internal/wasm/common`.
const WASM_FILE: &str = "_internal/wasm/lib/io_patch.dart";

#[test]
fn the_changed_files_of_the_sdk_have_no_new_diagnostic() {
    let check = || {
        let lib = SdkLayout::discover().expect("an SDK");
        let web = SdkLayout::load(&lib, "dartdevc").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let patched = |legacy_browsers| {
            let mut changed = SdkLayout::load(&lib, "dartdevc").unwrap();
            dartforge_emit_js::sdk_patches::apply(&mut changed, dir.path(), legacy_browsers)
                .unwrap();
            changed
        };
        let control = with_a_mistake(patched(false), dir.path());
        let mut found = introduced(&web, &[patched(false), patched(true), control]);
        // Without this the test could pass because it reads the original files.
        let mistake = found.pop().unwrap();
        assert!(
            mistake.iter().any(|d| !found[0].contains(d)),
            "the mistake put in operations.dart was not seen: {mistake:?}"
        );
        let vm = SdkLayout::load(&lib, "vm").unwrap();
        let overlay = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native_sdk");
        let load = |target| SdkLayout::load_with_overlay(&lib, &overlay, target);
        let mut changed = vec![load("dartforge_native").unwrap()];
        match load("dartforge_wasm") {
            Ok(sdk) => changed.push(sdk),
            // Until `dartforge_wasm` names the files of Dart 3.14, as `versions."3.14"` of
            // its section. It is read as soon as it loads; any other error is a failure.
            Err(e) if !lib.join(WASM_FILE).exists() && e.contains(WASM_FILE) => {
                // Not `eprintln!`, which the harness hides when the test passes.
                let _ = writeln!(
                    std::io::stderr(),
                    "SKIPPED: dartforge_wasm, because this SDK has no such file: {e}"
                );
            }
            Err(e) => panic!("{e}"),
        }
        found.extend(introduced(&vm, &changed));
        let mut found = found.concat();
        found.sort();
        found.dedup();
        assert!(found.is_empty(), "{}:\n{}", found.len(), found.join("\n"));
    };
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(check)
        .unwrap()
        .join()
        .unwrap();
}
