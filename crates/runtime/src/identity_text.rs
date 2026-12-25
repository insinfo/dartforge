// Native runtime: how a value is described without running its `toString`
// (`Object.toString`, `Error.safeToString`), the VM's `ToCString`: a list,
// a map and a set by their class and length, a record by its fields, a
// typed list by its class, the other objects as `Instance of 'C'`.
//
// The SDK classes with a text of their own come from the `D` lines of the RTI
// table (`emit_native/src/lower/identity_text.rs`), which knows them by
// declaration (a class of the program named `_Map` is not one) and says where
// their fields are.

/// The text of a class described neither as `Instance of 'C'` nor by its
/// fixed class id. The numbers are field indices.
enum IdentityText {
    /// `name len:N`: a hash table with two data slots per entry (`2`) or one.
    Hash { name: String, slots: i64, used: usize, deleted: usize },
    /// The same text for every instance.
    Fixed(String),
    /// The type, without `Instance of`.
    TypeName,
    /// A text and a field in hexadecimal.
    Address { text: String, field: usize },
    /// A text and the description of a field.
    Prefixed { text: String, field: usize },
    /// The text in a `String` field.
    Label(usize),
    /// `RegExp: pattern=… flags=…`: the pattern and the fields of
    /// `m`, `i` (kept as "case sensitive"), `s` and `u`.
    RegExp([usize; 5]),
}

thread_local! {
    static IDENTITY_TEXTS: RefCell<HashMap<i64, IdentityText>> = RefCell::new(HashMap::default());
}

/// Reads one `D` line: the kind and its parts, separated by spaces.
fn register_identity_text(class: i64, line: &str) {
    let parts: Vec<&str> = line.split(' ').collect();
    let index = |i: usize| parts[i].parse::<usize>().expect("field index");
    let text = match parts[0] {
        "H" => IdentityText::Hash {
            name: parts[1].to_string(),
            slots: index(2) as i64,
            used: index(3),
            deleted: index(4),
        },
        "T" => IdentityText::Fixed(parts[1].to_string()),
        "G" => IdentityText::TypeName,
        "A" => IdentityText::Address { field: index(1), text: parts[2..].join(" ") },
        "P" => IdentityText::Prefixed { field: index(1), text: parts[2..].join(" ") },
        "L" => IdentityText::Label(index(1)),
        "R" => IdentityText::RegExp([index(1), index(2), index(3), index(4), index(5)]),
        _ => panic!("unknown identity text: {line}"),
    };
    IDENTITY_TEXTS.with(|m| m.borrow_mut().insert(class, text));
}

/// Appends the identity text of `v` (a value in a `Ref` position). `in_record`:
/// a field of a record, where a type is written `Type: T`.
///
/// The caller holds no mutable borrow of the heap nor of the RTI.
fn push_identity_text(v: i64, in_record: bool, out: &mut StringMut) {
    use crate::layout::cid;
    if v == 0 {
        return out.push_str("null");
    }
    if crate::heap::smi::is_smi(v) {
        return out.push_str(&crate::heap::smi::value(v).to_string());
    }
    if let Some(t) = simd_string(v) {
        return out.push_str(&t);
    }
    let class = HEAP.with(|h| h.borrow().class(v));
    match class {
        cid::MINT => {
            let i = HEAP.with(|h| h.borrow().int_of(v)).unwrap_or(0);
            return out.push_str(&i.to_string());
        }
        cid::DOUBLE => {
            let d = HEAP.with(|h| h.borrow().double_of(v)).unwrap_or(0.0);
            return out.push_str(&format_double(d));
        }
        cid::BOOL => {
            let b = HEAP.with(|h| h.borrow().bool_of(v)) == Some(true);
            return out.push_str(if b { "true" } else { "false" });
        }
        cid::ONE_BYTE_STRING | cid::TWO_BYTE_STRING => {
            return HEAP.with(|h| {
                if let Some(t) = h.borrow().text(v) {
                    out.push_view(t);
                }
            });
        }
        cid::LIST | cid::IMMUTABLE_LIST | cid::GROWABLE_LIST => {
            let n = HEAP.with(|h| h.borrow().list_len(v));
            return out.push_str(&match class {
                cid::LIST => format!("_List len:{n}"),
                cid::IMMUTABLE_LIST => format!("_ImmutableList len:{n}"),
                _ => format!("Instance(length:{n}) of '_GrowableList'"),
            });
        }
        cid::RECORD => return push_record_text(v, out),
        cid::CLOSURE => return out.push_str(&closure_text(v)),
        // The class alone, as registered: the name the VM gives the class, not
        // the one its `runtimeType` shows.
        c if cid::is_typed(c) => {
            let (_, _, name) = cid::SDK_CLASSES[c as usize - 1];
            return out.push_str(name);
        }
        _ => {}
    }
    let class = i64::from(class);
    if class == TYPE_CLASS {
        let t = HEAP.with(|h| h.borrow().object(v).and_then(|o| o.first()).map(|f| f.0));
        if let Some(t) = t {
            if in_record {
                out.push_str("Type: ");
            }
            return out.push_str(&RTI.with(|u| u.borrow().text(t)));
        }
    }
    if push_registered_text(v, class, out) {
        return;
    }
    // A record with a named field is an object of its shape
    // (`emit_native/src/lower/records.rs`), which has the type of a record.
    if has_record_type(v) {
        return push_record_text(v, out);
    }
    // A generic with reified arguments: the name includes the arguments
    // (`Instance of 'Caixa<int>'`), like the VM; without arguments, the class's
    // registered name.
    let name = text_with_arguments(v)
        .unwrap_or_else(|| CLASS_NAMES.with(|m| m.borrow().get(&class).cloned()).unwrap_or_default());
    out.push_str(&format!("Instance of '{name}'"));
}

