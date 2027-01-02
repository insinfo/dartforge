//! The classes whose instances do not go in an isolate message, those whose instances the
//! isolates of the VM share, and what a message to another isolate group takes.
//!
//! The VM marks a class `@pragma('vm:isolate-unsendable')` (the SDK writes it
//! `@vmIsolateUnsendable`), and the mark holds for every class that extends,
//! mixes in or implements it: a `Future`, a `Completer`, a `Stream`, a `Timer`
//! or a `Zone`, of the SDK or of the program. `Finalizable` counts as marked.
//! So does every class that extends `NativeFieldWrapperClass1`, whose field is a pointer
//! of the runtime that one object owns (an open file, a `SecurityContext`, a zlib filter).
//! A few objects are refused by what they are instead: `sync*` bodies,
//! finalizers, dynamic libraries, ports and user tags.
//!
//! An object that cannot change is not copied either: the VM passes the object itself
//! (`CanShareObject`, `runtime/vm/object_graph_copy.cc`). Those are the instances of the
//! classes marked `@pragma('vm:deeply-immutable')` and of a few that the VM knows.
//!
//! A message that leaves the group (to a native port, and the control messages: `ping`,
//! `addOnExitListener`) is serialized, and takes few classes: numbers, strings, lists, maps,
//! sets, typed data, ports and the types of those (`MessageSerializer::Trace`,
//! `runtime/vm/message_snapshot.cc`).
//!
//! `StringBuffer` and the classes that extend it write into the string that they hold: a
//! message copies that one, also where it shares every other string.
//!
//! A hash table finds the keys without a hash code of their own by their identity hash, and a
//! copy has another one. A table that only needs that is indexed again where the message
//! arrives; the runtime needs to know what reads the hashes in another way: the entries of a
//! `HashMap`, the tables with functions of the program and the classes with a `hashCode` of it.
//!
//! The compiler knows the whole hierarchy, so it writes one line per such class
//! in the RTI table (`U<class> <kind> …`, read by `runtime/src/ports.rs`) and
//! sending a message costs the one lookup by class it already did.

use crate::context::Context;
use dartforge_elements::model::ClassId;
use dartforge_frontend::ast::{Annotation, Ast, DeclKind};

/// The classes whose types leave the isolate group
/// (`AbstractType::IsTypeClassAllowedBySpawnUri`, `runtime/vm/object.cc`).
const TYPES_THAT_LEAVE: &[(&str, &str)] = &[
    ("dart:core", "Object"),
    ("dart:core", "bool"),
    ("dart:core", "int"),
    ("dart:core", "double"),
    ("dart:core", "num"),
    ("dart:core", "String"),
    ("dart:core", "List"),
    ("dart:core", "Map"),
    ("dart:core", "Set"),
    ("dart:isolate", "Capability"),
    ("dart:isolate", "SendPort"),
    ("dart:isolate", "TransferableTypedData"),
    ("dart:typed_data", "Int8List"),
    ("dart:typed_data", "Uint8List"),
    ("dart:typed_data", "Uint8ClampedList"),
    ("dart:typed_data", "Int16List"),
    ("dart:typed_data", "Uint16List"),
    ("dart:typed_data", "Int32List"),
    ("dart:typed_data", "Uint32List"),
    ("dart:typed_data", "Int64List"),
    ("dart:typed_data", "Uint64List"),
    ("dart:typed_data", "Float32List"),
    ("dart:typed_data", "Float64List"),
    ("dart:typed_data", "Float32x4List"),
    ("dart:typed_data", "Int32x4List"),
    ("dart:typed_data", "Float64x2List"),
];

