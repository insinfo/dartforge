//! The SDK classes the VM describes with a text of their own.
//!
//! `Object.toString` and `Error.safeToString` do not run the object's
//! `toString`; most objects are `Instance of 'C'`, but a map is `_Map len:2`, a
//! pointer `Pointer: address=0x10`. Each such class gets one line in the RTI
//! table (`D<class> <kind> …`, read by `runtime/src/identity_text.rs`), with the
//! indices of the fields the text needs: the runtime then finds the class by its
//! declaration, not by a name the program can also use.

use crate::context::Context;
use dartforge_elements::model::ClassId;

/// The `D` line of class `c`, or `None` for `Instance of 'C'`.
pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
    let class = &ctx.program.classes[c.0 as usize];
    let library = ctx.program.library(class.library);
    if !library.is_sdk {
        return None;
    }
    let id = ctx.class_id_of(c)?;
    let name = ctx.symbol_name(class.name);
    // The position of a field in the object, by its name.
    let field = |wanted: &str| {
        super::members::layout(ctx, c)
            .iter()
            .position(|v| ctx.symbol_name(ctx.program.variable(*v).name) == wanted)
    };
    let hash = |slots: usize| {
        Some(format!(
            "H {name} {slots} {} {}",
            field("_usedData")?,
            field("_deletedKeys")?
        ))
    };
    let text = match (library.uri.as_str(), name) {
        ("dart:_compact_hash", "_Map" | "_ConstMap") => hash(2)?,
        ("dart:_compact_hash", "_Set" | "_ConstSet") => hash(1)?,
        ("dart:core", "_WeakReference" | "_FinalizerImpl") => "G".to_string(),
        ("dart:core", "_RegExp") => format!(
            "R {} {} {} {} {}",
            field("pattern")?,
            field("isMultiLine")?,
            field("isCaseSensitive")?,
            field("isDotAll")?,
            field("isUnicode")?
        ),
        ("dart:isolate", "_SendPort") => "T SendPort".to_string(),
        ("dart:isolate", "_Capability") => "T Capability".to_string(),
        ("dart:isolate", "_RawReceivePort") => "T ReceivePort".to_string(),
        ("dart:isolate", "_TransferableTypedDataImpl") => "T TransferableTypedData".to_string(),
        ("dart:ffi", "Pointer") => format!("A {} Pointer: address=", field("_address")?),
        ("dart:ffi", "DynamicLibrary") => {
            format!("A {} DynamicLibrary: handle=", field("_handle")?)
        }
        ("dart:ffi", "_NativeFinalizer") => {
            format!("P {} _NativeFinalizer ", field("_callback")?)
        }
        ("dart:developer", "_UserTag") => format!("L {}", field("label")?),
        _ => return None,
    };
    Some(format!("D{id} {text}\n"))
}
