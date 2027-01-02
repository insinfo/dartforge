// Native runtime: isolates (`Isolate.spawn`, `Isolate.exit`, the control port) —
// what the VM does in `runtime/vm/isolate.cc` and `runtime/lib/isolate.cc`.
//
// An isolate is a thread with its own heap, its own globals area and its own
// event loop: all runtime state is per thread. Generated code hands over at
// entry the preparation of an isolate (`df.prepare_isolate`: the library
// registrations, the RTI and the embedder) and the function that calls a
// closure; `Isolate.spawn` copies the entry and the message into graphs
// (`ports.rs`), creates the thread, and on it prepares the isolate, sends the
// ready message (`[control port, [pause, termination]]`) and runs the entry as
// the first message (`_startIsolate`). Canonical constants and top-level
// tear-offs cross by identity (the destination receives its own), as in the VM's
// isolate group.
//
// The control port receives the VM's OOB messages (`pause`, `resume`, `ping`,
// `kill`, exit and error listeners, fatal errors), which the event loop serves
// between one event and the next, before the ordinary ones. When it ends, the
// isolate notifies the exit listeners and closes its ports. An unhandled error
// goes to the error listeners (`[error, trace]`); without a listener and with
// fatal errors, it is written as in the VM (`Unhandled exception:`) and the
// isolate ends — the process does not: it ends with the main isolate. The VM asks
// for the texts of such an error twice, and so does the runtime: for the listeners,
// and to write them.
//
// `Isolate.exit` and `kill` unwind the isolate (the VM's `UnwindError`): the
// pending exception cannot be caught (`exceptions.rs`). Control is served between
// events and also at the safepoint of each loop iteration
// ([`dartforge_safepoint`]) and at the entry of each function that calls another (the
// stack check, as in the VM: [`dartforge_stack_overflow`]): an immediate
// `kill` or `ping` reach an isolate stuck in a loop or a recursion without events; those
// with `beforeNextEvent` wait for the current event to finish
// ([`ends_before_next_event`]).

/// `Isolate.immediate` (the priority of `kill` and `ping`).
const IMMEDIATE_PRIORITY: i64 = 0;

/// `IsolateMessageHandler` (`isolate_patch.dart`, `_PAUSE`…).
const OOB_PAUSE: i64 = 1;
const OOB_RESUME: i64 = 2;
const OOB_PING: i64 = 3;
const OOB_KILL: i64 = 4;
const OOB_LISTEN_EXIT: i64 = 5;
const OOB_UNLISTEN_EXIT: i64 = 6;
const OOB_LISTEN_ERROR: i64 = 7;
const OOB_UNLISTEN_ERROR: i64 = 8;
const OOB_ERRORS_FATAL: i64 = 9;

/// The stack of each isolate thread (a reservation; the system only uses what is
/// touched).
const ISOLATE_STACK: usize = 64 * 1024 * 1024;

/// A spawn keeps one registration snapshot through worker startup. Loading the
/// two addresses separately could mix programs during concurrent registration.
#[derive(Clone, Copy)]
struct IsolateEntrypoints {
    prepare: extern "C" fn(),
    call: extern "C" fn(i64) -> i64,
}

static ISOLATE_ENTRYPOINTS: std::sync::Mutex<Option<IsolateEntrypoints>> =
    std::sync::Mutex::new(None);

fn isolate_entrypoints() -> Option<IsolateEntrypoints> {
    *ISOLATE_ENTRYPOINTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// `dartforge_register_isolates(prepare, call)`: the program entry hands over the
/// isolate preparation and the closure call.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_register_isolates(
    prepare: extern "C" fn(),
    call: Option<extern "C" fn(i64) -> i64>,
) {
    // Without a closure-call capability no preparation pointer is retained.
    // Executable registrations must remain mapped while a worker uses its copy.
    *ISOLATE_ENTRYPOINTS
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = call.map(|call| IsolateEntrypoints { prepare, call });
}

/// Who hears the end or the errors of an isolate: the port of each one and the response
/// it asked for. As in the VM (`Isolate::AddExitListener`, `AddErrorListener`), one that
/// leaves frees its place, the next to come takes the first free one, and they are told
/// in the order of their places.
struct Listeners<T>(Vec<Option<(i64, T)>>);

impl<T> Default for Listeners<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> Listeners<T> {
    /// One that is already there stays in its place, with the new response.
    fn add(&mut self, port: i64, response: T) {
        let mut place = self.0.len();
        for (i, l) in self.0.iter().enumerate() {
            match l {
                Some((p, _)) if *p == port => {
                    place = i;
                    break;
                }
                None => place = place.min(i),
                _ => {}
            }
        }
        if place == self.0.len() {
            self.0.push(None);
        }
        self.0[place] = Some((port, response));
    }

    /// The free places at the end go away: one that comes would take them in order anyway,
    /// and an empty list stays so for who looks.
    fn remove(&mut self, port: i64) {
        if let Some(l) = self
            .0
            .iter_mut()
            .find(|l| l.as_ref().is_some_and(|(p, _)| *p == port))
        {
            *l = None;
            while matches!(self.0.last(), Some(None)) {
                self.0.pop();
            }
        }
    }

    fn ports(&self) -> Vec<i64> {
        self.0.iter().flatten().map(|(port, _)| *port).collect()
    }
}

/// The control state of an isolate.
struct IsolateState {
    control: i64,
    pause: i64,
    termination: i64,
    errors_fatal: bool,
    /// The resume capabilities of the requested pauses (paused if there are any).
    pauses: Vec<i64>,
    exit_listeners: Listeners<Graph>,
    error_listeners: Listeners<()>,
    /// A `kill` was accepted: the isolate ends on its next return to the loop.
    shut_down: bool,
    /// The accepted `kill` is immediate (`Isolate.immediate`): a loop's safepoint
    /// unwinds the isolate without waiting for the event loop (J01).
    shut_down_now: bool,
    /// The `ping` and `kill` messages that wait for the current event to finish.
    before_next_event: std::collections::VecDeque<Graph>,
}

thread_local! {
    static ISOLATE: RefCell<Option<IsolateState>> = const { RefCell::new(None) };
}

