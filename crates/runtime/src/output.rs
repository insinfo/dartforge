// Native runtime: `print` and `toString` of runtime values, by the cid in the
// header of each block (docs/NATIVO-ESPACO-UNIFICADO.md §2.4).

/// Prints a signed integer received from the LLVM module.
// SAFETY: the name is reserved by the compiler and there is exactly one definition.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_print_i64(value: i64) {
    print_line(format!("{value}").into_bytes());
}

/// Prints the boolean represented by byte 0 or 1 in the LLVM contract.
// SAFETY: reserved symbol; u8 avoids passing an invalid Rust bool through the ABI.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_print_bool(value: u8) {
    print_line(if value != 0 {
        b"true".to_vec()
    } else {
        b"false".to_vec()
    });
}

/// Prints a 64-bit floating point value (double).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_print_f64(value: f64) {
    if value.fract() == 0.0 && !value.is_infinite() && !value.is_nan() {
        print_line(format!("{value:.1}").into_bytes());
    } else {
        print_line(format!("{value}").into_bytes());
    }
}

/// Writes a line of Dart text to standard output like the VM's
/// `Builtin_PrintString`: UTF-8 with a lone surrogate replaced by U+FFFD
/// (`Dart_CopyUTF8EncodingOfString` → `Utf8::Encode`), written as bytes (NUL
/// included).
fn print_string(t: crate::text::TextRef<'_>) {
    print_line(t.to_vm_utf8());
}

/// Writes `print` through the Windows CRT text/binary descriptor, as the VM
/// does. `File_OpenStdio(1)` switches that descriptor to binary; raw `dart:io`
/// writes already bypass text conversion. Other targets use one host write.
/// The owned VM UTF-8 buffer excludes the terminator, which is appended in place.
fn print_line(mut bytes: Vec<u8>) {
    bytes.push(b'\n');
    use std::io::Write;
    let mut out = crate::console::stdout();
    #[cfg(windows)]
    {
        unsafe extern "C" {
            fn __acrt_iob_func(index: u32) -> *mut std::ffi::c_void;
            fn fwrite(
                data: *const u8,
                size: usize,
                count: usize,
                stream: *mut std::ffi::c_void,
            ) -> usize;
            fn fflush(stream: *mut std::ffi::c_void) -> i32;
        }
        // Preserve preceding Rust-buffered output before using CRT stdout.
        let _ = out.flush();
        // SAFETY: index 1 is the CRT's stdout FILE; the byte slice is valid
        // during fwrite. Match Builtin_PrintString, including NULs and flush.
        unsafe {
            let stream = __acrt_iob_func(1);
            let _ = fwrite(bytes.as_ptr(), 1, bytes.len(), stream);
            let _ = fflush(stream);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = out.write_all(&bytes);
    }
}

#[cfg(windows)]
mod windows_print_console {
    //! Configures UTF-8 and virtual-terminal output during the program, then
    //! restores inherited console settings on return, exit or Ctrl+C.
    use std::sync::Mutex;
    type Handle = *mut std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleCP() -> u32;
        fn GetConsoleOutputCP() -> u32;
        fn SetConsoleCP(page: u32) -> i32;
        fn SetConsoleOutputCP(page: u32) -> i32;
        fn GetStdHandle(which: u32) -> Handle;
        fn GetConsoleMode(handle: Handle, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: Handle, mode: u32) -> i32;
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }
    /// The inherited configuration; saved handles remain owned by the process.
    struct Saved {
        input_cp: u32,
        output_cp: u32,
        modes: Vec<(usize, u32)>,
        handler: bool,
    }
    /// Nested entries share a single saved console configuration.
    struct State {
        users: usize,
        saved: Option<Saved>,
    }
    static STATE: Mutex<State> = Mutex::new(State {
        users: 0,
        saved: None,
    });
    /// Restores inherited settings after the final owning entry returns.
    pub(super) struct Guard;
    /// Acquires console settings for an entry, sharing them with nested entries.
    pub(super) fn enter() -> Guard {
        let mut state = STATE.lock().unwrap_or_else(|error| error.into_inner());
        if state.users == 0 {
            // SAFETY: these Win32 queries and configuration calls borrow the
            // process console; no handle is transferred or closed.
            let mut saved = unsafe {
                let input_cp = GetConsoleCP();
                let output_cp = GetConsoleOutputCP();
                if input_cp != 0 && input_cp != 65001 {
                    SetConsoleCP(65001);
                }
                if output_cp != 0 && output_cp != 65001 {
                    SetConsoleOutputCP(65001);
                }
                Saved {
                    input_cp,
                    output_cp,
                    modes: Vec::new(),
                    handler: false,
                }
            };
            for which in [-11_i32, -12] {
                // SAFETY: the OS validates inherited standard handles; failed
                // queries (redirected streams) leave that stream unchanged.
                unsafe {
                    let handle = GetStdHandle(which as u32);
                    let mut mode = 0;
                    if GetConsoleMode(handle, &mut mode) != 0
                        && mode & 4 == 0
                        && SetConsoleMode(handle, mode | 4) != 0
                    {
                        saved.modes.push((handle as usize, mode));
                    }
                }
            }
            // SAFETY: the callback has the OS ABI and static lifetime.
            saved.handler = unsafe { SetConsoleCtrlHandler(Some(on_control), 1) != 0 };
            state.saved = Some(saved);
        }
        state.users += 1;
        Guard
    }
    /// Restores the console before forwarding Ctrl+C to the inherited handler.
    unsafe extern "system" fn on_control(event: u32) -> i32 {
        if event == 0 {
            restore();
        }
        0 // Keep the inherited/default Ctrl+C handler.
    }
    /// Takes the saved configuration once; later guard drops become no-ops.
    fn restore_locked(state: &mut State) {
        state.users = 0;
        if let Some(saved) = state.saved.take() {
            // SAFETY: saved handles remain owned by the process; a handle that
            // the application closed is rejected by SetConsoleMode.
            unsafe {
                for (handle, mode) in saved.modes {
                    SetConsoleMode(handle as Handle, mode);
                }
                if saved.input_cp != 0 {
                    SetConsoleCP(saved.input_cp);
                }
                if saved.output_cp != 0 {
                    SetConsoleOutputCP(saved.output_cp);
                }
                if saved.handler {
                    SetConsoleCtrlHandler(Some(on_control), 0);
                }
            }
        }
    }
    /// Restores settings for termination paths that bypass Rust destructors.
    pub(super) fn restore() {
        restore_locked(&mut STATE.lock().unwrap_or_else(|error| error.into_inner()));
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            let mut state = STATE.lock().unwrap_or_else(|error| error.into_inner());
            state.users = state.users.saturating_sub(1);
            if state.users == 0 {
                restore_locked(&mut state);
            }
        }
    }
}

