//! The classes whose instances do not go in an isolate message.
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
//! The compiler knows the whole hierarchy, so it writes one line per such class
//! in the RTI table (`U<class> <kind> …`, read by `runtime/src/ports.rs`) and
//! sending a message costs the one lookup by class it already did.
//!
//! The same table marks the one class that does go, but whose text is not a
//! value: `StringBuffer` writes into the string it holds (`U<class> T`).

use crate::context::Context;
use dartforge_elements::model::ClassId;
use dartforge_frontend::ast::{Annotation, DeclKind};

/// The `U` line of class `c`, or `None` when its instances can be sent.
///
/// * `U<class> M <uri> <name>`: marked, refused with the library and the name;
/// * `U<class> K <kind>`: refused as `(object is a <kind>)`;
/// * `U<class> S <kind>`: the same, only while the first field is not `null`;
/// * `U<class> T`: sent, with a copy of the string of its first field;
/// * `U<class> E`: sent, and the copy of an `Expando` finds its entries again.
pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
    let id = ctx.class_id_of(c)?;
    let class = &ctx.program.classes[c.0 as usize];
    let library = ctx.program.library(class.library);
    let name = ctx.symbol_name(class.name);
    if library.is_sdk {
        if library.uri == "dart:core" && name == "Expando" {
            return Some(format!("U{id} E\n"));
        }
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
    }
    // The first field of its objects is the text buffer of
    // `native_sdk/core/string_buffer_patch.dart`, which every `write` changes in place. A
    // class that only implements it has no buffer.
    if extends(ctx, c, "dart:core", "StringBuffer") {
        return Some(format!("U{id} T\n"));
    }
    let ancestors = ctx.outline.hierarchy.get(c);
    let marked = is_marked(ctx, c)
        || extends(ctx, c, "dart:nativewrappers", "NativeFieldWrapperClass1")
        || ancestors.is_some_and(|d| d.supertypes.keys().any(|&s| is_marked(ctx, s)));
    if !marked {
        return None;
    }
    // The VM declares its timer in `dart:isolate`.
    let uri = match (library.uri.as_str(), name) {
        ("dart:async", "_Timer") => "dart:isolate".to_string(),
        (uri, _) => uri.replace(' ', "%20"),
    };
    Some(format!("U{id} M {uri} {name}\n"))
}

/// `c` is the class `name` of the SDK library `uri` or extends it.
fn extends(ctx: &Context, c: ClassId, uri: &str, name: &str) -> bool {
    std::iter::successors(Some(c), |c| {
        ctx.program.classes[c.0 as usize].supertype_class
    })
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
    let Some(d) = class.decl else {
        return false;
    };
    let ast = &ctx.program.unit(d.unit).ast;
    let decl = &ast.decls[d.decl.0 as usize];
    let constant = |an: &Annotation| {
        library.is_sdk
            && an.arguments.is_none()
            && an
                .name
                .last()
                .is_some_and(|n| ctx.interner.resolve(n.sym) == "vmIsolateUnsendable")
    };
    !matches!(decl.kind, DeclKind::Function(_))
        && decl.metadata.iter().any(|an| {
            constant(an)
                || crate::source::pragma_with_string(ctx.interner, ast, an, "vm:isolate-unsendable")
        })
}