/// Control port → debug name (`Isolate.debugName`), of all live isolates.
fn isolate_names() -> std::sync::MutexGuard<'static, crate::hash::HashMap<i64, String>> {
    static N: std::sync::OnceLock<std::sync::Mutex<crate::hash::HashMap<i64, String>>> =
        std::sync::OnceLock::new();
    N.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// The state of this isolate, created the first time (the main one is born this
/// way: fatal errors, no pause, no listeners).
fn with_state<R>(f: impl FnOnce(&mut IsolateState) -> R) -> R {
    ISOLATE.with(|i| {
        let mut i = i.borrow_mut();
        let e = i.get_or_insert_with(|| {
            let control = open_control_port();
            isolate_names().insert(control, "main".to_string());
            IsolateState {
                control,
                pause: dartforge_native_DartForge_capability_new(),
                termination: dartforge_native_DartForge_capability_new(),
                errors_fatal: true,
                pauses: Vec::new(),
                exit_listeners: Listeners::default(),
                error_listeners: Listeners::default(),
                shut_down: false,
                shut_down_now: false,
                before_next_event: std::collections::VecDeque::new(),
            }
        });
        f(e)
    })
}

/// Whether the isolate is paused (the loop only serves the control port).
fn paused_isolate() -> bool {
    // A WebAssembly module has a single isolate and no ports (`dart:isolate`
    // throws `UnsupportedError`, as in dart2wasm): nothing to serve.
    if cfg!(target_arch = "wasm32") {
        return false;
    }
    ISOLATE.with(|i| i.borrow().as_ref().is_some_and(|e| !e.pauses.is_empty()))
}

/// The integer of a Dart value (an unboxed scalar, or a `Ref` to an `int`).
fn int_from(v: crate::heap::Value) -> Option<i64> {
    match v {
        crate::heap::Value::Int(i) => Some(i),
        crate::heap::Value::Ref(r) => HEAP.with(|h| h.borrow().int_of(r)),
        _ => None,
    }
}

/// The `_id` of a `_SendPort` or `_Capability` (the first field: raw, or a `Ref`
/// to an `int`).
fn object_id(h: i64) -> Option<i64> {
    if !crate::layout::is_object(h) {
        return None;
    }
    let (bits, is_ref_kind) = HEAP.with(|heap| heap.borrow().object(h).and_then(|o| o.first()))?;
    if is_ref_kind {
        int_from(crate::heap::Value::Ref(bits))
    } else {
        Some(bits)
    }
}

/// Calls function `name` of the `dart:isolate` overlay.
fn isolate_helper(name: &str) -> usize {
    helper(name)
        .unwrap_or_else(|| panic!("compiler bug: dart:isolate without a registered `{name}`"))
}

/// Copies `value` to another isolate; `None` if it is not sendable (with the
/// description in `DartForge_port_refusal`).
fn copy_to_other_isolate(value: i64) -> Option<Graph> {
    sendable(copy_to_graph(value, Carry::Copy))
}

/// The graph, or the error of a message that is not sendable.
fn sendable(graph: Result<Graph, IllegalMessage>) -> Option<Graph> {
    match graph {
        Ok(g) => Some(g),
        Err(IllegalMessage { text: d, .. }) => {
            throw_argument_error(&format!("Illegal argument in isolate message: {d}"));
            None
        }
    }
}

// ---------------------------------------------------------------------------
// The control port.

/// Serves the pending control messages; those for the end of the event wait for it.
fn serve_control() {
    // A WebAssembly module has a single isolate and no ports (`dart:isolate`
    // throws `UnsupportedError`, as in dart2wasm): nothing to serve.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    while let Some(g) = next_control() {
        if waits_for_the_event(&g) {
            with_state(|e| e.before_next_event.push_back(g));
        } else {
            handle_control_message(g);
        }
    }
}

/// A `ping` or `kill` (`[0, type, …, priority]`) that is not immediate: it is served
/// when control is back in the event loop, in the order of arrival.
fn waits_for_the_event(msg: &Graph) -> bool {
    let items = msg.control_items();
    let int = |i: usize| items.get(i).and_then(|v| msg.int_at(v));
    matches!(int(1), Some(OOB_PING | OOB_KILL)) && int(3).is_some_and(|p| p != IMMEDIATE_PRIORITY)
}

/// The event loop is between two events: serves the messages that waited for it, up
/// to a `kill`. Returns whether the isolate must end.
fn ends_before_next_event() -> bool {
    // A WebAssembly module has a single isolate, which nobody kills.
    if cfg!(target_arch = "wasm32") {
        return false;
    }
    loop {
        let message = ISOLATE.with(|i| match i.borrow_mut().as_mut() {
            Some(e) if e.shut_down => Err(true),
            Some(e) => e.before_next_event.pop_front().ok_or(false),
            None => Err(false),
        });
        match message {
            Ok(g) => handle_control_message(g),
            Err(ended) => return ended,
        }
    }
}

/// Whether some message waits for the current event to finish.
fn waits_before_next_event() -> bool {
    ISOLATE.with(|i| {
        i.borrow()
            .as_ref()
            .is_some_and(|e| !e.before_next_event.is_empty())
    })
}

#[cfg(test)]
mod tests_control_owner {
    use super::*;