/// Prints any managed object by its handle.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_print_handle(handle: i64) {
    if handle == 0 {
        print_line(b"null".to_vec());
        return;
    }
    let t = HEAP.with(|heap| describe_string(&heap.borrow(), handle));
    print_string(t.view());
}

/// `double` as the VM prints it (`1.0`, `0.5`, `NaN`, `Infinity`).
fn format_double(d: f64) -> String {
    vm_double_string(d)
}

/// Prints the content of the managed string, or null for handle zero.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_print_string(handle: i64) {
    if handle == 0 {
        print_line(b"null".to_vec());
        return;
    }
    HEAP.with(|heap| {
        let heap = heap.borrow();
        match heap.text(handle) {
            Some(t) => print_string(t),
            None => print_string(describe_string(&heap, handle).view()),
        }
    });
}

/// The registered name of class `cid` (empty if there is none).
fn registered_name(cid: i32) -> Option<String> {
    CLASS_NAMES.with(|map| map.borrow().get(&i64::from(cid)).cloned())
}

/// The string of a `Ref` field of an object (`None` for a scalar, null or a
/// non-string).
fn field_string(heap: &Heap, field: Option<crate::heap::Field>) -> Option<Text> {
    match field? {
        (b, true) if b != 0 => heap.text(b).map(|t| t.to_string_fn()),
        _ => None,
    }
}

/// The fields of a record: the first `positional` have no name.
struct RecordParts {
    fields: Vec<i64>,
    positional: usize,
    names: Vec<String>,
}