/// The `U` line of class `c`, or `None` when a message copies its instances.
///
/// * `U<class> M <uri> <name>`: marked, refused with the library and the name;
/// * `U<class> K <kind>`: refused as `(object is a <kind>)`;
/// * `U<class> S <kind>`: the same, only while the first field is not `null`;
/// * `U<class> I [kind]`: its instances cannot change, and do not leave the group when they
///   are a `kind`;
/// * `U<class> B`: sent, with a copy of the string of its first field;
/// * `U<class> H <n>`: sent, a hash table with functions of the program, which keeps its index
///   in a copy; with a key at each `n` positions of its data, or 0 (its keys are in entries);
/// * `U<class> Y`: sent, an entry of a `HashMap` or `HashSet`: the key, its first field, and
///   its hash code;
/// * `U<class> Q`: sent, a class with a `hashCode` of the program;
/// * `U<class> E`: sent, and the copy of an `Expando` finds its entries again;
/// * `U<class> N <kind>`: sent, but does not leave the group;
/// * `U<class> X [n]`: its instances leave the group; the copy of one with `n`, a hash table
///   with a key at each `n` positions of its data, is indexed again;
/// * `U<class> T`: a type of the class leaves the group.
pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
    let id = ctx.class_id_of(c)?;
    let class = &ctx.program.classes[c.0 as usize];
    let library = ctx.program.library(class.library);
    let name = ctx.symbol_name(class.name);
    if library.is_sdk {
        let kind = match (library.uri.as_str(), name) {
            ("dart:async", "_SyncStarIterable") => Some(("K", "SuspendState")),
            // The iterator that finished holds no body any more.
            ("dart:async", "_SyncStarIterator") => Some(("S", "SuspendState")),
            ("dart:core", "_FinalizerImpl") => Some(("K", "Finalizer")),
            ("dart:ffi", "_NativeFinalizer") => Some(("K", "NativeFinalizer")),
            ("dart:ffi", "DynamicLibrary") => Some(("K", "DynamicLibrary")),
            ("dart:isolate", "_RawReceivePort") => Some(("K", "ReceivePort")),
            ("dart:developer", "_UserTag") => Some(("K", "UserTag")),
            _ => None,
        };
        if let Some((k, text)) = kind {
            return Some(format!("U{id} {k} {text}\n"));
        }
        if library.uri == "dart:core" && name == "Expando" {
            return Some(format!("U{id} E\n"));
        }
        let more = match (library.uri.as_str(), name) {
            ("dart:isolate", "_Capability" | "_SendPort") => "I",
            ("dart:core", "_RegExp") => "I RegExp",
            ("dart:core", "_StackTrace") => "I StackTrace",
            ("dart:core", "_WeakReference") => "N WeakReference",
            ("dart:core", "_WeakProperty") => "N WeakProperty",
            ("dart:ffi", "Pointer") => "I Pointer",
            ("dart:_compact_hash", "_Map") => "X 2",
            ("dart:_compact_hash", "_Set") => "X 1",
            ("dart:_compact_hash", "_ConstMap" | "_ConstSet") => "X",
            ("dart:_compact_hash", "CompactLinkedCustomHashMap") => "H 2",
            ("dart:_compact_hash", "CompactLinkedCustomHashSet") => "H 1",
            ("dart:collection", "_CustomHashMap" | "_CustomHashSet") => "H 0",
            ("dart:collection", "_HashMapEntry" | "_HashSetEntry") => "Y",
            _ if TYPES_THAT_LEAVE.contains(&(library.uri.as_str(), name)) => "T",
            _ => "",
        };
        if !more.is_empty() {
            return Some(format!("U{id} {more}\n"));
        }
    }
    let ancestors = ctx.outline.hierarchy.get(c);
    let marked = is_marked(ctx, c)
        || extends(ctx, c, "dart:nativewrappers", "NativeFieldWrapperClass1")
        || ancestors.is_some_and(|d| d.supertypes.keys().any(|&s| is_marked(ctx, s)));
    if !marked {
        let mut lines = String::new();
        if extends(ctx, c, "dart:core", "StringBuffer") {
            lines = format!("U{id} B\n");
        } else if has_pragma(ctx, c, "vm:deeply-immutable") {
            lines = format!("U{id} I\n");
        }
        if ctx.sends_messages && has_hash_code_of_the_program(ctx, c) {
            lines += &format!("U{id} Q\n");
        }
        return (!lines.is_empty()).then_some(lines);
    }
    // The VM declares its timer in `dart:isolate`.
    let uri = match (library.uri.as_str(), name) {
        ("dart:async", "_Timer") => "dart:isolate".to_string(),
        (uri, _) => uri.replace(' ', "%20"),
    };
    Some(format!("U{id} M {uri} {name}\n"))
}