    /// The message of `graph` in this isolate's heap, as the argument of a native.
    fn with_control_message<R>(graph: &Graph, handle_it: impl FnOnce(i64) -> R) -> R {
        let msg = materialize(graph);
        let frame = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let frame = h.push_owning_frame(1);
            h.set_root(frame, 0, msg);
            frame
        });
        let result = handle_it(msg);
        HEAP.with(|h| h.borrow_mut().pop_frame(frame));
        result
    }

    fn send_kill(cap: Option<i64>, priority: i64) {
        let cap = cap.map_or(Portable::Null, |id| Portable::FromRuntime {
            cid: crate::layout::cid::CAPABILITY,
            id,
        });
        let kill = Portable::List(vec![
            Portable::Int(0),
            Portable::Int(OOB_KILL),
            cap,
            Portable::Int(priority),
        ]);
        let id = with_state(|e| e.control);
        let port = materialize(
            &Portable::FromRuntime {
                cid: crate::layout::cid::SEND_PORT,
                id,
            }
            .to_graph(),
        );
        with_roots(&[port], || {
            with_control_message(&kill.to_graph(), |msg| {
                dartforge_native_Isolate_sendOOB(port, msg)
            });
        });
    }

    thread_local! {
        static FINALIZED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    extern "C" fn finalize_and_stop(_action: i64) -> i64 {
        assert!(
            !waits_before_next_event(),
            "the requests of the event before come first"
        );
        FINALIZED.with(|f| f.set(f.get() + 1));
        with_state(|e| e.shut_down = true);
        0
    }

    #[test]
    fn requests_that_waited_for_the_event_come_before_the_ready_finalizations() {
        // The finalizations that ran after `request` waited for the end of an event.
        let finalized_after = |request: fn()| {
            std::thread::spawn(move || {
                request();
                assert!(waits_before_next_event());
                // Ready by hand: a collection would choose its own moment.
                HEAP.with(|h| {
                    let mut h = h.borrow_mut();
                    let action = h.new_closure(123, (0, false), 0, 0);
                    h.add_ready_finalization(action);
                });
                dartforge_event_loop(finalize_and_stop);
                assert!(!waits_before_next_event());
                assert_eq!(dartforge_exception_pending(), 0);
                shut_down_isolate();
                FINALIZED.with(|f| f.get())
            })
            .join()
            .unwrap()
        };
        assert_eq!(
            finalized_after(|| {
                // The answer goes to a port that nobody opened.
                let to = Portable::FromRuntime {
                    cid: crate::layout::cid::SEND_PORT,
                    id: i64::MAX,
                };
                let ping = vec![
                    Portable::Int(0),
                    Portable::Int(OOB_PING),
                    to,
                    Portable::Int(1),
                    Portable::Null,
                ];
                post_control(with_state(|e| e.control), Portable::List(ping).to_graph());
                serve_control();
            }),
            1
        );
        // The isolate ends at the `kill`, with the finalization still in the queue.
        assert_eq!(
            finalized_after(|| send_kill(Some(with_state(|e| e.termination)), 1)),
            0
        );
    }

    #[test]
    fn self_kill_checks_capability_and_priority_before_returning() {
        std::thread::spawn(|| {
            let cap = with_state(|e| e.termination);
            send_kill(None, IMMEDIATE_PRIORITY);
            send_kill(Some(cap + 1), IMMEDIATE_PRIORITY);
            serve_control();
            assert!(!ends_before_next_event());
            assert_eq!(dartforge_exception_pending(), 0);
            // Before the next event: the code after the call still runs.
            send_kill(Some(cap), 1);
            serve_control();
            assert!(waits_before_next_event());
            assert!(!with_state(|e| e.shut_down));
            assert!(ends_before_next_event());
            assert_eq!(dartforge_exception_pending(), 0);
            send_kill(Some(cap), IMMEDIATE_PRIORITY);
            assert_eq!(dartforge_exception_pending(), 1);
            assert_eq!(dartforge_exception_catchable(), 0);
            shut_down_isolate();
        })
        .join()
        .unwrap();
    }

    #[test]
    fn a_ping_at_the_entry_of_a_function_makes_no_object() {
        std::thread::spawn(|| {
            dartforge_context();
            let (send, receive) = std::sync::mpsc::channel();
            let to = open_native_port(std::sync::Arc::new(move |_, g| {
                send.send((g.nodes.len(), g.to_portable())).unwrap();
            }));
            let to = Portable::FromRuntime {
                cid: crate::layout::cid::SEND_PORT,
                id: to,
            };
            let list = Portable::List(vec![
                Portable::Str("answer".into()),
                Portable::Int(i64::MAX),
            ]);
            let allocations = || HEAP.with(|h| h.borrow().stats().allocations);
            // The answer, and how many objects it is.
            for (answer, objects) in [(list, 3), (Portable::Int(1), 0), (Portable::Null, 0)] {
                let ping = vec![
                    Portable::Int(0),
                    Portable::Int(OOB_PING),
                    to.clone(),
                    Portable::Int(IMMEDIATE_PRIORITY),
                    answer.clone(),
                ];
                let fixed = Portable::List(ping).to_graph();
                // The same message as a list that grows.
                let mut growable = fixed.clone();
                let fields = vec![(GValue::Word(5), false), (fixed.root, true)];
                growable.root = GValue::No(growable.nodes.len());
                growable.nodes.push((
                    GNode::Instance {
                        cid: crate::layout::cid::GROWABLE_LIST,
                        fields,
                    },
                    0,
                ));
                for message in [fixed, growable] {
                    post_control(with_state(|e| e.control), message);
                    let before = allocations();
                    assert_eq!(dartforge_stack_overflow(), 0);
                    assert_eq!(allocations(), before);
                    let (nodes, got) = receive.try_recv().unwrap();
                    assert_eq!(
                        (nodes, format!("{got:?}")),
                        (objects, format!("{answer:?}"))
                    );
                }
            }
            shut_down_isolate();
        })
        .join()
        .unwrap();
    }

    #[test]
    fn a_kill_from_another_thread_unwinds_at_the_entry_of_a_function() {
        std::thread::spawn(|| {
            dartforge_context();
            let (control, cap) = with_state(|e| (e.control, e.termination));
            let kill = |cap: i64| {
                let cap = Portable::FromRuntime {
                    cid: crate::layout::cid::CAPABILITY,
                    id: cap,
                };
                Portable::List(vec![
                    Portable::Int(0),
                    Portable::Int(OOB_KILL),
                    cap,
                    Portable::Int(IMMEDIATE_PRIORITY),
                ])
            };
            // Served and refused: the function goes on.
            std::thread::spawn(move || post_control(control, kill(cap + 1).to_graph()))
                .join()
                .unwrap();
            assert_eq!(dartforge_stack_overflow(), 0);
            std::thread::spawn(move || post_control(control, kill(cap).to_graph()))
                .join()
                .unwrap();
            assert_eq!(dartforge_stack_overflow(), 1);
            assert_eq!(
                (
                    dartforge_exception_pending(),
                    dartforge_exception_catchable()
                ),
                (1, 0)
            );
            shut_down_isolate();
        })
        .join()
        .unwrap();
    }

    #[test]
    fn unhandled_number_and_its_trace_are_rooted_before_any_allocation() {
        for arc in [false, true] {
            // Stress: a collection before each allocation.
            let previous = HEAP.with(|h| h.replace(Heap::new(true)));
            if arc {
                HEAP.with(|h| h.borrow_mut().enable_arc());
            }
            for (bits, tag) in [(1.5_f64.to_bits() as i64, 4), (i64::MAX, 1)] {
                dartforge_exception_throw(bits, tag);
                with_unhandled_error(|error, trace, _| {
                    HEAP.with(|h| {
                        let mut h = h.borrow_mut();
                        h.collect();
                        assert!(h.is_live_object(error));
                        assert!(h.is_live_object(trace));
                    })
                });
            }
            HEAP.with(|h| {
                h.replace(previous);
            });
        }
    }

    #[test]
    fn entry_with_exception_releases_argument_and_keeps_pending_owner() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        HEAP.with(|h| h.borrow_mut().enable_arc());
        let input = Portable::Str("input error".into()).to_graph();
        let message = Portable::Str("discarded argument".into()).to_graph();
        let (input, message) = with_isolate_entry(&input, &message, |input, message, _| {
            dartforge_exception_throw(input, 3);
            (input, message)
        })
        .expect("nothing of the program runs");
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(h.is_live_object(input));
            assert!(!h.is_live_object(message));
        });
        assert_eq!(dartforge_exception_peek_ref(), input);
        dartforge_exception_clear();
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(!h.is_live_object(input));
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    #[test]
    fn isolate_entry_preserves_values_and_releases_owners_on_return() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        HEAP.with(|h| h.borrow_mut().enable_arc());
        let input = Portable::Str("input".into()).to_graph();
        let message = Portable::Str("argumento".into()).to_graph();
        let (input, message, ready_flag) =
            with_isolate_entry(&input, &message, |input, message, frame| {
                let ready_flag = HEAP.with(|h| {
                    let mut h = h.borrow_mut();
                    h.collect();
                    assert_eq!(h.text(input).unwrap().to_dart_string(), "input");
                    assert_eq!(h.text(message).unwrap().to_dart_string(), "argumento");
                    let ready_flag = h.allocate_str("pronto");
                    h.set_root(frame, 2, ready_flag);
                    h.collect();
                    assert_eq!(h.text(ready_flag).unwrap().to_dart_string(), "pronto");
                    ready_flag
                });
                (input, message, ready_flag)
            })
            .expect("nothing of the program runs");
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            for value in [input, message, ready_flag] {
                assert!(!h.is_live_object(value));
            }
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    #[test]
    fn error_and_trace_survive_clear_until_report_ends() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let error = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            h.allocate_str("protected error")
        });
        dartforge_exception_throw(error, 3);
        let trace = with_unhandled_error(|captured_value, trace, frame| {
            assert_eq!(captured_value, error);
            assert_eq!(dartforge_exception_pending(), 0);
            HEAP.with(|h| {
                let mut h = h.borrow_mut();
                h.collect();
                assert_eq!(h.text(error).unwrap().to_dart_string(), "protected error");
                assert!(h.is_live_object(trace));
                // The diagnostic may repeat the error: it is another owner occurrence.
                h.set_root(frame, 2, error);
                h.collect();
                assert!(h.is_live_object(error));
            });
            trace
        });
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(!h.is_live_object(error));
            assert!(!h.is_live_object(trace));
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    #[test]
    fn portable_copy_survives_in_queue_and_active_owner_ends_at_return() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let (frame, text) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            let frame = h.push_owning_frame(1);
            let text = h.allocate_str("portable control");
            h.set_root(frame, 0, text);
            (frame, text)
        });
        let port = open_control_port();
        let graph = copy_to_other_isolate(text).unwrap();
        graph.visit_values(|v| assert!(!matches!(v, GValue::Same(_))));
        post_control(port, graph);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.pop_frame(frame);
            h.collect();
            assert!(!h.is_live_object(text));
        });
        let graph = next_control().unwrap();
        let received = with_control_message(&graph, |msg| {
            HEAP.with(|h| {
                let mut h = h.borrow_mut();
                h.collect();
                assert_eq!(h.text(msg).unwrap().to_dart_string(), "portable control");
            });
            msg
        });
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(!h.is_live_object(received));
        });
        close_isolate_ports();
        HEAP.with(|h| {
            h.replace(previous);
        });
    }
}

