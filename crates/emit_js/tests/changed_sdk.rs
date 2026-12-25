//! The files of the Dart SDK that DartForge changes (`sdk_patches`, `native_sdk/`)
//! have no error of types and no warning that the original file does not have:
//! a compilation prints nothing about the SDK, so a mistake there would be silent.

use dartforge_elements::model::LibraryId;
use dartforge_elements::sdk::SdkLayout;
use dartforge_types::table::{CoreTypes, TypeTable};
use std::collections::BTreeMap;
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

/// The diagnostics of the changed files of `changed` that `original` does not have.
fn introduced(original: &SdkLayout, changed: &SdkLayout) -> Vec<String> {
    let files: Vec<PathBuf> = changed.replacements.keys().cloned().collect();
    assert!(!files.is_empty());
    let mut before = diagnostics(original, &files);
    let mut out = Vec::new();
    for (file, found) in diagnostics(changed, &files) {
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
}

#[test]
fn the_changed_files_of_the_sdk_have_no_new_diagnostic() {
    let check = || {
        let lib = SdkLayout::discover().expect("an SDK");
        let web = SdkLayout::load(&lib, "dartdevc").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let mut found = Vec::new();
        for legacy_browsers in [false, true] {
            let mut changed = SdkLayout::load(&lib, "dartdevc").unwrap();
            dartforge_emit_js::sdk_patches::apply(&mut changed, dir.path(), legacy_browsers);
            found.extend(introduced(&web, &changed));
        }
        let vm = SdkLayout::load(&lib, "vm").unwrap();
        let overlay = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native_sdk");
        for target in ["dartforge_native", "dartforge_wasm"] {
            let changed = SdkLayout::load_with_overlay(&lib, &overlay, target).unwrap();
            found.extend(introduced(&vm, &changed));
        }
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