/// The stored type of the object `v` is that of a record.
fn has_record_type(v: i64) -> bool {
    let metadata = HEAP.with(|h| h.borrow().header(v).metadata);
    metadata != 0 && RTI.with(|u| matches!(u.borrow().ty(i64::from(metadata) - 1), Type::Record { .. }))
}

/// `Record (1, a: x)`: the positional fields and then the named ones.
fn push_record_text(v: i64, out: &mut StringMut) {
    let fields: Vec<i64> = HEAP.with(|h| {
        let h = h.borrow();
        match h.record(v) {
            Some(fields) => fields.to_vec(),
            None => h.object(v).map(|o| o.iter().map(|f| f.0).collect()).unwrap_or_default(),
        }
    });
    let names: Vec<String> = RTI.with(|u| {
        let mut u = u.borrow_mut();
        let t = ref_type(&mut u, v);
        match u.ty(t) {
            Type::Record { named, .. } => named.iter().map(|(n, _)| n.clone()).collect(),
            _ => Vec::new(),
        }
    });
    let positional = fields.len().saturating_sub(names.len());
    out.push_str("Record (");
    for (i, &f) in fields.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        if let Some(n) = i.checked_sub(positional).and_then(|i| names.get(i)) {
            out.push_str(&format!("{n}: "));
        }
        push_identity_text(f, true, out);
    }
    out.push_str(")");
}

/// The VM's `Closure::ToCString`: the signature and, for a tear-off, the
/// function (`from Function 'name':[ static].`).
fn closure_text(v: i64) -> String {
    // An instantiation (`f<int>`) is described by the function it instantiates.
    let code = HEAP.with(|h| {
        let h = h.borrow();
        let c = h.closure(v)?;
        let mut code = c.code;
        let mut inner = instantiation_parts(&h, &c).map(|(i, _)| i);
        while let Some(i) = inner {
            let ci = h.closure(i)?;
            code = ci.code;
            inner = instantiation_parts(&h, &ci).map(|(i, _)| i);
        }
        Some(code)
    });
    let signature = type_text_of_value(v);
    let from = code
        .and_then(|code| TEAROFF_NAMES.with(|m| m.borrow().get(&code).cloned()))
        .map(|(name, is_static)| format!(" from Function '{name}':{}.", if is_static { " static" } else { "" }))
        .unwrap_or_default();
    format!("Closure: {signature}{from}")
}

/// The text of an instance of a class with a `D` line; `false` without one.
fn push_registered_text(v: i64, class: i64, out: &mut StringMut) -> bool {
    IDENTITY_TEXTS.with(|m| {
        let m = m.borrow();
        let Some(text) = m.get(&class) else {
            return false;
        };
        let fields = HEAP.with(|h| h.borrow().object(v).map(|o| o.to_vec())).unwrap_or_default();
        let raw = |i: usize| fields.get(i).map_or(0, |f| f.0);
        let int = |i: usize| match fields.get(i) {
            Some(&(b, true)) => HEAP.with(|h| h.borrow().int_of(b)).unwrap_or(0),
            Some(&(b, false)) => b,
            None => 0,
        };
        let flag = |i: usize| match fields.get(i) {
            Some(&(b, true)) => HEAP.with(|h| h.borrow().bool_of(b)) == Some(true),
            Some(&(b, false)) => b & 0xff != 0,
            None => false,
        };
        match text {
            IdentityText::Hash { name, slots, used, deleted } => {
                out.push_str(&format!("{name} len:{}", int(*used) / slots - int(*deleted)));
            }
            IdentityText::Fixed(t) => out.push_str(t),
            IdentityText::TypeName => out.push_str(&type_text_of_value(v)),
            IdentityText::Address { text, field } => out.push_str(&format!("{text}{:#x}", int(*field))),
            IdentityText::Prefixed { text, field } => {
                out.push_str(text);
                push_identity_text(raw(*field), false, out);
            }
            IdentityText::Label(field) => push_identity_text(raw(*field), false, out),
            IdentityText::RegExp([pattern, multi_line, case_sensitive, dot_all, unicode]) => {
                out.push_str("RegExp: pattern=");
                push_identity_text(raw(*pattern), false, out);
                out.push_str(" flags=");
                // The order of the VM's `RegExpFlags::ToCString`.
                for (on, letter) in [
                    (!flag(*case_sensitive), "i"),
                    (flag(*multi_line), "m"),
                    (flag(*dot_all), "s"),
                    (flag(*unicode), "u"),
                ] {
                    if on {
                        out.push_str(letter);
                    }
                }
            }
        }
        true
    })
}