/// `IsolateMessageHandler::HandleLibMessage`: `[0, type, …]`. The message is read where
/// it is, and its answer goes on as the copy that it already is: no object is made here
/// and no Dart code runs ([`serve_request_at_entry`]).
fn handle_control_message(msg: Graph) {
    let items = msg.control_items();
    let Some(ty) = items.get(1).and_then(|v| msg.int_at(v)) else {
        return;
    };
    let id = |i: usize| items.get(i).and_then(|v| msg.id_at(v));
    let value = |i: usize| items.get(i).copied().unwrap_or(GValue::Word(0));
    match ty {
        OOB_PAUSE | OOB_RESUME => {
            let (Some(cap), Some(resume)) = (id(2), id(3)) else {
                return;
            };
            with_state(|e| {
                if cap != e.pause {
                    return;
                }
                if ty == OOB_PAUSE {
                    e.pauses.push(resume);
                } else if let Some(k) = e.pauses.iter().position(|&r| r == resume) {
                    e.pauses.remove(k);
                }
            });
        }
        OOB_PING => {
            let (Some(port), response) = (id(2), value(4)) else {
                return;
            };
            post(port, msg.part(response));
        }
        OOB_KILL => {
            let Some(cap) = id(2) else { return };
            let immediate = items.get(3).and_then(|v| msg.int_at(v)) == Some(IMMEDIATE_PRIORITY);
            with_state(|e| {
                if cap == e.termination {
                    e.shut_down = true;
                    e.shut_down_now |= immediate;
                }
            });
        }
        OOB_LISTEN_EXIT => {
            let (Some(port), response) = (id(2), value(3)) else {
                return;
            };
            let response = msg.part(response);
            with_state(|e| e.exit_listeners.add(port, response));
        }
        OOB_UNLISTEN_EXIT => {
            let Some(port) = id(2) else { return };
            with_state(|e| e.exit_listeners.remove(port));
        }
        OOB_LISTEN_ERROR => {
            let Some(port) = id(2) else { return };
            with_state(|e| e.error_listeners.add(port, ()));
        }
        OOB_UNLISTEN_ERROR => {
            let Some(port) = id(2) else { return };
            with_state(|e| e.error_listeners.remove(port));
        }
        OOB_ERRORS_FATAL => {
            let Some(cap) = id(2) else { return };
            let fatal = items.get(3).is_some_and(|v| msg.is_true_at(v));
            with_state(|e| {
                if cap == e.termination {
                    e.errors_fatal = fatal;
                }
            });
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Unhandled errors and the end of the isolate.

/// What the `toString()` of an object gave.
enum Conversion {
    Text(String),
    /// It threw.
    Failed,
    /// It ended the isolate (`Isolate.exit`, an immediate `kill`).
    Unwound,
}

/// Whether `trace` is one that the runtime made.
fn is_runtime_trace(trace: i64) -> bool {
    HEAP.with(|h| i64::from(h.borrow().class(trace))) == stack_trace_class_id()
}

/// The `toString()` of `object`, that of the program if it has one. The caller roots the
/// object, and nothing is pending: a `catch` in there must not find the trace of the error
/// that is being told. Nothing is pending after it either, unless it ended the isolate.
fn converted(object: i64) -> Conversion {
    use crate::layout::cid;
    if is_runtime_trace(object) {
        return Conversion::Text(trace_text(object).unwrap_or_default());
    }
    // The text of a value of the runtime takes no code, which the program may not have.
    let class = HEAP.with(|h| h.borrow().class(object));
    let value = matches!(
        class,
        cid::SMI
            | cid::MINT
            | cid::DOUBLE
            | cid::BOOL
            | cid::ONE_BYTE_STRING
            | cid::TWO_BYTE_STRING
    );
    if value {
        return Conversion::Text(HEAP.with(|h| vm_object_text(&h.borrow(), object)));
    }
    let Some(to_string) = TO_STRING.with(|p| p.get()) else {
        // Without the SDK from source, the description of the runtime.
        return Conversion::Text(HEAP.with(|h| describe_handle(&h.borrow(), object)));
    };
    let text = dart_r1(to_string as usize, object);
    if unwinding_now() {
        return Conversion::Unwound;
    }
    let text = match dartforge_exception_pending() {
        0 => HEAP.with(|h| h.borrow().text(text).map(|t| t.to_dart_string())),
        _ => None,
    };
    dartforge_exception_clear();
    text.map_or(Conversion::Failed, Conversion::Text)
}

/// `text` as the VM hands it over, a C string: what follows a NUL is lost.
fn c_text(mut text: String) -> String {
    if let Some(end) = text.find('\0') {
        text.truncate(end);
    }
    text
}

/// What the error listeners hear of an error and then of its trace. `None`: a
/// `toString()` ended the isolate.
fn heard_texts(error: i64, trace: i64) -> Option<[String; 2]> {
    let described = |object: i64| HEAP.with(|h| vm_object_text(&h.borrow(), object));
    let heard = |object: i64| match converted(object) {
        Conversion::Text(text) => Some(text),
        Conversion::Failed => Some(described(object)),
        Conversion::Unwound => None,
    };
    let text = heard(error)?;
    // The VM of Dart 3.6 tells only the class of a trace that it did not make.
    let trace = if library_since(3, 13) || is_runtime_trace(trace) {
        heard(trace)?
    } else {
        described(trace)
    };
    Some([text, trace])
}

/// `IsolateMessageHandler::ProcessUnhandledException`: the pending exception goes to the
/// error listeners, as `[error, trace]`. Who they are and whether an error is fatal is
/// asked after the two texts, whose code may change both. Returns whether the isolate goes
/// on. A fatal error that nobody heard stays pending, for whoever started the loop.
fn report_unhandled_error() -> bool {
    let traced = dartforge_exception_peek_trace() != 0;
    with_unhandled_error(|error, trace, _| {
        let Some(texts) = heard_texts(error, trace) else {
            return false;
        };
        // A program that does not use its isolate has no state of it.
        let (fatal, listeners) = ISOLATE.with(|i| match i.borrow().as_ref() {
            Some(e) => (e.errors_fatal, e.error_listeners.ports()),
            None => (true, Vec::new()),
        });
        if !listeners.is_empty() {
            let texts = texts.map(|text| Portable::Str(c_text(text)));
            notify_error_listeners(&listeners, Portable::List(texts.into()).to_graph());
        } else if fatal {
            CURRENT_STACK_TRACE.with(|slot| *slot.borrow_mut() = traced.then_some(trace));
            HEAP.with(|h| {
                let mut h = h.borrow_mut();
                h.set_runtime_root(0, error);
                h.set_runtime_root(1, if traced { trace } else { 0 });
            });
            set_exception(Some(crate::heap::Value::Ref(error)));
            TOLD.with(|told| told.set(true));
        }
        !fatal
    })
}

/// Writes the pending exception, which ends the isolate (`UnhandledException::
/// ToErrorCString`). As in the VM, its texts are asked for again.
fn write_unhandled_error() {
    use std::io::Write;
    let traced = dartforge_exception_peek_trace() != 0;
    let text = |object: i64, what: &str| match converted(object) {
        Conversion::Text(text) => c_text(text),
        conversion => {
            if matches!(conversion, Conversion::Unwound) {
                // The isolate is over already, and the other text is still to be made.
                UNWINDING.with(|d| d.set(false));
                ISOLATE.with(|i| {
                    if let Some(e) = i.borrow_mut().as_mut() {
                        e.shut_down_now = false;
                    }
                });
                dartforge_exception_clear();
            }
            format!("<Received error while converting {what} to string>")
        }
    };
    let message = with_unhandled_error(|error, trace, _| {
        let error = text(error, "exception");
        let mut message = format!("Unhandled exception:\n{error}\n");
        if traced {
            message.push_str(&text(trace, "stack trace"));
            if !message.ends_with('\n') {
                message.push('\n');
            }
        }
        message
    });
    let _ = crate::console::stderr().write_all(message.as_bytes());
}

/// Writes what ended the main isolate before its last event, if something did: an error
/// that nobody heard, a `kill` or `Isolate.exit`.
fn write_early_end() -> bool {
    use std::io::Write;
    // A program without an event loop did not tell its error to anyone yet.
    if dartforge_exception_pending() != 0 && !TOLD.with(|told| told.get()) {
        goes_on_after_error();
    }
    if dartforge_exception_pending() != 0 && !unwinding_now() {
        in_native_scope_if_arc(write_unhandled_error);
        return true;
    }
    let killed = ISOLATE.with(|i| i.borrow().as_ref().is_some_and(|e| e.shut_down));
    if !killed && !unwinding_now() {
        return false;
    }
    let what = if killed { "kill" } else { "exit" };
    let _ = writeln!(
        crate::console::stderr(),
        "isolate terminated by Isolate.{what}"
    );
    true
}

/// Copies the owners before clearing the pending exception and keeps the
/// diagnostic in slot 2. Handling may allocate or return early; all slots leave on
/// return.
fn with_unhandled_error<R>(handle_it: impl FnOnce(i64, i64, i64) -> R) -> R {
    let error = dartforge_exception_peek_ref();
    // The box of a thrown number has no root in the pending state, and the
    // stack trace allocates.
    let frame = HEAP.with(|h| {
        let mut h = h.borrow_mut();
        let frame = h.push_owning_frame(3);
        h.set_root(frame, 0, error);
        frame
    });
    let trace = dartforge_stack_trace_get();
    HEAP.with(|h| h.borrow_mut().set_root(frame, 1, trace));
    dartforge_exception_clear();
    let result = handle_it(error, trace, frame);
    HEAP.with(|h| h.borrow_mut().pop_frame(frame));
    result
}

fn notify_error_listeners(listeners: &[i64], report: Graph) {
    let Some((last, others)) = listeners.split_last() else {
        return;
    };
    for port in others {
        post(*port, report.clone());
    }
    post(*last, report);
}

/// The end of an isolate: the exit listeners receive their response and the ports
/// close.
fn shut_down_isolate() {
    let (control, listeners) = with_state(|e| (e.control, std::mem::take(&mut e.exit_listeners)));
    isolate_names().remove(&control);
    shutdown_isolate_finalizers();
    retire_isolate_callbacks();
    remove_live_isolate();
    close_isolate_ports();
    // Exit observers must not receive a callback pointer before its owner's
    // roots have been retired and its late-call tombstone is published.
    for (port, response) in listeners.0.into_iter().flatten() {
        post(port, response);
    }
}

/// Whether the microtasks run right after an event that threw, as in the VM of
/// Dart 3.14 (`IsolateMessageHandler::HandleMessage`): in that of 3.6 they wait for
/// the next event that ends well.
#[cfg(not(target_arch = "wasm32"))]
fn drains_after_error() -> bool {
    library_since(3, 14)
}

/// The WebAssembly target only compiles the libraries of Dart 3.6.
#[cfg(target_arch = "wasm32")]
fn drains_after_error() -> bool {
    false
}

/// Whether the event loop goes on after an event that threw: the error is told here. What
/// stays pending is for whoever started the loop: a fatal error that nobody heard, and the
/// unwinding.
#[cold]
fn goes_on_after_error() -> bool {
    // A WebAssembly module has a single isolate, whose errors nobody listens to.
    if cfg!(target_arch = "wasm32") || unwinding_now() {
        return false;
    }
    in_native_scope_if_arc(report_unhandled_error)
}

/// The safepoint of a loop iteration (J01), which generated code calls when the
/// control port has a message (`Context::interrupt`): serves control (ping, pause,
/// listeners, `kill`) and, with an immediate `kill`, unwinds the isolate — the
/// uncatchable pending exception goes up to the event loop, and no `catch` or
/// `finally` on the way runs. The publication of a JIT reload is not served here: it
/// needs a stack without Dart frames.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_safepoint() {
    if unwinding_now() {
        return;
    }
    serve_control();
    if ISOLATE.with(|i| i.borrow().as_ref().is_some_and(|e| e.shut_down_now)) {
        begin_unwind();
    }
}

/// The interrupt request without the context in generated code (the slow path of
/// [`dartforge_safepoint`]; the emitter reads the byte directly).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_pending_interrupt() -> u8 {
    crate::heap::CONTEXT.with(|c| c.interrupt.load(std::sync::atomic::Ordering::Acquire))
}

// ---------------------------------------------------------------------------
// `Isolate.spawn`.

/// What the new thread receives from the isolate that created it.
struct IsolateRequest {
    entrypoints: IsolateEntrypoints,
    to_string: Option<extern "C" fn(i64) -> i64>,
    ready_flag: i64,
    input: Graph,
    message: Graph,
    paused: bool,
    errors_fatal: bool,
    exit_listener: Option<i64>,
    error_listener: Option<i64>,
    name: String,
}

/// Materializes the entry and the argument keeping owners until the call returns.
/// The third slot belongs to the ready message produced by the handling.
///
/// # Errors
/// What did not arrive, in the words of the VM: a `hashCode` of the program that a hash table
/// of the message asked for threw, and its error is pending.
fn with_isolate_entry<R>(
    input: &Graph,
    message: &Graph,
    handle_it: impl FnOnce(i64, i64, i64) -> R,
) -> Result<R, &'static str> {
    let frame = HEAP.with(|h| h.borrow_mut().push_owning_frame(3));
    let mut values = [0; 2];
    for (slot, graph) in [input, message].into_iter().enumerate() {
        values[slot] = materialize(graph);
        HEAP.with(|h| h.borrow_mut().set_root(frame, slot, values[slot]));
        if dartforge_exception_pending() != 0 {
            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
            return Err(["entrypoint", "arguments"][slot]);
        }
    }
    let result = handle_it(values[0], values[1], frame);
    HEAP.with(|h| h.borrow_mut().pop_frame(frame));
    Ok(result)
}

