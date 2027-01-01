// Native runtime: the `dart:developer` natives (the VM's `runtime/lib/developer.cc`
// and `timeline.cc`). Without a debugging service, events and logs go nowhere
// and whoever asks for server information receives `null` on the port.

/// The id of a `SendPort` (the `_SendPort._id` of the `dart:isolate` overlay:
/// the first field).
fn send_port_id(port: i64) -> i64 {
    native_field(port)
}

/// `Developer_debugger(when, message)`: without a debugger, returns `when`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_debugger(when: u8, _message: i64) -> u8 {
    when
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_inspect(object: i64) -> i64 {
    object
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn dartforge_native_Developer_log(
    _message: i64,
    _instant: i64,
    _sequence: i64,
    _level: i64,
    _name: i64,
    _zone: i64,
    _error: i64,
    _trace: i64,
) -> i64 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_postEvent(_type: i64, _data: i64) {}

thread_local! {
    // Copy the method's code units. Only the zone-bound handler needs a root.
    static EXTENSIONS: RefCell<std::collections::HashMap<Vec<u16>, i64>> = RefCell::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_lookupExtension(method: i64) -> i64 {
    let key = with_string(method, |s| s.units().collect::<Vec<_>>());
    EXTENSIONS.with(|handlers| handlers.borrow().get(&key).copied().unwrap_or(0))
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_registerExtension(method: i64, handler: i64) -> i64 {
    let key = with_string(method, |s| s.units().collect());
    EXTENSIONS.with(|handlers| {
        let mut handlers = handlers.borrow_mut();
        // Entries live until isolate shutdown. Keep their roots separate from ports and timers.
        let root = -0x7100_0000_0000 - handlers.len() as i64;
        if let std::collections::hash_map::Entry::Vacant(entry) = handlers.entry(key) {
            HEAP.with(|h| h.borrow_mut().set_global_root(root, handler));
            entry.insert(handler);
        }
    });
    0
}

/// The version of the service protocol: 4.16 in the VM 3.6.2 and 4.21 in 3.14.5.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_getServiceMajorVersion() -> i64 {
    4
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_getServiceMinorVersion() -> i64 {
    if library_since(3, 14) { 21 } else { 16 }
}

/// `Developer_getServerInfo(port)`: without a server, `null` on the port.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_getServerInfo(port: i64) {
    post(send_port_id(port), Graph::null_val());
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_webServerControl(
    port: i64,
    _enable: u8,
    _silence: i64,
) {
    post(send_port_id(port), Graph::null_val());
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_getIsolateIdFromSendPort(port: i64) -> i64 {
    allocate_str(&format!("isolates/{}", send_port_id(port)))
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_getObjectId(_object: i64) -> i64 {
    // TODO: Implement the VM service's per-isolate object ID ring and its GC lifetime.
    0
}

/// `Developer_reachability_barrier`: how many full collections have happened (the
/// VM's barrier advances on each one).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_reachability_barrier() -> i64 {
    HEAP.with(|h| h.borrow().stats().collections as i64)
}

/// `Developer_NativeRuntime_buildId`: the executable does not have the build id
/// of a VM AOT snapshot.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_NativeRuntime_buildId() -> i64 {
    // TODO: Expose the linked snapshot's build ID when the AOT linker provides one.
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Timeline_isDartStreamEnabled() -> u8 {
    0
}

/// `NativeRuntime.streamTimelineTo` (3.14): there is no timeline here, and the message
/// is that of a VM built without it.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_NativeRuntime_streamTimelineTo(
    _recorder: i64,
    _path: i64,
    _streams: i64,
    _profiler: u8,
    _interval: i64,
) {
    throw_unsupported("Timeline support was excluded during build.");
}

/// `NativeRuntime.stopStreamingTimeline` (3.14), as above.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Developer_NativeRuntime_stopStreamingTimeline() {
    throw_unsupported("Timeline support was excluded during build.");
}

/// `_postTimerEvent` (3.14): an event of the VM service, which does not exist here.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Timer_postTimerEvent(_milliseconds: i64) {}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Timeline_getNextTaskId() -> i64 {
    // Tasks and flows share a sequence, seeded once per thread as in the VM.
    thread_local! {
        static NEXT: std::cell::Cell<i64> = std::cell::Cell::new((entropy() as i64 >> 2) | 1);
    }
    NEXT.with(|next| {
        let id = next.get();
        next.set(id.wrapping_add(1));
        id
    })
}

/// `Timeline_getTraceClock`: the monotonic clock in microseconds.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Timeline_getTraceClock() -> i64 {
    dartforge_native_Stopwatch_now() / 1000
}

