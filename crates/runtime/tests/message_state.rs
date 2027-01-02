//! The state the runtime keeps beside an object, and what a message does with it.
//!
//! A message copies an object by its fields. What lives in a table, in a page or in a bit
//! of the header does not come along by itself: each such place was once a defect of the
//! copy (the marks of the late fields, the entries of an Expando, the method tables, the
//! identity hashes). This test lists the places and fails when one appears that nobody
//! decided about.
//!
//! To add a place: write in the list what a message to another isolate, a message to the
//! same one and `Isolate.exit` do with it, and, when it is about an object, give it a line
//! in `corpus/native/1005_kinds_of_objects_in_messages.dart`.

use std::path::Path;

/// The places that say something of an object, and what the copy does.
const ABOUT_OBJECTS: &[(&str, &str)] = &[
    (
        "core.rs static CANONICAL_TEAROFFS",
        "`Graph::instantiations`: the destination takes its own canonical one",
    ),
    (
        "heap.rs Heap.attachments_by_owner",
        "not copied: a finalizer is attached to the original (as in the VM), and is refused itself",
    ),
    (
        "heap.rs Heap.code_owners",
        "not copied: owners of the original, not of the copy",
    ),
    (
        "heap.rs Heap.canonical_instances",
        "a constant goes as its getter (`Heap::constants`)",
    ),
    (
        "heap.rs Heap.constants",
        "the getter goes, and the destination has its own instance",
    ),
    (
        "heap.rs Heap.enum_values",
        "a constant goes as its getter (`Heap::constants`)",
    ),
    (
        "heap.rs Heap.ephemerons",
        "`Graph::weak`: the entry goes when the message reaches its key; always in `Isolate.exit`",
    ),
    (
        "heap.rs Heap.finalizable",
        "not copied: it is of the original (the classes of `dart:io` that have one are refused)",
    ),
    (
        "heap.rs Heap.globals",
        "not copied: each isolate has its globals",
    ),
    ("heap.rs Heap.late_fields_initialized", "`Graph::lates`"),
    (
        "heap.rs Heap.literals",
        "the text goes, and the destination has its own literal",
    ),
    (
        "heap.rs Heap.message_owners",
        "not copied: owners of the original, not of the copy",
    ),
    (
        "heap.rs Heap.permanents",
        "shared in the same isolate; in another, as the constants",
    ),
    (
        "heap.rs Heap.shared",
        "`Graph::shared`: the number of the object goes, and a destination that has it takes its own",
    ),
    (
        "heap.rs Heap.tearoff_code",
        "the code goes, and the destination has its own tear-off",
    ),
    (
        "heap.rs Heap.tearoffs",
        "the code goes, and the destination has its own tear-off",
    ),
    (
        "heap.rs Heap.weak_refs",
        "`Graph::weak`: the target goes when the message reaches it; always in `Isolate.exit`",
    ),
    (
        "layout.rs flags::ATTACHMENT",
        "the bytes are copied to memory of the copy; a transferable moves them",
    ),
    (
        "layout.rs flags::CARDS",
        "of the collector: the copy gets its own",
    ),
    (
        "layout.rs flags::ELEMENT",
        "the shape of the list goes in its node",
    ),
    (
        "layout.rs flags::EXTERNAL",
        "the bytes are copied to memory of the copy",
    ),
    (
        "layout.rs flags::HASHED",
        "`Graph::hashes`: when the hash code of a key may read it; always in `Isolate.exit`",
    ),
    (
        "layout.rs flags::OUT_OF_LINE",
        "of the collector: the copy gets its own",
    ),
    (
        "space.rs ObjectSpace.attachments",
        "the bytes are copied to memory of the copy; a transferable moves them",
    ),
    (
        "space.rs Page.hashes",
        "`Graph::hashes`: when the hash code of a key may read it; always in `Isolate.exit`",
    ),
    (
        "types.rs static TYPE_OBJECTS",
        "the type goes, and the destination has its own `Type`",
    ),
];