/// The VM's `Object::ToCString`. Only borrows managed values while it builds
/// the Rust string: the single Dart allocation comes after the last read.
fn vm_object_text(heap: &Heap, h: i64) -> String {
    let record = match vm_text_or_record(heap, h, false) {
        Ok(text) => return text,
        Err(record) => record,
    };
    // Records nest without a limit: a list of what is left to write, not a
    // recursion on the stack of the program.
    enum Part {
        Text(&'static str),
        Name(String),
        Field(i64),
    }
    fn push(parts: &mut Vec<Part>, record: RecordParts) {
        parts.push(Part::Text(")"));
        let RecordParts {
            fields,
            positional,
            mut names,
        } = record;
        for (i, field) in fields.into_iter().enumerate().rev() {
            parts.push(Part::Field(field));
            if i >= positional {
                parts.push(Part::Text(": "));
                parts.push(Part::Name(names.pop().unwrap_or_default()));
            }
            if i != 0 {
                parts.push(Part::Text(", "));
            }
        }
        parts.push(Part::Text("Record ("));
    }
    let mut parts = Vec::new();
    push(&mut parts, record);
    let mut text = String::new();
    while let Some(part) = parts.pop() {
        match part {
            Part::Text(t) => text.push_str(t),
            Part::Name(name) => text.push_str(&name),
            Part::Field(field) => match vm_text_or_record(heap, field, true) {
                Ok(t) => text.push_str(&t),
                Err(record) => push(&mut parts, record),
            },
        }
    }
    text
}

/// The text of `h`, or its parts if it is a record. `in_record`: `h` is a field.
fn vm_text_or_record(heap: &Heap, h: i64, in_record: bool) -> Result<String, RecordParts> {
    use crate::layout::{cid, flags};
    let class = heap.class(h);
    Ok(match class {
        cid::NULL => "null".to_string(),
        cid::SMI | cid::MINT => heap.int_of(h).unwrap().to_string(),
        cid::DOUBLE => format_double(heap.double_of(h).unwrap()),
        cid::BOOL => heap.bool_of(h).unwrap().to_string(),
        cid::ONE_BYTE_STRING | cid::TWO_BYTE_STRING => string_in_text(heap, h),
        cid::CLOSURE => closure_text(heap, h),
        cid::RECORD => {
            let fields = heap.record(h).unwrap().to_vec();
            return Err(RecordParts {
                positional: fields.len(),
                fields,
                names: Vec::new(),
            });
        }
        cid::GROWABLE_LIST => format!("Instance(length:{}) of '_GrowableList'", heap.list_len(h)),
        cid::LIST | cid::IMMUTABLE_LIST => {
            format!(
                "{} len:{}",
                cid::SDK_CLASSES[class as usize - 1].2,
                heap.list_len(h)
            )
        }
        c if cid::is_typed(c) => {
            let name = cid::SDK_CLASSES[c as usize - 1].2;
            if cid::is_internal_typed(c) && heap.header(h).flags & flags::EXTERNAL != 0 {
                return Ok(format!(
                    "_External{}Array",
                    &name[1..name.len() - "List".len()]
                ));
            }
            name.to_string()
        }
        c if cid::is_simd(c) => simd_string(h).unwrap(),
        cid::SEND_PORT => "SendPort".to_string(),
        cid::CAPABILITY => "Capability".to_string(),
        // The class id of a `StackTrace` of the runtime (`exceptions.rs`).
        1006 => trace_text(h).unwrap_or_default(),
        c if i64::from(c) == TYPE_CLASS => {
            let ty = heap
                .readable_object(h)
                .and_then(|o| o.first())
                .map_or(0, |f| f.0);
            RTI.with(|u| u.borrow().type_object_text(ty, in_record))
        }
        _ => return declared_class_text(heap, h, class),
    })
}

/// The SDK classes with a text of their own in the VM.
#[derive(Clone, Copy)]
enum VmText {
    /// The name of the class, with its arguments.
    Class,
    /// The same for every instance.
    Fixed(&'static str),
    UserTag,
    Pointer,
    DynamicLibrary,
    NativeFinalizer,
    /// The class and the number of slots per element.
    Hash(&'static str, i64),
    RegExp,
    StackTrace,
}

/// The [`VmText`] of the class `name` of the library `uri`: by declaration, so a
/// class of the program with the same name has none.
fn vm_text_of_class(uri: &str, name: &str) -> Option<VmText> {
    Some(match (uri, name) {
        ("dart:core", "_WeakReference" | "_WeakProperty" | "_FinalizerImpl") => VmText::Class,
        ("dart:core", "_RegExp") => VmText::RegExp,
        ("dart:core", "_StackTrace") => VmText::StackTrace,
        ("dart:_compact_hash", "_Map") => VmText::Hash("_Map", 2),
        ("dart:_compact_hash", "_ConstMap") => VmText::Hash("_ConstMap", 2),
        ("dart:_compact_hash", "_Set") => VmText::Hash("_Set", 1),
        ("dart:_compact_hash", "_ConstSet") => VmText::Hash("_ConstSet", 1),
        ("dart:developer", "_UserTag") => VmText::UserTag,
        ("dart:isolate", "_RawReceivePort") => VmText::Fixed("ReceivePort"),
        ("dart:isolate", "_TransferableTypedDataImpl") => VmText::Fixed("TransferableTypedData"),
        ("dart:ffi", "Pointer") => VmText::Pointer,
        ("dart:ffi", "DynamicLibrary") => VmText::DynamicLibrary,
        ("dart:ffi", "_NativeFinalizer") => VmText::NativeFinalizer,
        _ => return None,
    })
}

/// [`vm_text_or_record`] of an object whose class a library declares.
fn declared_class_text(heap: &Heap, h: i64, class: i32) -> Result<String, RecordParts> {
    if let Some(kind) = vm_text_class(i64::from(class)) {
        return Ok(sdk_class_text(heap, h, class, kind));
    }
    if let Some(name) = text_with_arguments(h) {
        return Ok(format!("Instance of '{name}'"));
    }
    let name = registered_name(class);
    // The shape of a record with names has no declaration: its structural type
    // gives them, in the order of the fields.
    if name.as_ref().is_none_or(|name| name == "Record")
        && let Some(object) = heap.readable_object(h)
        && let meta = heap.metadata(h)
        && meta != 0
        && let Some(Type::Record { pos, named }) = global_type(meta - 1)
    {
        return Err(RecordParts {
            fields: object.iter().map(|f| f.0).collect(),
            positional: pos.len(),
            names: named.iter().map(|(name, _)| name.clone()).collect(),
        });
    }
    Ok(format!(
        "Instance of '{}'",
        name.as_deref().unwrap_or("Object")
    ))
}

/// The text of an object of an SDK class. The fields are read by position, the
/// one of the declaration in `native_sdk` (the tests below).
fn sdk_class_text(heap: &Heap, h: i64, class: i32, kind: VmText) -> String {
    let object = heap.readable_object(h);
    let field = |i| object.and_then(|o| o.get(i));
    let int = |i| field(i).and_then(|f| field_int(heap, f)).unwrap_or(0);
    let flag = |i| field(i).and_then(|f| field_bool(heap, f)).unwrap_or(false);
    let reference = |i| field(i).filter(|f| f.1).map_or(0, |f| f.0);
    match kind {
        VmText::Class => text_with_arguments(h)
            .or_else(|| registered_name(class))
            .unwrap_or_default(),
        VmText::Fixed(text) => text.to_string(),
        VmText::UserTag => string_in_text(heap, reference(0)),
        VmText::Pointer => format!("Pointer: address=0x{:x}", int(0) as usize),
        VmText::DynamicLibrary => format!("DynamicLibrary: handle=0x{:x}", int(0) as usize),
        VmText::NativeFinalizer => {
            format!("_NativeFinalizer {}", vm_object_text(heap, reference(0)))
        }
        // `_usedData` and `_deletedKeys` of `_HashVMBase`.
        VmText::Hash(name, slots) => format!("{name} len:{}", int(3) / slots - int(4)),
        VmText::RegExp => {
            let mut text = format!(
                "RegExp: pattern={} flags=",
                string_in_text(heap, reference(0))
            );
            for (enabled, letter) in [
                (!flag(2), 'i'),
                (flag(1), 'm'),
                (flag(4), 's'),
                (flag(3), 'u'),
            ] {
                if enabled {
                    text.push(letter);
                }
            }
            text
        }
        VmText::StackTrace => trace_text(h).unwrap_or_default(),
    }
}

/// A string inside the text of another object, without quotes. The VM writes it
/// with `%s` and loses what follows a NUL, a defect that is not copied.
fn string_in_text(heap: &Heap, h: i64) -> String {
    heap.text(h).map(|t| t.to_dart_string()).unwrap_or_default()
}

/// The closure that `h` is an instantiation of, or `h` itself.
fn function_of_closure(heap: &Heap, h: i64) -> crate::boxes::ClosureRef {
    let mut closure = heap.closure(h).unwrap();
    while let Some((inner, _)) = instantiation_parts(heap, &closure) {
        closure = heap.closure(inner).unwrap();
    }
    closure
}

/// A tear-off or an instantiation describes the underlying function.
fn closure_text(heap: &Heap, h: i64) -> String {
    let closure = function_of_closure(heap, h);
    let mut text = format!("Closure: {}", type_text_of_value(h));
    if let Some((name, is_static)) = TEAROFF_NAMES.with(|m| m.borrow().get(&closure.code).cloned())
    {
        text.push_str(&format!(
            " from Function '{name}':{}.",
            if is_static { " static" } else { "" }
        ));
    }
    text
}

/// Error.safeToString quotes strings, but never calls user overrides.
fn safe_to_string(heap: &Heap, handle: i64, output: &mut StringMut) {
    use crate::layout::cid;
    match heap.class(handle) {
        cid::ONE_BYTE_STRING | cid::TWO_BYTE_STRING => {
            let text = heap.text(handle).expect("string viva");
            output.push('"');
            for u in text.units() {
                match u {
                    0x0A => output.push_str("\\n"),
                    0x0D => output.push_str("\\r"),
                    0x09 => output.push_str("\\t"),
                    0x22 => output.push_str("\\\""),
                    0x5C => output.push_str("\\\\"),
                    u => output.0.push(u),
                }
            }
            output.push('"');
        }
        _ => output.push_str(&vm_object_text(heap, handle)),
    }
}

/// [`describe_string`] as a Rust `String`, for messages (a lone surrogate becomes
/// U+FFFD).
fn describe_handle(heap: &Heap, handle: i64) -> String {
    describe_string(heap, handle).to_dart_string()
}

/// Describes a handle (the `toString` of runtime values), in UTF-16 code units:
/// interpolation and the `print` of a collection with a string that has a lone
/// surrogate do not lose it.
///
/// Depth limited to 4 and to 101 elements, like the SDK 3.6.2 abbreviation for
/// iterables; the exact form is the subset's, not the SDK's.
fn describe_string(heap: &Heap, handle: i64) -> Text {
    let mut output = StringMut::new();
    describe_value(heap, crate::heap::Value::Ref(handle), 4, &mut output);
    output.end()
}

/// An unboxed value, or the description of a `Ref` ([`describe_ref`]).
fn describe_value(heap: &Heap, value: crate::heap::Value, depth: usize, output: &mut StringMut) {
    use crate::heap::Value;
    if depth == 0 {
        output.push_str("...");
        return;
    }
    match value {
        Value::Bool(b) => output.push_str(if b { "true" } else { "false" }),
        Value::Int(i) => output.push_str(&i.to_string()),
        // The VM's text (`1e+21`, `1e-7`, `Infinity`), not Rust's.
        Value::Double(d) => output.push_str(&format_double(d)),
        Value::Ref(r) => describe_ref(heap, r, depth, output),
    }
}

/// The elements `items` between `opens` and `closes`, separated by commas, up to
/// 101 (after that, `...`).
fn describe_sequence(
    heap: &Heap,
    items: &[crate::heap::Value],
    depth: usize,
    opens: char,
    closes: char,
    output: &mut StringMut,
) {
    output.push(opens);
    for (index, item) in items.iter().take(101).enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        describe_value(heap, *item, depth - 1, output);
    }
    if items.len() > 101 {
        output.push_str(", ...");
    }
    output.push(closes);
}

/// The description of a `Ref`, by the block's cid.
fn describe_ref(heap: &Heap, r: i64, depth: usize, output: &mut StringMut) {
    use crate::heap::Value;
    use crate::layout::cid;
    if r == 0 {
        output.push_str("null");
        return;
    }
    // `Smi` (R10): the `int` it carries.
    if crate::heap::smi::is_smi(r) {
        output.push_str(&crate::heap::smi::value(r).to_string());
        return;
    }
    let class = heap.class(r);
    match class {
        cid::ONE_BYTE_STRING | cid::TWO_BYTE_STRING => {
            output.0.extend(heap.text(r).expect("string viva").units());
        }
        cid::LIST | cid::IMMUTABLE_LIST | cid::GROWABLE_LIST => {
            // Up to the 102nd: after the 101st it only matters that there are more (the ellipsis).
            let n = heap.list_len(r);
            let items: Vec<Value> = (0..n.min(102)).map(|i| heap.list_get(r, i)).collect();
            describe_sequence(heap, &items, depth, '[', ']', output);
        }
        cid::RECORD => {
            let items: Vec<Value> = heap
                .record(r)
                .unwrap_or(&[])
                .iter()
                .map(|&x| Value::Ref(x))
                .collect();
            output.push('(');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    output.push_str(", ");
                }
                describe_value(heap, *item, depth - 1, output);
            }
            output.push(')');
        }
        // Boxes (R3): they print as the scalar they carry.
        cid::MINT => output.push_str(&heap.int_of(r).unwrap_or(0).to_string()),
        cid::DOUBLE => output.push_str(&format_double(heap.double_of(r).unwrap_or(0.0))),
        cid::BOOL => output.push_str(if heap.bool_of(r) == Some(true) {
            "true"
        } else {
            "false"
        }),
        cid::CONTEXT | cid::CELL | cid::STRING_ACCUMULATOR | cid::REGEXP_PROGRAM => {
            output.push_str("Instance");
        }
        c if c == cid::CLOSURE || cid::is_typed(c) || cid::is_simd(c) => {
            output.push_str(&vm_object_text(heap, r));
        }
        _ => describe_object(heap, r, depth, output),
    }
}