#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Timeline_reportTaskEvent(
    _id: i64,
    _stream: i64,
    _type: i64,
    _name: i64,
    _args: i64,
) {
}

/// `SendPort.nativePort` (the `NativePort` of `dart:ffi`): the port id.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_SendPort_get_id(port: i64) -> i64 {
    send_port_id(port)
}

#[cfg(test)]
mod tests_developer {
    use super::*;

    #[test]
    fn extensions_root_handlers_and_compare_dart_string_contents() {
        let method = |unit| {
            let mut units: Vec<_> = "ext.".encode_utf16().collect();
            units.push(unit);
            allocate_string(Text::from_units(units))
        };
        let register = |unit| {
            let name = method(unit);
            with_roots(&[name], || {
                assert_eq!(dartforge_native_Developer_lookupExtension(name), 0);
                let handler = HEAP.with(|h| {
                    let mut heap = h.borrow_mut();
                    let capture = heap.allocate_str("captured");
                    heap.new_closure(123, (capture, true), 0, 0)
                });
                assert_eq!(
                    dartforge_native_Developer_registerExtension(name, handler),
                    0
                );
                handler
            })
        };
        let first = register(0xd800);
        let second = register(0xfffd);
        HEAP.with(|h| h.borrow_mut().collect());
        for (unit, expected) in [(0xd800, first), (0xfffd, second)] {
            let name = method(unit);
            let handler = dartforge_native_Developer_lookupExtension(name);
            assert_eq!(handler, expected);
            HEAP.with(|h| {
                let heap = h.borrow();
                let closure = heap.closure(handler).unwrap();
                assert_eq!(heap.text(closure.context.0).unwrap(), "captured");
            });
        }
    }

    #[test]
    fn extension_registrations_are_isolate_local() {
        let register = || {
            let name = allocate_str("ext.local");
            assert_eq!(dartforge_native_Developer_lookupExtension(name), 0);
            with_roots(&[name], || {
                let handler = dartforge_tearoff(42);
                dartforge_native_Developer_registerExtension(name, handler);
                assert_eq!(dartforge_native_Developer_lookupExtension(name), handler);
            });
        };
        register();
        std::thread::spawn(register).join().unwrap();
        let name = allocate_str("ext.local");
        assert_ne!(dartforge_native_Developer_lookupExtension(name), 0);
    }

    #[test]
    fn trace_clock_uses_stopwatch_ticks_in_microseconds() {
        let first = dartforge_native_Timeline_getTraceClock();
        assert!(first > 0);
        assert_eq!(dartforge_native_Stopwatch_frequency(), 1_000_000_000);
        let ticks = dartforge_native_Stopwatch_now();
        assert!(first <= ticks / 1000);
        assert!(ticks / 1000 <= dartforge_native_Timeline_getTraceClock());
    }

    #[test]
    fn timeline_ids_advance_even_when_recording_is_disabled() {
        assert_eq!(dartforge_native_Timeline_isDartStreamEnabled(), 0);
        let first = dartforge_native_Timeline_getNextTaskId();
        assert_ne!(first, 0);
        assert_eq!(dartforge_native_Timeline_getNextTaskId(), first + 1);
    }

    #[test]
    fn development_service_metadata_uses_the_control_port() {
        assert_eq!(dartforge_native_Developer_getServiceMajorVersion(), 4);
        assert_eq!(dartforge_native_Developer_getServiceMinorVersion(), 16);
        let port = HEAP.with(|h| h.borrow_mut().new_object(100, &[(2345, false)]));
        let id = dartforge_native_Developer_getIsolateIdFromSendPort(port);
        with_string(id, |s| assert_eq!(s, "isolates/2345"));
    }
}