/// The life of an isolate created by `Isolate.spawn`, on its thread.
fn run_isolate(p: IsolateRequest) {
    let call = p.entrypoints.call;
    // Before the heap of this thread and the first generated code.
    register_live_isolate();
    // This thread's context, published before its first generated prologue
    // (`gc_roots::publish_in_tsd`: the production prologue reads the slot
    // without a null check; with exceptions by tables `dart_v0` already enters
    // generated code, `@df.port.v0`).
    dartforge_context();
    TO_STRING.with(|f| f.set(p.to_string));
    dart_v0(p.entrypoints.prepare as usize);
    let (control, pause, termination) = with_state(|e| {
        e.errors_fatal = p.errors_fatal;
        if p.paused {
            e.pauses.push(e.pause);
        }
        if let Some(port) = p.exit_listener {
            e.exit_listeners.add(port, Graph::null_val());
        }
        if let Some(port) = p.error_listener {
            e.error_listeners.add(port, ());
        }
        (e.control, e.pause, e.termination)
    });
    isolate_names().insert(control, p.name.clone());
    if dartforge_exception_pending() != 0 {
        goes_on_after_error();
        write_worker_error();
        shut_down_isolate();
        return;
    }
    // The isolate's entry and loop in a native scope (prepared ARC images): the
    // owners of the Dart ports called by the runtime.
    in_native_scope_if_arc(|| run_entry_and_loop(&p, call, control, pause, termination));
    shut_down_isolate();
}

