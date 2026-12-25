// Native runtime: cells, contexts and closures (unified space, P2:
// docs/NATIVO-ESPACO-UNIFICADO.md §2.5 and `boxes.rs`).
//
// Generated code creates and reads cells, contexts and closures inline
// (`llvm/caixas_ir.rs`). The functions below remain for the ABI: the creation
// ones as the slow path, and the reading ones for the runtime and for whatever
// still declares them (`llvm/externs.rs`). The `(bits, tag)` pair ABI (tags 1
// int, 2 bool, 3 reference, 4 double) of the old externs becomes a `Field`: the
// word in the written representation and whether it is a reference.

/// The `Field` of a `(bits, tag)` pair of the old ABI: only tag 3 is a reference;
/// `bool` is 0/1 and `double`, its bits.
fn pair_field(bits: i64, tag: u8) -> crate::heap::Field {
    match tag {
        1 | 4 => (bits, false),
        2 => (i64::from(bits != 0), false),
        3 => (bits, true),
        _ => panic!("invalid value tag"),
    }
}

/// The typed body of `h` if it is a closure with ABI `abi` (the one the caller
/// expects), otherwise 0 — and the caller goes through the uniform entry. Only
/// reads the heap.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_closure_typed(h: i64, abi: i64) -> i64 {
    heap_without_borrow(|heap| match heap.closure(h) {
        Some(c) if c.abi == abi && abi != 0 => c.typed_one,
        _ => 0,
    })
}

/// Returns the canonical tear-off of a top-level function (always the same handle).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_tearoff(code_id: i64) -> i64 {
    HEAP.with(|heap| heap.borrow_mut().tearoff(code_id))
}

/// [`dartforge_tearoff`] with the typed body of the function (`typed`, its ABI
/// `abi`), stored when this call creates the canonical tear-off: a typed call
/// (`dartforge_closure_typed`, the inline check of the emitter) then skips the
/// uniform entry. May allocate the first time; neither throws nor runs Dart.
///
/// ```
/// use dartforge_runtime::abi::*;
/// let t = dartforge_tearoff_typed(91, 1234, 7);
/// assert_eq!(t, dartforge_tearoff_typed(91, 1234, 7));
/// assert_eq!(t, dartforge_tearoff(91));
/// assert_eq!(dartforge_closure_typed(t, 7), 1234);
/// assert_eq!(dartforge_closure_typed(t, 8), 0);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_tearoff_typed(code_id: i64, typed: i64, abi: i64) -> i64 {
    HEAP.with(|heap| heap.borrow_mut().tearoff_typed(code_id, typed, abi))
}

/// [`dartforge_tearoff`] under ARC: the canonical tear-off with an owner of the
/// code, independent of the registration that keeps it. May allocate the first
/// time; neither throws nor runs Dart.
///
/// ```
/// use dartforge_runtime::abi::*;
/// let a = dartforge_arc_tearoff_owned_v1(77);
/// assert_eq!(a, dartforge_arc_tearoff_owned_v1(77));
/// dartforge_arc_release(a);
/// dartforge_arc_release(a);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_arc_tearoff_owned_v1(code_id: i64) -> i64 {
    HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        let h = heap.tearoff(code_id);
        heap.retain_code_owner(h);
        h
    })
}

/// Queries the symbolic code of a closure for indirect dispatch.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_closure_code(handle: i64) -> i64 {
    HEAP.with(|heap| heap.borrow().closure(handle).expect("closure esperada").code)
}

/// The four fields of nobody (`abi` 0): what [`dartforge_closure_header`]
/// returns for something that is not a closure.
static CLOSURE_NONE: [i64; 4] = [0; 4];

/// The address of the four fields of closure `h` (code, context, typed body, ABI
/// — the order of the old `CabecalhoDeClosure`), or those of [`CLOSURE_NONE`] for
/// something that is not a closure. Generated code reads the block directly
/// (`lower/closures.rs`); this remains for the ABI.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_closure_header(h: i64) -> i64 {
    heap_without_borrow(|heap| match heap.closure(h) {
        Some(_) => h + (crate::layout::offsets::BODY as i64 - crate::layout::HANDLE_OFFSET),
        None => CLOSURE_NONE.as_ptr() as i64,
    })
}