/// The description of an `INSTANCE` object of the program or the SDK: the class
/// name, and the VM's text for the runtime's error classes (ids 1000–1013 and the
/// `dart:core` ones registered by name).
fn describe_object(heap: &Heap, r: i64, depth: usize, output: &mut StringMut) {
    let Some(object) = heap.object(r) else {
        output.push_str(&vm_object_text(heap, r));
        return;
    };
    let class_id = object.class_id;
    let fields: Vec<crate::heap::Field> = object.to_vec();
    if class_id == 1013 {
        if let Some((b, _)) = fields.first() {
            output.push_str(&format!("{b}"));
        }
        return;
    }
    let name = CLASS_NAMES
        .with(|map| map.borrow().get(&class_id).cloned())
        .unwrap_or_else(|| "Object".to_string());
    // Field `i` as a `Value` (a scalar stored unboxed is an `int`).
    let field_value = |i: usize| -> crate::heap::Value {
        match fields.get(i) {
            Some(&(b, true)) => crate::heap::Value::Ref(b),
            Some(&(b, false)) => crate::heap::Value::Int(b),
            None => crate::heap::Value::Ref(0),
        }
    };
    let text = |i: usize| field_string(heap, fields.get(i).copied());
    let raw = |i: usize| fields.get(i).map_or(0, |(b, _)| *b);
    if name == "Exception" || name == "_Exception" {
        if !fields.is_empty() && fields[0].0 != 0 {
            output.push_str("Exception: ");
            describe_value(heap, field_value(0), depth - 1, output);
        } else {
            output.push_str("Exception");
        }
    } else if name == "FormatException" {
        let m_opt = text(0);
        let s_opt = text(1);
        let off_opt = fields
            .get(2)
            .and_then(|(b, _)| if *b >= 0 { Some(*b) } else { None });
        if let Some(s) = s_opt {
            let m = m_opt.unwrap_or_default();
            if let Some(off) = off_opt {
                let char_idx = off + 1;
                let spaces = " ".repeat(off as usize);
                if m.is_empty() {
                    output.push_str(&format!(
                        "FormatException (at character {char_idx})\n{s}\n{spaces}^\n"
                    ));
                } else {
                    output.push_str(&format!(
                        "FormatException: {m} (at character {char_idx})\n{s}\n{spaces}^\n"
                    ));
                }
            } else if m.is_empty() {
                output.push_str(&format!("FormatException\n{s}"));
            } else {
                output.push_str(&format!("FormatException: {m}\n{s}"));
            }
        } else if let Some(m) = m_opt {
            if m.is_empty() {
                output.push_str("FormatException");
            } else {
                output.push_str(&format!("FormatException: {m}"));
            }
        } else {
            output.push_str("FormatException");
        }
    } else if name == "StateError" {
        match fields.first() {
            Some((b, _)) if *b != 0 => {
                let m = text(0).unwrap_or_else(Text::empty);
                output.push_str(&format!("Bad state: {m}"));
            }
            _ => output.push_str("Bad state"),
        }
    } else if name == "ArgumentError" {
        let m_opt = text(0);
        let n_opt = text(1);
        let has_val = raw(3) != 0;
        if has_val {
            let val_str = match fields.get(2) {
                Some(&(0, true)) | None => "null".to_string(),
                Some(&(v_bits, true)) => {
                    let mut tmp = StringMut::new();
                    safe_to_string(heap, v_bits, &mut tmp);
                    tmp.end().to_dart_string()
                }
                Some(&(v_bits, false)) => v_bits.to_string(),
            };
            match (n_opt, m_opt) {
                (Some(n), Some(m)) => {
                    output.push_str(&format!("Invalid argument ({n}): {m}: {val_str}"))
                }
                (Some(n), None) => output.push_str(&format!("Invalid argument ({n}): {val_str}")),
                (None, Some(m)) => output.push_str(&format!("Invalid argument: {m}: {val_str}")),
                (None, None) => output.push_str(&format!("Invalid argument: {val_str}")),
            }
        } else {
            match (n_opt, m_opt) {
                (Some(n), Some(m)) => output.push_str(&format!("Invalid argument(s) ({n}): {m}")),
                (Some(n), None) => output.push_str(&format!("Invalid argument(s) ({n})")),
                (None, Some(m)) => output.push_str(&format!("Invalid argument(s): {m}")),
                (None, None) => output.push_str("Invalid argument(s)"),
            }
        }
    } else if name == "RangeError" {
        let m_opt = text(0);
        let n_opt = text(1);
        let inv_val = raw(2);
        let start_val = raw(3);
        let end_val = raw(4);
        let kind = raw(5);
        let has_val = raw(6) != 0;

        if kind == 1 {
            // `RangeError._errorExplanation` (dart:core/errors.dart).
            let explanation = if end_val > start_val {
                format!("Not in inclusive range {start_val}..{end_val}")
            } else if end_val < start_val {
                "Valid value range is empty".to_string()
            } else {
                format!("Only valid value is {start_val}")
            };
            match (n_opt, m_opt) {
                (Some(n), Some(m)) => {
                    output.push_str(&format!("RangeError ({n}): {m}: {explanation}: {inv_val}"))
                }
                (Some(n), None) => output.push_str(&format!(
                    "RangeError ({n}): Invalid value: {explanation}: {inv_val}"
                )),
                (None, Some(m)) => {
                    output.push_str(&format!("RangeError: {m}: {explanation}: {inv_val}"))
                }
                (None, None) => output.push_str(&format!(
                    "RangeError: Invalid value: {explanation}: {inv_val}"
                )),
            }
        } else if kind == 2 {
            match (n_opt, m_opt) {
                (Some(n), Some(m)) => output.push_str(&format!("RangeError ({n}): {m}: index should be less than {end_val}: {inv_val}")),
                (Some(n), None) => output.push_str(&format!("RangeError ({n}): Index out of range: index should be less than {end_val}: {inv_val}")),
                (None, Some(m)) => output.push_str(&format!("RangeError: {m}: index should be less than {end_val}: {inv_val}")),
                (None, None) => output.push_str(&format!("RangeError: Index out of range: index should be less than {end_val}: {inv_val}")),
            }
        } else if has_val {
            match (n_opt, m_opt) {
                (Some(n), Some(m)) => output.push_str(&format!("RangeError ({n}): {m}: {inv_val}")),
                (Some(n), None) => {
                    output.push_str(&format!("RangeError ({n}): Value not in range: {inv_val}"))
                }
                (None, Some(m)) => output.push_str(&format!("RangeError: {m}: {inv_val}")),
                (None, None) => {
                    output.push_str(&format!("RangeError: Value not in range: {inv_val}"))
                }
            }
        } else if let Some(m) = m_opt {
            output.push_str(&format!("RangeError: {m}"));
        } else {
            output.push_str("RangeError");
        }
    } else if name == "UnsupportedError" {
        match fields.first() {
            Some((b, _)) if *b != 0 => {
                let m = text(0).unwrap_or_else(Text::empty);
                output.push_str(&format!("Unsupported operation: {m}"));
            }
            _ => output.push_str("Unsupported operation"),
        }
    } else if name == "UnimplementedError" {
        match fields.first() {
            Some((b, _)) if *b != 0 => {
                let m = text(0).unwrap_or_else(Text::empty);
                if m.is_empty() {
                    output.push_str("UnimplementedError");
                } else {
                    output.push_str(&format!("UnimplementedError: {m}"));
                }
            }
            _ => output.push_str("UnimplementedError"),
        }
    } else if name == "AssertionError" {
        match fields.first() {
            Some(&(b, is_ref)) if b != 0 => {
                if is_ref {
                    output.push_str("Assertion failed: ");
                    safe_to_string(heap, b, output);
                } else {
                    output.push_str(&format!("Assertion failed: {b}"));
                }
            }
            _ => output.push_str("Assertion failed"),
        }
    } else if name == "ConcurrentModificationError" {
        // dart:core/errors.dart: without `modifiedObject` the text ends at the
        // period; with it comes `Error.safeToString(modifiedObject)`, which does
        // NOT call the object's `toString` — it uses the VM's identity form.
        // That is why the VM prints `Instance(length:4) of '_GrowableList'` and
        // not `[1,2,3,1]`.
        let target = raw(0);
        if target == 0 {
            output.push_str("Concurrent modification during iteration.");
        } else {
            output.push_str("Concurrent modification during iteration: ");
            safe_to_string(heap, target, output);
            output.push('.');
        }
    } else if name == "TypeError" {
        // With the message (the RTI's `as`, `types.rs`), the VM's `toString` is
        // the message.
        match text(0) {
            Some(t) => output.push_string(&t),
            None => output.push_str("TypeError"),
        }
    } else if name == "NoSuchMethodError" {
        // PENDING: the VM prints "NoSuchMethodError: Class 'X' has no instance
        // getter 'y'." — for that the class name of the receiver is missing at
        // the throw point. Until then, the member name is already what makes the
        // failure diagnosable on the scoreboard.
        match text(0) {
            Some(m) => output.push_str(&format!("NoSuchMethodError: {m}")),
            None => output.push_str("NoSuchMethodError"),
        }
    } else {
        output.push_str(&vm_object_text(heap, r));
    }
}