fn run_entry_and_loop(
    p: &IsolateRequest,
    call: extern "C" fn(i64) -> i64,
    control: i64,
    pause: i64,
    termination: i64,
) {
    let entered = with_isolate_entry(&p.input, &p.message, |input, message, frame| {
        // SAFETY: registered by the `dart:isolate` overlay with the signatures
        // (`int`, `int`, `int`) → `List` and (`Function`, `Object?`) → `void`.
        let ready_flag = {
            let dart_target: usize = isolate_helper("_dartforgeReadyMessage");
            move |a0: i64, a1: i64, a2: i64| -> i64 { dart_r3(dart_target, a0, a1, a2) }
        };
        let start = {
            let dart_target: usize = isolate_helper("_dartforgeStartIsolate");
            move |a0: i64, a1: i64| dart_v2(dart_target, a0, a1)
        };
        let m = ready_flag(control, pause, termination);
        if dartforge_exception_pending() != 0 {
            return;
        }
        HEAP.with(|h| h.borrow_mut().set_root(frame, 2, m));
        if let Ok(g) = copy_to_graph(m, Carry::Copy) {
            post(p.ready_flag, g);
        }
        start(input, message);
    });
    if let Err(what) = entered {
        // Only the isolate that asked for this one hears of it: none was made.
        dartforge_exception_clear();
        with_state(|e| {
            e.exit_listeners = Listeners::default();
            e.error_listeners = Listeners::default();
        });
        let text = format!("Failed to deserialize the passed {what} to the new isolate.");
        post(p.ready_flag, Portable::Str(text).to_graph());
        return;
    }
    dartforge_event_loop(call);
    write_worker_error();
}