// --- P1: uniform closure convention (docs/NATIVO-PLANO.md §7.4) ------------

/// Reads a mutable capture as a reference. The word of a scalar does not tell the
/// type: it comes out as `int` (generated code reads the cell in the local's
/// representation and never calls this).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_cell_get_ref(handle: i64) -> i64 {
    let (bits, is_ref_kind) = HEAP.with(|heap| heap.borrow().cell(handle));
    if is_ref_kind { bits } else { HEAP.with(|heap| heap.borrow_mut().box_int(bits)) }
}

/// The address of a closure's uniform entry (the code written in it). A value
/// that is not a closure (null, or another object called as a function) gives the
/// entry of its `call`, or the one of a missing selector.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_closure_entry(handle: i64) -> i64 {
    let code = HEAP.with(|heap| heap.borrow().closure(handle).map(|c| c.code));
    // An object of a class with a method `call` (callable class): the method's entry
    // in the class table has the same convention (receiver, args, desc). A field or
    // a getter `call` does not make the object a function
    // (`emit_native/src/pruning.rs`, `CALL_OF_OBJECT`).
    code.or_else(|| class_method(dartforge_value_class(handle), name_hash("f:call")).map(|f| f as i64))
        .unwrap_or_else(|| {
            // Another object without `call`, or null: its `noSuchMethod`
            // receives the `Invocation` of `call`, as in the VM (the entry of a
            // missing selector).
            MISSING_SELECTOR.with(|s| *s.borrow_mut() = "c:call".to_string());
            dartforge_nsm_selector as usize as i64
        })
}

thread_local! {
    /// What a closure entry says of itself when asked ([`closure_text_of`]).
    static ENTRY_TEXT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The texts of the closure entries that refused a call, by code: `toString` of
/// the error reads the signature after the call ended, maybe in another isolate.
fn refused_entries() -> &'static std::sync::RwLock<HashMap<i64, String>> {
    static T: std::sync::OnceLock<std::sync::RwLock<HashMap<i64, String>>> = std::sync::OnceLock::new();
    T.get_or_init(Default::default)
}

/// The closure that `closure` instantiates (`f<int>`), or itself.
fn uninstantiated(closure: i64) -> i64 {
    HEAP.with(|h| {
        let h = h.borrow();
        let mut closure = closure;
        while let Some((inner, _)) = h.closure(closure).and_then(|c| instantiation_parts(&h, &c)) {
            closure = inner;
        }
        closure
    })
}

/// The text of the entry of `closure` (`lower/closure_names.rs`): the entry is
/// called with a descriptor of −1 arguments, which no signature takes, and gives
/// its text to [`dartforge_nsm_closure`] instead of throwing.
fn closure_text_of(closure: i64) -> String {
    let Some(code) = HEAP.with(|h| h.borrow().closure(closure).map(|c| c.code)) else {
        return String::new();
    };
    // The slot of the type arguments is at −1.
    let (slots, desc) = ([0i64; 2], [-1i64, 0]);
    let args = slots[1..].as_ptr();
    ENTRY_TEXT.with(|t| t.borrow_mut().take());
    with_roots(&[closure], || {
        #[cfg(not(target_arch = "wasm32"))]
        dart_r3(code as usize, closure, args as i64, desc.as_ptr() as i64);
        #[cfg(target_arch = "wasm32")]
        dart_apply(code as usize, closure, args, desc.as_ptr());
    });
    ENTRY_TEXT.with(|t| t.borrow_mut().take()).unwrap_or_default()
}