/// The places that are about the program, a class, a type, a function, a port or a
/// process: the destination has them from its own start, or they are of every isolate.
const NOT_ABOUT_OBJECTS: &[&str] = &[
    "compat_jit.rs static CLASS_LIBRARIES",
    "core.rs static CLASS_NAMES",
    "core.rs static INSTANTIATIONS",
    "core.rs static SUBCLASSES",
    "core.rs static SUBTYPE_COMPUTED",
    "core.rs static SUBTYPE_MAPS",
    "core.rs static TEAROFF_KEYS",
    "core.rs static T",
    "core.rs static TEAROFF_NAMES",
    "ffi.rs static CACHE",
    "ffi.rs static FFI_COMPOUNDS",
    "ffi.rs static NATIVE_TYPES",
    "ffi.rs static TRAMPOLINES",
    "ffi_callbacks.rs static EDGES",
    "ffi_callbacks.rs static PERSISTENT",
    "ffi_callbacks.rs static REQUESTS",
    "ffi_callbacks.rs static T",
    "ffi_native_api.rs static T",
    "heap.rs static STACK_MAPS",
    "io_processes.rs static M",
    "io_watcher.rs static DESCRIPTORS",
    "io_windows_processes.rs static P",
    "isolates.rs static N",
    "layout.rs flags::ELEMENT_BOOL",
    "layout.rs flags::ELEMENT_DOUBLE",
    "layout.rs flags::ELEMENT_INT",
    "layout.rs flags::FORMAT",
    "layout.rs flags::INSTANCE",
    "layout.rs flags::RAW",
    "layout.rs flags::REFS",
    "natives_developer.rs static EXTENSIONS",
    "natives_lists.rs static HELPERS",
    "message_path.rs static FIELD_NAMES",
    "message_path.rs static T",
    "ports.rs static EXPANDOS",
    "ports.rs static HASHES",
    "ports.rs static IMMUTABLE",
    "ports.rs static NOT_SENDABLE",
    "ports.rs static OPEN_PORTS",
    "ports.rs static OUTSIDE",
    "ports.rs static R",
    "ports.rs static T",
    "ports.rs static WRITES_ITS_TEXT",
    "selectors.rs static METHODS",
    "selectors.rs static N",
    "space.rs ObjectSpace.map",
    "strings.rs static LITERALS_BY_ADDRESS",
];

/// The body of `opening … }` in `text`, the closing brace alone in the line.
fn block<'a>(text: &'a str, opening: &str, indent: &str) -> &'a str {
    let start = text
        .find(opening)
        .unwrap_or_else(|| panic!("no `{opening}`"))
        + opening.len();
    let end = text[start..]
        .find(&format!("\n{indent}}}"))
        .expect("the end of the block");
    &text[start..start + end]
}

/// Whether a type keeps something by key. A list does not say which object an item is of,
/// except beside the blocks of a page.
fn keyed(ty: &str) -> bool {
    ty.contains("Map") || ty.contains("Set<")
}

/// Every place of the sources that keeps something by key, or a bit of the header.
fn places() -> Vec<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |f: &str| {
        std::fs::read_to_string(src.join(f))
            .expect("read a source")
            .replace("\r\n", "\n")
    };
    let mut found = Vec::new();
    for (file, name) in [
        ("heap.rs", "Heap"),
        ("space.rs", "ObjectSpace"),
        ("space.rs", "Page"),
    ] {
        let text = read(file);
        for line in block(&text, &format!("struct {name} {{"), "").lines() {
            let Some(field) = line
                .strip_prefix("    ")
                .filter(|l| !l.starts_with([' ', '/', '#']))
            else {
                continue;
            };
            let field = field
                .strip_prefix("pub(crate) ")
                .or(field.strip_prefix("pub "))
                .unwrap_or(field);
            let (field, ty) = field.split_once(": ").expect("a field");
            if keyed(ty) || name == "Page" && ty.contains('[') {
                found.push(format!("{file} {name}.{field}"));
            }
        }
    }
    for line in block(&read("layout.rs"), "pub mod flags {", "").lines() {
        if let Some((name, _)) = line
            .trim()
            .strip_prefix("pub const ")
            .and_then(|l| l.split_once(':'))
        {
            found.push(format!("layout.rs flags::{name}"));
        }
    }
    let mut files: Vec<_> = std::fs::read_dir(&src)
        .expect("the sources")
        .chain(std::fs::read_dir(src.join("arc")).expect("the sources of the ARC"))
        .map(|e| e.expect("a source").path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    for path in files {
        let text = std::fs::read_to_string(&path).expect("read a source");
        let file = path.file_name().and_then(|n| n.to_str()).expect("a name");
        for (at, _) in text.match_indices("static ") {
            let line = text[..at].rfind('\n').map_or(0, |i| i + 1);
            if !matches!(text[line..at].trim(), "" | "pub" | "pub(crate)") {
                continue;
            }
            let declaration = &text[at + "static ".len()..];
            let end = declaration.find(['=', ';']).unwrap_or(declaration.len());
            if let Some((name, ty)) = declaration[..end].split_once(':')
                && keyed(ty)
            {
                found.push(format!("{file} static {name}"));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_message_has_a_decision_about_every_side_table() {
    let mut decided: Vec<String> = ABOUT_OBJECTS
        .iter()
        .map(|(place, _)| *place)
        .chain(NOT_ABOUT_OBJECTS.iter().copied())
        .map(str::to_string)
        .collect();
    decided.sort();
    let found = places();
    let new: Vec<_> = found.iter().filter(|p| !decided.contains(p)).collect();
    assert!(
        new.is_empty(),
        "say in {} what a message does with {new:?}",
        file!()
    );
    let gone: Vec<_> = decided.iter().filter(|p| !found.contains(p)).collect();
    assert!(gone.is_empty(), "no longer in the sources: {gone:?}");
    // Two tables with one name in one file count as two.
    assert_eq!(found, decided);
}