/// Writes the error that ended this isolate, which is not the main one. Nothing is said of
/// one that was unwound.
fn write_worker_error() {
    if dartforge_exception_pending() != 0 && !unwinding_now() {
        in_native_scope_if_arc(write_unhandled_error);
    }
}

/// `Isolate_spawnFunction(readyPort, uri, entryPoint, message, paused,
/// errorsAreFatal, onExit, onError, packageConfig, debugName)`.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn dartforge_native_Isolate_spawnFunction(
    ready_flag: i64,
    uri: i64,
    input: i64,
    message: i64,
    paused: u8,
    errors_fatal: u8,
    exit_listener: i64,
    error_listener: i64,
    _package_config: i64,
    name: i64,
) {
    let Some(ready_flag) = object_id(ready_flag) else {
        throw_argument_error("readyPort is not a SendPort");
        return;
    };
    let Some(entrypoints) = isolate_entrypoints() else {
        throw_internal_error("Isolate.spawn without the program entry registered");
        return;
    };
    let Some(g_input) = copy_to_other_isolate(input) else {
        return;
    };
    let Some(g_message) = copy_to_other_isolate(message) else {
        return;
    };
    let text = |h: i64| HEAP.with(|heap| heap.borrow().text(h).map(|t| t.to_dart_string()));
    let name = text(name).unwrap_or_else(|| format!("{}:spawn()", text(uri).unwrap_or_default()));
    let request = IsolateRequest {
        entrypoints,
        to_string: TO_STRING.with(|p| p.get()),
        ready_flag,
        input: g_input,
        message: g_message,
        paused: paused != 0,
        errors_fatal: errors_fatal != 0,
        exit_listener: (exit_listener != 0)
            .then(|| object_id(exit_listener))
            .flatten(),
        error_listener: (error_listener != 0)
            .then(|| object_id(error_listener))
            .flatten(),
        name: name.clone(),
    };
    let created = std::thread::Builder::new()
        .name(name)
        .stack_size(ISOLATE_STACK)
        .spawn(move || {
            // The allocator's free lists are valid while the isolate runs
            // (`allocator.rs`); the end of the thread returns them to the system.
            enable_allocation_cache();
            run_isolate(request);
            flush_allocation_cache();
        });
    if let Err(e) = created {
        // The VM answers on the ready port with the error text.
        post(
            ready_flag,
            Portable::Str(format!("Unable to create the isolate thread: {e}")).to_graph(),
        );
    }
}