/// The name and the declared signature (when it is not the type of the closure)
/// that the entry text `text` gives for `closure`: the first line, or, in the
/// tear-off of a method the receiver may override, the line with its class.
fn entry_text_for(text: &str, closure: i64) -> (String, Option<String>) {
    let mut lines = text.split('\n');
    let mut chosen = lines.next().unwrap_or_default();
    if text.len() > chosen.len() {
        let receiver = HEAP.with(|h| {
            let h = h.borrow();
            let (context, _) = h.closure(closure)?.context;
            h.object(context)?.get(0).map(|f| f.0)
        });
        let class = dartforge_value_class(receiver.unwrap_or(0)).to_string();
        chosen = lines
            .filter_map(|l| l.split_once('\t'))
            .find(|(ids, _)| ids.split(',').any(|id| id == class))
            .map_or(chosen, |(_, line)| line);
    }
    match chosen.split_once('\t') {
        Some((name, signature)) => (name.to_string(), declared_signature_text(signature)),
        None => (chosen.to_string(), None),
    }
}

/// The signature of the function of `closure` in the message of the error of a
/// call that did not match, as the VM declares it.
fn closure_signature(closure: i64) -> String {
    let closure = uninstantiated(closure);
    let code = HEAP.with(|h| h.borrow().closure(closure).map_or(0, |c| c.code));
    let text = refused_entries().read().unwrap_or_else(|e| e.into_inner()).get(&code).cloned();
    text.and_then(|t| entry_text_for(&t, closure).1).unwrap_or_else(|| type_text_of_value(closure))
}

/// The call `args`/`desc` of `closure` does not match its signature: its
/// `noSuchMethod` (that of `Object`) throws the `NoSuchMethodError`, which names
/// the function as the entry's `text` does. Without a text, the entry is that of
/// an instantiation, and the function is the one it instantiates.
///
/// # Safety
/// `args` and `desc` are the vector and descriptor of a uniform call (the tuple
/// slot after the arguments included), or those of [`closure_text_of`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_nsm_closure(closure: i64, text: i64, args: *const i64, desc: *const i64) {
    let mut text = HEAP.with(|h| h.borrow().text(text).map(|t| t.to_dart_string()).unwrap_or_default());
    // SAFETY: the call's descriptor.
    let (npos, n_named) = unsafe { (*desc, *desc.add(1)) };
    if npos < 0 {
        ENTRY_TEXT.with(|t| *t.borrow_mut() = Some(text));
        return;
    }
    // SAFETY: the call's vector.
    let passed = unsafe { std::slice::from_raw_parts(args, (npos + n_named) as usize) }.to_vec();
    with_roots(&passed, || {
        with_roots(&[closure], || {
            let function = uninstantiated(closure);
            if text.is_empty() {
                text = closure_text_of(function);
            }
            let code = HEAP.with(|h| h.borrow().closure(function).map_or(0, |c| c.code));
            let (name, _) = entry_text_for(&text, function);
            refused_entries().write().unwrap_or_else(|e| e.into_inner()).insert(code, text);
            let name = error_text(&name);
            // SAFETY: the same vector and descriptor.
            unsafe { dartforge_nsm_mismatch(closure, name, 0, args, desc) };
        });
    });
}

/// Throws the `NoSuchMethodError` of a function-value call without a function.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_nsm_call() {
    let name = HEAP.with(|heap| heap.borrow_mut().allocate_str("call"));
    let error = with_roots(&[name], || dartforge_no_such_method_error_new(name));
    with_roots(&[error], || dartforge_exception_throw(error, 3));
}

/// How many type arguments the tuple `tuple` has (0 for none).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_tuple_len(tuple: i64) -> i64 {
    tuple_arguments(tuple).len() as i64
}

/// The RTI tuple of a generic closure's body: the `n_outside` type arguments of
/// its creator (`from_outside`, `0` with none; whatever is missing is `dynamic`)
/// followed by its own — those of the call (`own`, the tuple in the slot after
/// the arguments) or, when the call passed none (`0`), the defaults (`pattern`,
/// the instantiation to bounds).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_tuple_join(from_outside: i64, n_outside: i64, own: i64, pattern: i64) -> i64 {
    let mut v = tuple_arguments(from_outside);
    v.resize(usize::try_from(n_outside).unwrap_or(0), 0);
    v.extend(tuple_arguments(if own > 0 { own } else { pattern }));
    RTI.with(|u| u.borrow_mut().intern(Type::Tuple(v)))
}