/// `double.toString` in the form the runtime uses today (`1.0`, `0.5`).
fn double_string(d: f64) -> String {
    vm_double_string(d)
}

/// A new heap string with `s`.
fn fresh_string(s: &str) -> i64 {
    HEAP.with(|heap| heap.borrow_mut().allocate_str(s))
}

/// Converts a (bits, tag) value to a managed heap string (the flat ABI: 1 `int`,
/// 2 `bool`, 3 `Ref`, 4 `double`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_tagged_to_string(bits: i64, tag: u8) -> i64 {
    match tag {
        1 => dartforge_to_string_i64(bits),
        2 => dartforge_to_string_bool(u8::from(bits != 0)),
        4 => dartforge_to_string_f64(f64::from_bits(bits as u64)),
        _ => dartforge_to_string_handle(bits),
    }
}

/// Converts an integer to a managed heap string.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_to_string_i64(value: i64) -> i64 {
    // The digits go straight into a stack buffer (the pairs table of
    // `write_decimal`, the same text as the interpolation for every `int`,
    // `i64::MIN` included) and from there into the new string, already in
    // one-byte form: no `fmt`, no `Text`, no intermediate `String`.
    let mut buf = [0u8; 20];
    let i = write_decimal(&mut buf, value);
    HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        let (h, p) = heap.new_string_units(buf.len() - i, false);
        // SAFETY: `p` has `buf.len() - i` bytes of room; the digits are one-byte
        // units, on the stack.
        unsafe { crate::text::write_units(p, false, crate::text::TextRef::OneByte(&buf[i..])) };
        h
    })
}