/// `Isolate_spawnUri`: neither the native executable nor the JIT loads another
/// program (the VM's AOT runtime only accepts an AOT snapshot, and with a `.dart`
/// it fails too); the ready port receives the error.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn dartforge_native_Isolate_spawnUri(
    ready_flag: i64,
    uri: i64,
    _args: i64,
    _message: i64,
    _paused: u8,
    _out: i64,
    _error: i64,
    _fatal: u8,
    _asserts: i64,
    _env: i64,
    _packages: i64,
    _name: i64,
) {
    let Some(ready_flag) = object_id(ready_flag) else {
        return;
    };
    let uri = HEAP.with(|h| {
        h.borrow()
            .text(uri)
            .map(|t| t.to_dart_string())
            .unwrap_or_default()
    });
    // The JIT (the host set the script) runs one program per process: the class
    // tables and the RTI belong to the process. See docs/JIT.md.
    let jit = program_script()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some();
    let text = if jit {
        format!(
            "Isolate.spawnUri({uri}) is not supported by the DartForge JIT: a process runs a single program"
        )
    } else {
        format!("Isolate.spawnUri({uri}) is not supported in a program compiled ahead of time")
    };
    post(ready_flag, Portable::Str(text).to_graph());
}

/// `Isolate_getPortAndCapabilitiesOfCurrentIsolate`: `[control port, pause,
/// termination]`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Isolate_getPortAndCapabilitiesOfCurrentIsolate() -> i64 {
    let (c, p, t) = with_state(|e| (e.control, e.pause, e.termination));
    // SAFETY: registered by the `dart:isolate` overlay with the signature (`int`,
    // `int`, `int`) → `List`.
    let f = {
        let dart_target: usize = isolate_helper("_dartforgePortAndCapabilities");
        move |a0: i64, a1: i64, a2: i64| -> i64 { dart_r3(dart_target, a0, a1, a2) }
    };
    f(c, p, t)
}

/// `Isolate_getDebugName(controlPort)`: the name of the live isolate, or `null`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Isolate_getDebugName(port: i64) -> i64 {
    let Some(id) = object_id(port) else { return 0 };
    let name = isolate_names().get(&id).cloned();
    name.map_or(0, |n| HEAP.with(|h| h.borrow_mut().allocate_str(&n)))
}

/// `Isolate_getCurrentRootUriStr`: the `file:` URI of the script (the `.dart` the
/// JIT runs, as in `dart run`; in AOT, the executable, as in the VM).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Isolate_getCurrentRootUriStr() -> i64 {
    let defined = program_script()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let file_path = match defined {
        Some(b) => path_from_bytes(&b),
        None => std::env::current_exe()
            .ok()
            .or_else(|| std::env::args_os().next().map(std::path::PathBuf::from))
            .unwrap_or_default(),
    };
    let absolute_path = if file_path.is_absolute() {
        file_path
    } else {
        std::env::current_dir().unwrap_or_default().join(file_path)
    };
    HEAP.with(|h| h.borrow_mut().allocate_str(&file_uri(&absolute_path)))
}

/// The `file:` URI of an absolute path (`Uri.file`), with the bytes outside the
/// unreserved set percent-encoded.
fn file_uri(file_path: &std::path::Path) -> String {
    let text = file_path.to_string_lossy().replace('\\', "/");
    let mut uri = String::from(if text.starts_with('/') {
        "file://"
    } else {
        "file:///"
    });
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
            uri.push(char::from(b));
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

/// `Isolate_sendOOB(port, msg)`: the message goes to the control queue of the
/// isolate that owns the port.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Isolate_sendOOB(port: i64, message: i64) {
    let Some(id) = object_id(port) else {
        throw_argument_error("port is not a SendPort");
        return;
    };
    // The VM serializes a control message as one that leaves the isolate group.
    if refused_outside_the_group(message) {
        return;
    }
    let Some(g) = copy_to_other_isolate(message) else {
        return;
    };
    post_control(id, g);
    // As the VM's native, which handles the interrupts before it returns: a
    // message to this isolate is served now, and an immediate `kill` unwinds here.
    if dartforge_pending_interrupt() != 0 {
        dartforge_safepoint();
    }
}

/// `Isolate_exit_(finalMessagePort, message)`: sends the final message and unwinds
/// the isolate (the VM's `UnwindError`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Isolate_exit_(port: i64, message: i64) -> i64 {
    if port != 0 {
        let Some(id) = object_id(port) else {
            throw_argument_error("finalMessagePort is not a SendPort");
            return 0;
        };
        let g = match copy_to_graph(message, Carry::Move) {
            Err(IllegalMessage {
                at_exit: Some((object, text)),
                ..
            }) => {
                throw_argument_error_value(object, &text);
                return 0;
            }
            g => g,
        };
        let Some(g) = sendable(g) else { return 0 };
        post(id, g);
    }
    begin_unwind();
    0
}

#[cfg(test)]
mod isolate_registration_tests {
    use super::{dartforge_register_isolates, isolate_entrypoints};
    use std::sync::{Arc, Barrier};

    thread_local! {
        /// The last `prepare` this thread called. The addresses of the functions do
        /// not tell them apart: rustc may emit one function more than once.
        static PREPARED: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }

    extern "C" fn prepare_first() {
        PREPARED.set(1)
    }
    extern "C" fn prepare_second() {
        PREPARED.set(2)
    }
    extern "C" fn call_first(value: i64) -> i64 {
        value + 1
    }
    extern "C" fn call_second(value: i64) -> i64 {
        value + 1000
    }

    #[test]
    fn delayed_worker_keeps_validated_registration_after_replacement_and_disable() {
        dartforge_register_isolates(prepare_first, Some(call_first));
        let entrypoints = isolate_entrypoints().unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = barrier.clone();
        let worker = std::thread::spawn(move || {
            worker_barrier.wait();
            (entrypoints.prepare)();
            assert_eq!(PREPARED.get(), 1);
            assert_eq!((entrypoints.call)(41), 42);
        });
        dartforge_register_isolates(prepare_second, Some(call_second));
        let replacement = isolate_entrypoints().unwrap();
        (replacement.prepare)();
        assert_eq!(PREPARED.get(), 2);
        assert_eq!((replacement.call)(41), 1041);
        dartforge_register_isolates(prepare_second, None);
        assert!(isolate_entrypoints().is_none());
        barrier.wait();
        worker.join().unwrap();
    }
}