/// Checks a call descriptor `[n_pos, n_nom, hash…]` against the signature
/// `[n_required, n_pos, n_nom, hash…, required…]` of the called function:
/// positionals between the required count and the total, every named argument
/// passed exists, every `required` named argument was passed.
///
/// # Safety
/// Both pointers are constant vectors emitted by the compiler, with the size
/// their own headers state.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_args_match(desc: *const i64, sig: *const i64) -> u8 {
    // SAFETY: headers of the emitter's constant vectors.
    let (npos, n_named) = unsafe { (*desc, *desc.add(1)) };
    let (required_count, total, sig_named) = unsafe { (*sig, *sig.add(1), *sig.add(2)) };
    if npos < required_count || npos > total {
        return 0;
    }
    let n_named = usize::try_from(n_named).unwrap_or(0);
    let sig_named = usize::try_from(sig_named).unwrap_or(0);
    // SAFETY: the sizes come from the headers.
    let passed = unsafe { std::slice::from_raw_parts(desc.add(2), n_named) };
    let name_list = unsafe { std::slice::from_raw_parts(sig.add(3), sig_named) };
    let required = unsafe { std::slice::from_raw_parts(sig.add(3 + sig_named), sig_named) };
    if passed.iter().any(|h| !name_list.contains(h)) {
        return 0;
    }
    for (h, req) in name_list.iter().zip(required) {
        if *req != 0 && !passed.contains(h) {
            return 0;
        }
    }
    1
}

/// The position (among the named ones) of the argument named `hash` in the
/// descriptor, or -1 if it was not passed.
///
/// # Safety
/// `desc` is a constant descriptor emitted by the compiler.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_arg_index(desc: *const i64, hash: i64) -> i64 {
    // SAFETY: header and names of the constant descriptor.
    let n_named = usize::try_from(unsafe { *desc.add(1) }).unwrap_or(0);
    let passed = unsafe { std::slice::from_raw_parts(desc.add(2), n_named) };
    passed
        .iter()
        .position(|h| *h == hash)
        .map_or(-1, |p| p as i64)
}

/// The length of a core list, or 0 for whatever is not a list.
fn list_length(h: i64) -> usize {
    HEAP.with(|heap| {
        let heap = heap.borrow();
        if heap.is_list(h) { heap.list_len(h) } else { 0 }
    })
}