/// Converts a double to a managed heap string.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_to_string_f64(value: f64) -> i64 {
    fresh_string(&double_string(value))
}

/// Converts a boolean to a managed heap string.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_to_string_bool(value: u8) -> i64 {
    fresh_string(if value != 0 { "true" } else { "false" })
}

/// Converts any handle (String, Object, List, Record, null) to a string. A string
/// is returned as itself (`String.toString` is `this`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_to_string_handle(handle: i64) -> i64 {
    if handle == 0 {
        return fresh_string("null");
    }
    HEAP.with(|heap| {
        let heap_ref = heap.borrow();
        if crate::layout::is_object(handle) && heap_ref.is_string(handle) {
            return handle;
        }
        let text = describe_string(&heap_ref, handle);
        drop(heap_ref);
        heap.borrow_mut().allocate_string(text.view())
    })
}

#[cfg(test)]
mod tests_vm_object_text {
    use super::*;
    use crate::layout::cid;
    use crate::lists::Element;
    use crate::typed_lists::ty;

    fn check(h: i64, expected: &str) {
        HEAP.with(|heap| {
            let heap = heap.borrow();
            let mut safe = StringMut::new();
            safe_to_string(&heap, h, &mut safe);
            assert_eq!(safe.end().to_dart_string(), expected);
        });
        let text = dartforge_native_Object_toString(h);
        HEAP.with(|heap| assert_eq!(heap.borrow().text(text).unwrap().to_dart_string(), expected));
    }