/// The `N` line of class `c`: the names of its fields, in the order of the object, for the
/// way to an object that a message refuses (`runtime/src/message_path.rs`). `-`: a field of
/// the compiler, one that only holds numbers, text or a `bool`, and those of a hash table,
/// which the VM does not declare. `None` when there is no other.
pub(super) fn field_names(ctx: &Context, c: ClassId) -> Option<String> {
    use dartforge_types::table::Type;
    let id = ctx.class_id_of(c)?;
    let core = ctx.core;
    let plain = [
        core.int_class,
        core.double_class,
        core.num_class,
        core.bool_class,
        core.string_class,
    ];
    let mut names = vec!["-"; super::enums::layout_base(ctx, c)];
    for v in super::members::layout(ctx, c) {
        let var = &ctx.program.variables[v.0 as usize];
        let of_a_table = ctx.program.library(var.library).uri == "dart:_compact_hash"
            && (var.class)
                .is_some_and(|k| ctx.symbol_name(ctx.program.class(k).name) == "_HashVMBase");
        let type_ = ctx.erase(super::members::variable_type(ctx, v));
        let named = !of_a_table
            && !matches!(ctx.table.get(type_), Type::Interface { class, .. } if plain.contains(&Some(*class)));
        names.push(if named {
            ctx.symbol_name(var.name)
        } else {
            "-"
        });
    }
    let used = names.iter().rposition(|n| *n != "-")?;
    Some(format!("N{id} {}\n", names[..=used].join(" ")))
}

/// The `hashCode` of class `c`, or one on the way to it, is declared by the program.
fn has_hash_code_of_the_program(ctx: &Context, c: ClassId) -> bool {
    ctx.interner.lookup("hashCode").is_some_and(|name| {
        let chain = super::members::full_linearization(ctx, c);
        chain.iter().any(|k| {
            let class = &ctx.program.classes[k.0 as usize];
            !ctx.program.library(class.library).is_sdk && class.instance_members.contains_key(&name)
        })
    })
}

/// `c` is the class `name` of the SDK library `uri` or extends it. A mixin over one class
/// extends that class, as in the official compilers.
pub(super) fn extends(ctx: &Context, c: ClassId, uri: &str, name: &str) -> bool {
    std::iter::successors(Some(c), |c| {
        let class = &ctx.program.classes[c.0 as usize];
        class.supertype_class.or(match class.on_classes[..] {
            [on] => Some(on),
            _ => None,
        })
    })
    // The length of a chain without a cycle, which the front end refuses.
    .take(ctx.program.classes.len())
    .any(|c| {
        let class = &ctx.program.classes[c.0 as usize];
        let library = ctx.program.library(class.library);
        library.is_sdk && library.uri == uri && ctx.symbol_name(class.name) == name
    })
}

/// Class `c` carries the mark itself.
fn is_marked(ctx: &Context, c: ClassId) -> bool {
    let class = &ctx.program.classes[c.0 as usize];
    let library = ctx.program.library(class.library);
    if library.is_sdk && library.uri == "dart:ffi" && ctx.symbol_name(class.name) == "Finalizable" {
        return true;
    }
    let constant = |an: &Annotation| {
        library.is_sdk
            && an.arguments.is_none()
            && an
                .name
                .last()
                .is_some_and(|n| ctx.interner.resolve(n.sym) == "vmIsolateUnsendable")
    };
    annotations(ctx, c).is_some_and(|(_, all)| all.iter().any(constant))
        || has_pragma(ctx, c, "vm:isolate-unsendable")
}

/// Class `c` has the annotation `@pragma('name')`.
fn has_pragma(ctx: &Context, c: ClassId, name: &str) -> bool {
    annotations(ctx, c).is_some_and(|(ast, all)| {
        let same = |an: &Annotation| crate::source::pragma_with_string(ctx.interner, ast, an, name);
        all.iter().any(same)
    })
}

/// The annotations of the declaration of class `c`, and its unit.
fn annotations<'a>(ctx: &'a Context, c: ClassId) -> Option<(&'a Ast, &'a [Annotation])> {
    let d = ctx.program.classes[c.0 as usize].decl?;
    let ast = &ctx.program.unit(d.unit).ast;
    let decl = &ast.decls[d.decl.0 as usize];
    (!matches!(decl.kind, DeclKind::Function(_))).then_some((ast, &decl.metadata[..]))
}