/// The VM's `Function._apply` receives `[function, positional…, named…]` and the
/// names in a second list, already produced by the Dart patch of `Function.apply`.
/// Rebuilds the uniform closure ABI, including the names descriptor.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Function_apply(arguments: i64, names: i64) -> i64 {
    with_roots(&[arguments, names], || {
        let count = list_length(arguments);
        let named = list_length(names);
        if count == 0 || named >= count {
            dartforge_nsm_call();
            return 0;
        }
        // The elements in a `Ref` position (the lists are the patch's general
        // ones; the box, if any, stays alive in the list itself).
        let (function, mut args, name_list) = HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            let function = heap.list_get_ref(arguments, 0);
            // The slot after the arguments is the type tuple's (none).
            let args: Vec<i64> = (1..count).map(|i| heap.list_get_ref(arguments, i)).chain(std::iter::once(0)).collect();
            let name_list: Vec<Option<String>> = (0..named)
                .map(|i| {
                    let v = heap.list_get_ref(names, i);
                    heap.text(v).map(|t| t.to_dart_string())
                })
                .collect();
            (function, args, name_list)
        });
        let n_pos = count - 1 - named;
        let mut desc = vec![n_pos as i64, named as i64];
        let Some(name_list) = name_list.into_iter().collect::<Option<Vec<String>>>() else {
            dartforge_nsm_call();
            return 0;
        };
        // The named arguments go in the order of their names, as in the
        // descriptors of the program: an `Invocation` and the text of an error
        // show it.
        let mut passed: Vec<(String, i64)> = name_list.into_iter().zip(args[n_pos..].iter().copied()).collect();
        passed.sort();
        for (i, (name, value)) in passed.into_iter().enumerate() {
            args[n_pos + i] = value;
            let hash = name_hash(&name);
            // No descriptor of the program may have this name.
            let known = argument_names().read().unwrap_or_else(|e| e.into_inner()).contains_key(&hash);
            if !known {
                argument_names().write().unwrap_or_else(|e| e.into_inner()).insert(hash, name);
            }
            desc.push(hash);
        }
        with_roots(&args, || {
            let code = dartforge_closure_entry(function);
            if code == 0 { return 0; }
            // SAFETY: `dartforge_closure_entry` returns the address of a uniform
            // entry generated with the signature (closure, arguments, descriptor).
            // Through the port (`exceptions_tables.rs`): both pointers pass as
            // words, the same argument passing on the 64-bit targets.
            #[cfg(not(target_arch = "wasm32"))]
            let result = dart_r3(code as usize, function, args.as_ptr() as i64, desc.as_ptr() as i64);
            // WebAssembly checks the exact signature of an indirect call, and its
            // pointers are 32-bit: the entry is called with its own type, through
            // its own port (`dart_apply`, no ARC there).
            #[cfg(target_arch = "wasm32")]
            let result = dart_apply(code as usize, function, args.as_ptr(), desc.as_ptr());
            result
        })
    })
}

#[cfg(test)]
mod function_apply_tests {
    use super::*;

    extern "C" fn entry(_closure: i64, args: *const i64, desc: *const i64) -> i64 {
        // The Dart patch supplies 1 positional and two named ones in the order c,b;
        // the entry gets them in the order of the names.
        dartforge_gc_collect();
        let matches = unsafe {
            *desc == 1 && *desc.add(1) == 2
                && *desc.add(2) == name_hash("b") && *desc.add(3) == name_hash("c")
                && *args.add(1) == 0 && *args.add(2) == *args
        };
        let value_alive = HEAP.with(|heap| heap.borrow().text(unsafe { *args }).is_some_and(|t| t.to_dart_string() == "valor"));
        i64::from(matches && value_alive)
    }

    #[test]
    fn function_apply_forwards_named_descriptor_to_uniform_entry() {
        use crate::heap::Value;
        use crate::lists::Element;
        let function = dartforge_tearoff(entry as usize as i64);
        with_roots(&[function], || {
            let c = HEAP.with(|heap| heap.borrow_mut().allocate_str("c"));
            with_roots(&[c], || {
                let b = HEAP.with(|heap| heap.borrow_mut().allocate_str("b"));
                with_roots(&[b], || {
                    let value = HEAP.with(|heap| heap.borrow_mut().allocate_str("valor"));
                    with_roots(&[value], || {
                        let arguments = HEAP.with(|heap| {
                            let mut heap = heap.borrow_mut();
                            let l = heap.new_list(crate::layout::cid::LIST, 4, Element::General);
                            heap.list_set(l, 0, Value::Ref(function));
                            heap.list_set(l, 1, Value::Ref(value));
                            heap.list_set(l, 2, Value::Ref(value));
                            l
                        });
                        with_roots(&[arguments], || {
                            let names = HEAP.with(|heap| {
                                let mut heap = heap.borrow_mut();
                                let l = heap.new_list(crate::layout::cid::LIST, 2, Element::General);
                                heap.list_set(l, 0, Value::Ref(c));
                                heap.list_set(l, 1, Value::Ref(b));
                                l
                            });
                            assert_eq!(dartforge_native_Function_apply(arguments, names), 1);
                        });
                    });
                });
            });
        });
    }
}