    /// `vm_object_text` reads fields by position: these are the declarations of
    /// the overlay, the same file for every SDK. No field of an SDK class is
    /// left out of the layout.
    #[test]
    fn fields_read_by_position_are_where_the_overlay_declares_them() {
        fn fields<'a>(source: &'a str, class: &str) -> Vec<&'a str> {
            let start = source.find(&format!("class {class}")).unwrap();
            let body = &source[start..start + source[start..].find("\n}").unwrap()];
            let member = |l: &&str| {
                l.starts_with("  ") && !l.starts_with("   ") && l.trim_end().ends_with(';')
            };
            (body.lines().filter(member))
                .filter(|l| {
                    !["  static ", "  //", "  @", "  }"]
                        .iter()
                        .any(|p| l.starts_with(p))
                })
                .map(|l| {
                    l.trim_end()
                        .trim_end_matches(';')
                        .split(" = ")
                        .next()
                        .unwrap()
                })
                .filter(|l| !l.contains(['(', ')']))
                .filter(|l| !l.contains("=>"))
                .map(|l| l.rsplit(' ').next().unwrap())
                .collect()
        }
        let hash = include_str!("../../../native_sdk/collection/compact_hash.dart");
        let regexp = include_str!("../../../native_sdk/core/regexp_patch.dart");
        let tag = include_str!("../../../native_sdk/developer/profiler.dart");
        let pointer = include_str!("../../../native_sdk/ffi/ffi_patch.dart");
        let library = include_str!("../../../native_sdk/ffi/ffi_dynamic_library_patch.dart");
        let finalizer = include_str!("../../../native_sdk/ffi/ffi_native_finalizer_patch.dart");
        let map = fields(hash, "_HashVMBase implements");
        assert_eq!(map[3..], ["_usedData", "_deletedKeys"], "{map:?}");
        let flags = [
            "pattern",
            "isMultiLine",
            "isCaseSensitive",
            "isUnicode",
            "isDotAll",
        ];
        assert_eq!(fields(regexp, "_RegExp implements")[..5], flags);
        assert_eq!(fields(tag, "_UserTag implements"), ["label"]);
        assert_eq!(fields(pointer, "Pointer<T")[0], "_address");
        assert_eq!(fields(library, "DynamicLibrary ")[0], "_handle");
        assert_eq!(
            fields(finalizer, "_NativeFinalizer implements")[0],
            "_callback"
        );
        // The declarations of 3.14 are these with more members, and no more fields.
        let regexp = include_str!("../../../native_sdk/3.14/core/regexp_patch.dart");
        let finalizer =
            include_str!("../../../native_sdk/3.14/ffi/ffi_native_finalizer_patch.dart");
        assert_eq!(fields(regexp, "_RegExp implements"), [""; 0]);
        assert_eq!(fields(finalizer, "_NativeFinalizer {"), [""; 0]);
    }

    #[test]
    fn list_identity_uses_storage_class_and_logical_length() {
        let growable = HEAP.with(|h| h.borrow_mut().new_growable(1, 8, Element::General));
        check(growable, "Instance(length:1) of '_GrowableList'");
        let fixed = HEAP.with(|h| h.borrow_mut().new_list(cid::LIST, 2, Element::General));
        check(fixed, "_List len:2");
        let immutable = HEAP.with(|h| {
            h.borrow_mut()
                .new_list(cid::IMMUTABLE_LIST, 1, Element::General)
        });
        check(immutable, "_ImmutableList len:1");
        let bytes = HEAP.with(|h| h.borrow_mut().new_typed(ty::UINT8, 16));
        let frame = dartforge_arc_frame_open_v1(1);
        dartforge_arc_frame_copy_v1(frame, 0, bytes);
        check(bytes, "_Uint8List");
        for (class, name) in [
            (cid::BYTE_DATA_VIEW, "_ByteDataView"),
            (
                cid::UNMODIFIABLE_BYTE_DATA_VIEW,
                "_UnmodifiableByteDataView",
            ),
            (cid::view(ty::UINT8, false), "_Uint8ArrayView"),
            (
                cid::view(ty::FLOAT32X4, true),
                "_UnmodifiableFloat32x4ArrayView",
            ),
        ] {
            let view = HEAP
                .with(|h| h.borrow_mut().new_view(class, bytes, 0, 1))
                .unwrap();
            check(view, name);
        }
        dartforge_arc_frame_close_v1(frame);
        let external = HEAP.with(|h| {
            h.borrow_mut()
                .external_typed(ty::UINT8, std::ptr::null_mut(), 0)
        });
        check(external, "_ExternalUint8Array");
        check(
            new_i32x4([-1, 0, 1, 2]),
            "[ffffffff, 00000000, 00000001, 00000002]",
        );
    }

    #[test]
    fn only_the_sdk_declaration_has_vm_text() {
        std::thread::spawn(|| {
            register_rti_table(
                b"C501 0 _Map\nB501 dart:_compact_hash _Map\n\
                  C502 0 _Map\nB502 file:///main.dart _Map\n\
                  C503 1 _WeakReference\nB503 dart:core _WeakReference\n\
                  C504 0 P\nB504 file:///main.dart P\n",
            );
            CLASS_NAMES.with(|m| m.borrow_mut().insert(502, "_Map".to_string()));
            let fields = [(0, true), (0, false), (0, true), (6, false), (1, false)];
            let map = HEAP.with(|h| h.borrow_mut().new_object(501, &fields));
            let frame = dartforge_arc_frame_open_v1(1);
            dartforge_arc_frame_copy_v1(frame, 0, map);
            check(map, "_Map len:2");
            CLASS_NAMES.with(|m| {
                m.borrow_mut()
                    .insert(1010, "ConcurrentModificationError".to_string())
            });
            HEAP.with(|h| {
                let mut heap = h.borrow_mut();
                let error = heap.new_object(1010, &[(map, true)]);
                assert_eq!(
                    describe_handle(&heap, error),
                    "Concurrent modification during iteration: _Map len:2."
                );
            });
            dartforge_arc_frame_close_v1(frame);
            check(
                HEAP.with(|h| h.borrow_mut().new_object(502, &fields)),
                "Instance of '_Map'",
            );
            let weak = HEAP.with(|h| h.borrow_mut().new_object(503, &[]));
            let ty = units_recipe("C503<C504>".encode_utf16().collect());
            dartforge_rti_set(weak, ty);
            check(weak, "_WeakReference<P>");
        })
        .join()
        .unwrap();
    }

    #[test]
    fn type_objects_have_internal_text_only_inside_records() {
        std::thread::spawn(|| {
            register_rti_table(b"C505 0 int\nC506 0 String\n");
            let function = units_recipe("F<0;C505;1;C506;>?".encode_utf16().collect());
            RTI.with(|u| {
                let u = u.borrow();
                assert_eq!(u.type_object_text(function, false), "((String) => int)?");
                assert_eq!(
                    u.type_object_text(function, true),
                    "((dynamic, String) => int)?"
                );
            });
        })
        .join()
        .unwrap();
    }

    #[test]
    fn record_fields_use_vm_text_under_collection() {
        for arc in [false, true] {
            std::thread::spawn(move || {
                register_class_library(601, "dart:developer", "_UserTag");
                register_class_library(602, "dart:core", "_RegExp");
                let (frame, record, names) = HEAP.with(|h| {
                    h.replace(Heap::new(true));
                    let mut heap = h.borrow_mut();
                    if arc {
                        heap.enable_arc();
                    }
                    let frame = heap.push_owning_frame(0);
                    let label = heap.allocate_str("é😀\0b");
                    heap.root(frame, label);
                    let tag = heap.new_object(601, &[(label, true)]);
                    heap.root(frame, tag);
                    let re = heap.new_object(
                        602,
                        &[
                            (label, true),
                            (1, false),
                            (0, false),
                            (Heap::box_bool(true), true),
                            (1, false),
                        ],
                    );
                    heap.root(frame, re);
                    let inner = heap.new_counted_record(&[tag, re]);
                    heap.root(frame, inner);
                    let record = heap.new_object(603, &[(inner, true), (0, true)]);
                    heap.root(frame, record);
                    let names = heap.allocate_str("a");
                    heap.root(frame, names);
                    (frame, record, names)
                });
                dartforge_rti_named_record(record, 1, names);
                dartforge_arc_collect();
                check(
                    record,
                    "Record (Record (é😀\0b, RegExp: pattern=é😀\0b flags=imsu), a: null)",
                );
                HEAP.with(|h| h.borrow_mut().pop_frame(frame));
            })
            .join()
            .unwrap();
        }
    }
}
