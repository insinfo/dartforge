// Native runtime: the isolate's event loop (P6, docs/NATIVO-PLANO.md §7.7) —
// microtasks and timers.
//
// The microtask queue and its order are those of the source's `dart:async`
// (`schedule_microtask.dart`: `_nextCallback`, `_startMicrotaskLoop`); the
// runtime only keeps the closures that `_AsyncRun._scheduleImmediate` hands over
// (the `DartForge_scheduleImmediate` native of the `native_sdk/` overlay) and
// runs them, in order, before any timer. The timers are the VM's
// (`_internal/vm/lib/timer_impl.dart`, the reference): a deadline in milliseconds
// of a monotonic clock — `current_time` for duration 0 and
// `current_time + 1 + ms` for the others —, ties broken by creation order (the
// VM's `_id`), microtasks drained after each timer, a periodic one rescheduled at
// `deadline + ms`.
//
// It is the ONLY point where the runtime calls Dart code: through the function
// that generated code hands to `dartforge_event_loop` (`call`, which calls a
// closure without arguments through the uniform convention and returns with the
// pending exception, if any). An exception that leaves a microtask or a timer was
// not handled by the `Zone` (the source's `_rootHandleError` rethrows it in an
// `Error.throwWithStackTrace`): the isolate's policy (`setErrorsFatal`, the
// error listeners) says whether the loop goes on; when it stops with the error
// still pending, `finalize_program` or `run_isolate` reports it, as the VM does
// with "Unhandled exception".
//
// The stored closures are collector roots while they wait: each one takes a heap
// root global (`set_global_root`) with a NEGATIVE id — the program's globals use
// the non-negative ids.
//
// Per-thread state (one isolate per thread; P8 gathers everything in `isolado.rs`).

struct LoopTimer {
    /// The closure that fires the timer (`_Timer._fire` with the receiver).
    closure: i64,
    root: i64,
    ms: i64,
    periodic: bool,
    tick: i64,
}

#[derive(Default)]
struct Events {
    /// Closures handed over by `DartForge_scheduleImmediate`, with the root.
    immediates: std::collections::VecDeque<(i64, i64)>,
    /// Timers with a delay, scheduled by `(deadline at ms, sequence)` → id. The
    /// sequence is the VM's `_id`: it grows on every scheduling (and rescheduling).
    queue: std::collections::BTreeMap<(i64, i64), i64>,
    /// The timers without a delay (`Timer.run`, `Future`), in creation order:
    /// `(deadline, sequence, id)` and the instant of the message that the VM sends
    /// to the isolate for each one (`_ZERO_EVENT`). A canceled one stays until then.
    zeros: std::collections::VecDeque<((i64, i64, i64), crate::clock::Instant)>,
    /// What the VM asked of its event handler (`_scheduledWakeupTime`).
    wakeup: Option<Wakeup>,
    /// The timeout messages sent before their wakeup was replaced.
    timeouts: std::collections::VecDeque<crate::clock::Instant>,
    /// The timers of the message being served (`_handlingCallbacks`).
    batch: Option<TimerBatch>,
    next_seq: i64,
    /// Active timers by id (the one from `DartForge_Timer_new`, never 0).
    active: crate::hash::HashMap<i64, LoopTimer>,
    next_id: i64,
    next_root: i64,
    start: Option<crate::clock::Instant>,
    /// Application-owned native event dispatcher and its persistent heap root.
    native_dispatcher: Option<(i64, i64)>,
    /// The microtasks wait for the next event that ends well. In the VM it is the event
    /// that runs them, in `_RawReceivePort._handleMessage` and `_Timer._runTimers`: one
    /// that throws does not get there ([`drains_after_error`]), nor does a message that
    /// nobody hears, whose reading may have scheduled some. A finalizer does not release
    /// them.
    held: bool,
}

/// The message for the first timer of the queue: sent at its deadline, or at once
/// if that had passed when the VM asked for it.
#[derive(Clone, Copy)]
struct Wakeup {
    deadline: i64,
    /// `None` when nothing else waited then: the deadline gives the same order.
    asked: Option<crate::clock::Instant>,
}

/// The timers that one message runs, with only the microtasks between them
/// (`_Timer._runTimers`): those that had expired, up to the first one without a
/// delay — included when the message is that one's.
struct TimerBatch {
    now: crate::clock::Instant,
    /// The timers scheduled later, by the batch itself, stay for another message.
    last_seq: i64,
    with_zero: bool,
    /// The one without a delay ran: it is the last.
    ended: bool,
}

thread_local! {
    static EVENTS: RefCell<Events> = RefCell::new(Events::default());
    static MICROTASK_DRAIN_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EVENT_LOOP_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// A WebAssembly module never blocks inside the event loop: the browser's thread
// cannot wait, and the host owns the clock. When only future timers remain,
// the loop records the earliest deadline, marks itself suspended and returns;
// the module's entry reports "pending" (host ABI v1), and the host calls
// `dartforge_resume` (`wasm_entry.rs`) once the delay has passed.
#[cfg(target_arch = "wasm32")]
thread_local! {
    /// The loop returned to the host (`Some`), with the deadline of the next
    /// timer (`None`: a timer too far away to represent).
    static SUSPENDED: std::cell::Cell<Option<Option<crate::clock::Instant>>> =
        const { std::cell::Cell::new(None) };
    /// The generated-code function the loop calls closures through, kept for
    /// `dartforge_resume`.
    static LOOP_CALL: std::cell::Cell<Option<extern "C" fn(i64) -> i64>> =
        const { std::cell::Cell::new(None) };
}

/// Whether the last event loop returned suspended (WebAssembly).
#[cfg(target_arch = "wasm32")]
fn event_loop_suspended() -> bool {
    SUSPENDED.with(|s| s.get().is_some())
}

/// Microseconds until the next timer of a suspended loop (0 when already due;
/// `f64::INFINITY` for a timer too far away to represent).
#[cfg(target_arch = "wasm32")]
fn event_loop_delay_micros() -> f64 {
    match SUSPENDED.with(|s| s.get()) {
        Some(Some(due)) => due
            .saturating_duration_since(crate::clock::Instant::now())
            .as_micros() as f64,
        Some(None) => f64::INFINITY,
        None => 0.0,
    }
}

/// Runs a suspended loop again (`dartforge_resume`).
#[cfg(target_arch = "wasm32")]
fn resume_event_loop() {
    SUSPENDED.with(|s| s.set(None));
    if let Some(call) = LOOP_CALL.with(|c| c.get()) {
        dartforge_event_loop(call);
    }
}

/// Where the native loop waits for `due` (or for a message), a module returns
/// to the host instead.
#[cfg(target_arch = "wasm32")]
fn suspend_event_loop(call: extern "C" fn(i64) -> i64, due: Option<crate::clock::Instant>) {
    LOOP_CALL.with(|c| c.set(Some(call)));
    SUSPENDED.with(|s| s.set(Some(due)));
}

// Current port/message roots are single-frame state. Until nested turns have
// their own roots and scheduling contract, reject entry before touching queues
// or serving work inside an active Dart/native callback frame.
struct EventLoopGuard;

impl EventLoopGuard {
    fn enter() -> Option<Self> {
        if in_owner_ffi_callback() || EVENT_LOOP_ACTIVE.with(|active| active.get()) {
            return None;
        }
        EVENT_LOOP_ACTIVE.with(|active| active.set(true));
        Some(Self)
    }
}

impl Drop for EventLoopGuard {
    fn drop(&mut self) {
        EVENT_LOOP_ACTIVE.with(|active| active.set(false));
    }
}

/// The SDK owns callbacks still linked inside its active microtask drain.
struct MicrotaskDrainGuard(bool);

impl MicrotaskDrainGuard {
    fn enter() -> Self {
        Self(MICROTASK_DRAIN_ACTIVE.with(|active| active.replace(true)))
    }
}

impl Drop for MicrotaskDrainGuard {
    fn drop(&mut self) {
        MICROTASK_DRAIN_ACTIVE.with(|active| active.set(self.0));
    }
}

impl Events {
    /// Discard canceled frontier entries before selecting an active timer.
    fn next_active_timer(&mut self) -> Option<(i64, i64, i64)> {
        loop {
            let (&(deadline, sequence), &id) = self.queue.first_key_value()?;
            if self.active.contains_key(&id) {
                return Some((deadline, sequence, id));
            }
            self.queue.remove(&(deadline, sequence));
        }
    }

    fn timer_instant(&self, deadline: i64) -> Option<crate::clock::Instant> {
        self.start?
            .checked_add(std::time::Duration::from_millis(deadline.max(0) as u64))
    }

    fn timer_delay_micros(&mut self, now: crate::clock::Instant) -> i64 {
        if !self.zeros.is_empty() {
            return 0;
        }
        let Some((deadline, _, _)) = self.next_active_timer() else {
            return -1;
        };
        let Some(due) = self.timer_instant(deadline) else {
            return i64::MAX;
        };
        if due <= now {
            return 0;
        }
        // Preserve a positive delay even during the final fractional microsecond.
        i64::try_from(due.duration_since(now).as_micros())
            .unwrap_or(i64::MAX)
            .max(1)
    }

    /// The isolate's monotonic clock: this instant and its milliseconds.
    fn clock(&mut self) -> (crate::clock::Instant, i64) {
        let now = crate::clock::Instant::now();
        let start = *self.start.get_or_insert(now);
        (
            now,
            i64::try_from(now.duration_since(start).as_millis()).unwrap_or(i64::MAX),
        )
    }

    /// `_Timer._enqueue`: `sent` is the instant of a timer without a delay.
    fn schedule(&mut self, deadline: i64, id: i64, sent: Option<crate::clock::Instant>) {
        self.next_seq += 1;
        match sent {
            Some(now) => self.zeros.push_back(((deadline, self.next_seq, id), now)),
            None => {
                self.queue.insert((deadline, self.next_seq), id);
                self.notify_event_handler(|| false);
            }
        }
    }

    /// `_Timer._notifyEventHandler`: asks for the message of the first timer, unless
    /// a batch runs — it does so at its end. `late`: whether something may wait
    /// already that a deadline in the past must not go ahead of.
    fn notify_event_handler(&mut self, late: impl FnOnce() -> bool) {
        if self.batch.is_some() {
            return;
        }
        let Some((deadline, _, _)) = self.next_active_timer() else {
            self.wakeup = None;
            self.timeouts.clear();
            return;
        };
        if self.wakeup.is_some_and(|w| w.deadline == deadline) {
            return;
        }
        let asked = (self.wakeup.is_some() || late()).then(crate::clock::Instant::now);
        if let Some(Some(sent)) = self.timeout_instant()
            && asked.is_some_and(|now| sent <= now)
        {
            self.timeouts.push_back(sent);
        }
        self.wakeup = Some(Wakeup { deadline, asked });
    }

    /// The instant of the message of the wakeup, if any (`Some(None)`: beyond what
    /// the clock represents).
    fn timeout_instant(&self) -> Option<Option<crate::clock::Instant>> {
        let wakeup = self.wakeup?;
        let due = self.timer_instant(wakeup.deadline);
        Some(due.map(|due| wakeup.asked.map_or(due, |asked| due.max(asked))))
    }

    /// Whether the timers have a message, sent or asked for.
    fn has_timer_message(&self) -> bool {
        self.wakeup.is_some() || !self.zeros.is_empty() || !self.timeouts.is_empty()
    }

    /// The next message of the timers: its instant, as in `timeout_instant`, and
    /// whether it is that of a timer without a delay.
    fn next_timer_message(&self) -> Option<(Option<crate::clock::Instant>, bool)> {
        let timeout = match self.timeouts.front() {
            Some(&sent) => Some(Some(sent)),
            None => self.timeout_instant(),
        };
        match (self.zeros.front(), timeout) {
            (Some(&(_, zero)), Some(Some(sent))) if sent < zero => Some((Some(sent), false)),
            (Some(&(_, zero)), _) => Some((Some(zero), true)),
            (None, timeout) => timeout.map(|sent| (sent, false)),
        }
    }

    /// `_Timer._handleMessage`.
    fn begin_batch(&mut self, now: crate::clock::Instant, with_zero: bool) {
        if !with_zero && self.timeouts.pop_front().is_none() {
            self.wakeup = None;
        }
        self.batch = Some(TimerBatch {
            now,
            last_seq: self.next_seq,
            with_zero,
            ended: false,
        });
    }

    /// The next timer of the batch, whose end it also deals with. After an error the
    /// other timers wait for another message.
    fn next_in_batch(&mut self, threw: bool) -> Option<(i64, i64, i64)> {
        let &TimerBatch {
            now,
            last_seq,
            with_zero,
            ended,
        } = self.batch.as_ref()?;
        let zero = self
            .zeros
            .front()
            .map(|(zero, _)| *zero)
            .filter(|zero| zero.1 <= last_seq);
        if !threw && !ended {
            let expired = self.next_active_timer().filter(|timer| {
                timer.1 <= last_seq
                    && match zero {
                        Some(zero) => (timer.0, timer.1) < (zero.0, zero.1),
                        None => self.timer_instant(timer.0).is_some_and(|due| due <= now),
                    }
            });
            if expired.is_some() {
                return expired;
            }
            if with_zero {
                self.batch.as_mut()?.ended = true;
                return zero;
            }
        }
        if threw
            && with_zero
            && !ended
            && let Some((zero, _)) = self.zeros.pop_front()
        {
            self.zeros.push_back((zero, crate::clock::Instant::now()));
        }
        self.batch = None;
        let zeros = !self.zeros.is_empty();
        self.notify_event_handler(|| zeros || next_arrival().is_some());
        None
    }

    /// A new root for `handle` (negative id, see the header).
    fn root_it(&mut self, handle: i64) -> i64 {
        self.next_root += 1;
        let id = -self.next_root;
        HEAP.with(|h| h.borrow_mut().set_global_root(id, handle));
        id
    }
}

/// Whether the owner has runnable work beyond its timer frontier.
fn event_ready_without_timers() -> bool {
    if MICROTASK_DRAIN_ACTIVE.with(|active| active.get()) {
        return true;
    }
    if EVENTS.with(|events| {
        let events = events.borrow();
        !events.held && !events.immediates.is_empty()
    }) {
        return true;
    }
    if HEAP.with(|heap| !heap.borrow().ready_finalizations.is_empty()) {
        return true;
    }
    if waits_before_next_event() {
        return true;
    }
    if QUEUE.with(|queue| {
        let messages = queue.messages.lock().unwrap_or_else(|e| e.into_inner());
        !messages.normal.is_empty()
            || !messages.control.is_empty()
            || !messages.safepoints.is_empty()
    }) {
        return true;
    }
    NATIVE_PUMP_ENABLED.with(|enabled| enabled.get())
        && NATIVE_PUMP_DISPATCH_READY.with(|ready| ready.get())
        && EVENTS.with(|events| events.borrow().native_dispatcher.is_some())
}

/// Snapshot of the current owner's next runnable deadline, in microseconds.
/// `-1` means no runnable deadline (including a paused owner), `0` means ready
/// work, and a positive value is relative to the current monotonic clock.
/// This snapshot neither pumps events nor promises progress on another isolate.
///
/// ```
/// assert!(dartforge_runtime::abi::dartforge_native_DartForge_event_next_deadline_micros() >= -1);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_event_next_deadline_micros() -> i64 {
    if paused_isolate() {
        return -1;
    }
    if event_ready_without_timers() {
        return 0;
    }
    EVENTS.with(|events| {
        events
            .borrow_mut()
            .timer_delay_micros(crate::clock::Instant::now())
    })
}

/// Recheck readiness at the blocking boundary, without holding queue/heap borrows.
fn collect_at_event_idle_boundary() -> bool {
    if paused_isolate()
        || dartforge_exception_pending() != 0
        || dartforge_native_DartForge_event_next_deadline_micros() == 0
    {
        return false;
    }
    gc_policy_collect_if_idle()
}

fn event_wait_deadline(timer: Option<crate::clock::Instant>) -> Option<crate::clock::Instant> {
    match (timer, gc_policy_idle_deadline()) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn release_root(id: i64) {
    HEAP.with(|h| h.borrow_mut().set_global_root(id, 0));
}

/// A one-shot event moves its owner out of the queue; a periodic one borrows from
/// the active copy, which stays alive even if the callback cancels the timer's
/// persistent owner.
fn call_event(call: extern "C" fn(i64) -> i64, closure: i64, root: Option<i64>) {
    let frame = HEAP.with(|h| {
        let mut h = h.borrow_mut();
        let frame = h.push_owning_frame(1);
        if let Some(root) = root {
            h.move_global_to_slot(root, frame, 0);
        } else {
            h.set_root(frame, 0, closure);
        }
        frame
    });
    dart_r1(call as usize, closure);
    HEAP.with(|h| h.borrow_mut().pop_frame(frame));
}

fn hold_microtasks(hold: bool) {
    EVENTS.with(|e| e.borrow_mut().held = hold);
}

/// The next message of the isolate's queue, an event of the loop. Returns whether there
/// was one.
fn message_event(call: extern "C" fn(i64) -> i64) -> bool {
    // To who hears it, what waits is ready work: it runs after the message.
    let held = EVENTS.with(|e| std::mem::take(&mut e.borrow_mut().held));
    let heard = in_native_scope_if_arc(|| dispatch_next(call));
    EVENTS.with(|e| {
        let mut e = e.borrow_mut();
        e.held = heard != Some(true) && (held || heard.is_some() && !e.immediates.is_empty());
    });
    heard.is_some()
}

fn replace_native_event_dispatcher(closure: Option<i64>) {
    let previous = EVENTS.with(|events| {
        let mut events = events.borrow_mut();
        let replacement = closure.map(|value| (events.root_it(value), value));
        std::mem::replace(&mut events.native_dispatcher, replacement)
    });
    if let Some((root, _)) = previous {
        release_root(root);
    }
}

fn dispatch_native_events(call: extern "C" fn(i64) -> i64) -> bool {
    if paused_isolate() || !NATIVE_PUMP_ENABLED.with(|enabled| enabled.get()) {
        return false;
    }
    if !NATIVE_PUMP_DISPATCH_READY.with(|ready| ready.replace(false)) {
        return false;
    }
    let closure = EVENTS.with(|events| events.borrow().native_dispatcher.map(|(_, value)| value));
    let Some(closure) = closure else {
        return false;
    };
    // The active owning frame is independent of the persistent registration:
    // clearing/replacing the callback, or disabling the pump, cannot free it.
    hold_microtasks(false);
    in_native_scope_if_arc(|| call_event(call, closure, None));
    true
}

/// `_AsyncRun._scheduleImmediate(callback)`: the closure runs before the next
/// timer, after the ones already waiting.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_scheduleImmediate(closure: i64) {
    EVENTS.with(|e| {
        let mut e = e.borrow_mut();
        let root = e.root_it(closure);
        e.immediates.push_back((root, closure));
    });
    native_pump_signal_current();
}

/// `_Timer._create(ms, fire, periodic)`: schedules the timer and returns the id
/// (never 0). `fire` is the closure the loop calls at the deadline.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_Timer_new(ms: i64, fire: i64, periodic: u8) -> i64 {
    let id = EVENTS.with(|e| {
        let mut e = e.borrow_mut();
        let ms = ms.max(0);
        let (now, current_time) = e.clock();
        let deadline = if ms == 0 {
            current_time
        } else {
            current_time.saturating_add(1).saturating_add(ms)
        };
        e.next_id += 1;
        let id = e.next_id;
        let root = e.root_it(fire);
        e.active.insert(
            id,
            LoopTimer {
                closure: fire,
                root,
                ms,
                periodic: periodic != 0,
                tick: 0,
            },
        );
        e.schedule(deadline, id, (ms == 0).then_some(now));
        id
    });
    native_pump_signal_current();
    id
}

/// The callback count includes periods skipped while the isolate was blocked,
/// as in the SDK's `_Timer._runTimers`. An inactive timer has no runtime tick.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_Timer_tick(id: i64) -> i64 {
    EVENTS.with(|e| e.borrow().active.get(&id).map_or(0, |t| t.tick))
}

/// Advance a positive-period deadline to the last missed period before firing.
/// The strict comparison intentionally preserves the SDK's overdue == period
/// boundary: that case still permits another immediate callback.
fn periodic_firing(deadline: i64, current_time: i64, ms: i64) -> (i64, i64) {
    if ms <= 0 {
        return (deadline, 1);
    }
    let overdue = current_time.saturating_sub(deadline);
    let missed = if overdue > ms { overdue / ms } else { 0 };
    (
        deadline.saturating_add(missed.saturating_mul(ms)),
        missed.saturating_add(1),
    )
}

/// `_Timer._cancelNative(id)`: removes the timer from the queue and releases the root.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_Timer_cancel(id: i64) {
    let root = EVENTS.with(|e| {
        let e = &mut *e.borrow_mut();
        let root = e.active.remove(&id)?.root;
        if e.queue
            .first_key_value()
            .is_some_and(|(_, first)| *first == id)
        {
            e.notify_event_handler(|| true);
        }
        Some(root)
    });
    if let Some(r) = root {
        release_root(r);
        native_pump_signal_current();
    }
}

/// The event loop: runs the pending microtasks and the timers until there is
/// nothing left (or a fatal error leaves one of them). `call` is the
/// generated-code function that calls a closure without arguments.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_event_loop(call: extern "C" fn(i64) -> i64) {
    // A module's loop also runs after the host's callbacks (`js_interop.rs`).
    #[cfg(target_arch = "wasm32")]
    LOOP_CALL.with(|c| c.set(Some(call)));
    let Some(_loop_guard) = EventLoopGuard::enter() else {
        if dartforge_exception_pending() == 0 {
            let error = allocate_state_error("Nested Dart event turns are unavailable");
            with_roots(&[error], || dartforge_exception_throw(error, 3));
        }
        return;
    };
    // In the loop, the isolate serves requests at the safepoint (`ports.rs`).
    register_live_isolate();
    let mut native_poll_budget = 0u8;
    // The last event threw, which ends the message of the timers being served.
    let mut threw = false;
    hold_microtasks(false);
    let drains_after_error = drains_after_error();
    // Whether the message of the timers being served has others to run.
    let mut in_batch = EVENTS.with(|e| e.borrow().batch.is_some());
    loop {
        if dartforge_exception_pending() != 0 {
            if !goes_on_after_error() {
                return;
            }
            threw = true;
            if !drains_after_error {
                hold_microtasks(true);
            }
        }
        // Bound ready Dart work between nonblocking native pump passages.
        // This cannot preempt a long callback or the SDK's own microtask drain.
        native_poll_budget += 1;
        if native_poll_budget >= 8 {
            native_poll_budget = 0;
            if !paused_isolate() {
                native_pump_poll();
                if dartforge_exception_pending() != 0 {
                    continue;
                }
            }
        }
        // 1. Microtasks, all of them, before any timer; then the other timers of the
        //    same message.
        if let Some((root, closure)) = EVENTS.with(|e| {
            let mut e = e.borrow_mut();
            if e.held {
                None
            } else {
                e.immediates.pop_front()
            }
        }) {
            // Each event in its own native scope: the owners that the Dart ports
            // return die at the end of the event, not of the loop.
            let _drain = MicrotaskDrainGuard::enter();
            in_native_scope_if_arc(|| call_event(call, closure, Some(root)));
            continue;
        }
        if in_batch {
            let timer = EVENTS.with(|e| {
                let mut e = e.borrow_mut();
                let timer = e.next_in_batch(threw);
                in_batch = e.batch.is_some();
                timer
            });
            if let Some(timer) = timer {
                fire_timer(call, timer);
                continue;
            }
        }
        // 2. The requests at the safepoint (the publication of a JIT reload,
        //    `ports.rs`) and the control messages (`isolates.rs`), between one
        //    event and the next, with those that waited for the event. In the VM
        //    the latter are in front of the queue.
        if has_requests() {
            serve_safepoints();
            serve_control();
        }
        if ends_before_next_event() {
            return;
        }
        // 2b. The ready finalizations (`Finalizer`, `finalizers.rs`): in the
        //     VM they arrive as a message to the isolate; here, between events.
        if let Some((frame, action)) = start_finalization() {
            in_native_scope_if_arc(|| dart_r1(call as usize, action));
            finish_finalization(frame);
            continue;
        }
        // A paused isolate runs no event.
        if paused_isolate() {
            wait_message(None, true);
            continue;
        }
        // Native event work runs only after CF has returned, after microtasks
        // and controls. Never dispatch it inside a CF/foreign callback frame.
        if dispatch_native_events(call) {
            continue;
        }
        // 3. The next event: the oldest message, of the timers or in the isolate's
        //    queue (`ports.rs`). With neither, the isolate waits while it has a live
        //    port.
        let next = if EVENTS.with(|e| e.borrow().has_timer_message()) {
            let next = EVENTS.with(|e| e.borrow().next_timer_message());
            if let Some(arrival) = next_arrival()
                && next.is_none_or(|(sent, _)| sent.is_none_or(|sent| arrival < sent))
            {
                message_event(call);
                continue;
            }
            next
        } else {
            if !cfg!(target_arch = "wasm32") && message_event(call) {
                continue;
            }
            None
        };
        let Some((due, with_zero)) = next else {
            // A module's only isolate has nobody else to send it a message: a
            // live port alone ends the program, as dart2wasm's does when the
            // JavaScript event loop empties.
            if has_live_port() && !cfg!(target_arch = "wasm32") {
                if collect_at_event_idle_boundary() {
                    continue;
                }
                wait_message(event_wait_deadline(None), false);
                continue;
            }
            return;
        };
        let Some(due) = due else {
            // A representably huge timer stays pending without overflowing Instant.
            if collect_at_event_idle_boundary() {
                continue;
            }
            #[cfg(target_arch = "wasm32")]
            {
                suspend_event_loop(call, None);
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                wait_message(event_wait_deadline(None), false);
                continue;
            }
        };
        // The message of a timer without a delay is already there.
        let now = if with_zero {
            due
        } else {
            crate::clock::Instant::now()
        };
        if now < due {
            // Waits for the deadline, waking earlier if a message arrives.
            if collect_at_event_idle_boundary() {
                continue;
            }
            #[cfg(target_arch = "wasm32")]
            {
                suspend_event_loop(call, Some(due));
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                wait_message(event_wait_deadline(Some(due)), false);
                continue;
            }
        }
        threw = false;
        let timer = EVENTS.with(|e| {
            let e = &mut *e.borrow_mut();
            e.held = false;
            e.begin_batch(now, with_zero);
            e.next_in_batch(false)
        });
        in_batch = true;
        if let Some(timer) = timer {
            fire_timer(call, timer);
        }
    }
}

/// Runs the callback of `(deadline, sequence, id)`, unless it was canceled, and
/// schedules it again if it is periodic.
#[inline(never)]
fn fire_timer(call: extern "C" fn(i64) -> i64, (deadline, seq, id): (i64, i64, i64)) {
    let firing = EVENTS.with(|e| {
        let e = &mut *e.borrow_mut();
        if e.zeros.front().is_some_and(|(zero, _)| zero.1 == seq) {
            e.zeros.pop_front();
        } else {
            e.queue.remove(&(deadline, seq));
        }
        let crate::hash::Entry::Occupied(entry) = e.active.entry(id) else {
            return None;
        };
        if !entry.get().periodic {
            let t = entry.remove();
            return Some((t.closure, Some(t.root), deadline));
        }
        // The clock only matters to the catch-up of a periodic timer:
        // a one-shot one fires without reading it.
        let ms = entry.get().ms;
        let (_, current_time) = e.clock();
        let (adjusted_deadline, delta) = periodic_firing(deadline, current_time, ms);
        let t = e.active.get_mut(&id)?;
        t.tick = t.tick.saturating_add(delta);
        Some((t.closure, None, adjusted_deadline))
    });
    let Some((closure, root, adjusted_deadline)) = firing else {
        return;
    };
    let periodic = root.is_none();
    in_native_scope_if_arc(|| call_event(call, closure, root));
    // A periodic timer whose callback threw is not scheduled again and
    // stays active, as in the VM.
    if periodic && dartforge_exception_pending() == 0 {
        // Like the VM (`_runTimers`): rescheduled AFTER the callback, with a
        // new sequence, if the callback did not cancel it.
        EVENTS.with(|e| {
            let e = &mut *e.borrow_mut();
            let Some(ms) = e.active.get(&id).map(|t| t.ms) else {
                return;
            };
            if ms > 0 {
                e.schedule(adjusted_deadline.saturating_add(ms), id, None);
            } else {
                let (now, current_time) = e.clock();
                e.schedule(current_time, id, Some(now));
            }
        });
    }
}

/// `_trySetStackTrace(error, stackTrace)` (the VM's `Error_trySetStackTrace`):
/// writes the stack trace into an object that extends `Error` and does not have
/// one yet. The runtime's own errors (ids 1000–1012) receive theirs at `throw`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_Error_trySetStackTrace(error: i64, trace: i64) {
    HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        let missing = heap.object(error).is_some_and(|o| {
            keeps_trace(o.class_id) && o.first().is_some_and(|(bits, _)| bits == 0)
        });
        if missing {
            heap.set_field(error, 0, trace, true);
        }
    });
}

#[cfg(test)]
mod tests_event_loop_reentry {
    use super::*;

    thread_local! {
        static EXECUTED: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
    }

    extern "C" fn never_run(_: i64) -> i64 {
        panic!("refused nested loop dispatched queued work");
    }

    extern "C" fn reenter_then_catch(closure: i64) -> i64 {
        EXECUTED.with(|executed| executed.borrow_mut().push(closure));
        let before = EXECUTED.with(|executed| executed.borrow().len());
        dartforge_event_loop(never_run);
        assert_eq!(dartforge_exception_pending(), 1);
        assert_eq!(EXECUTED.with(|executed| executed.borrow().len()), before);
        assert!(EVENT_LOOP_ACTIVE.with(|active| active.get()));
        dartforge_exception_clear();
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            heap.collect();
            assert!(
                heap.is_live_object(closure),
                "active callback lost its root"
            );
        });
        0
    }

    #[test]
    fn rejected_entry_preserves_queues_current_message_and_existing_exception() {
        let previous_heap = HEAP.with(|heap| heap.replace(Heap::new(true)));
        let previous_events = EVENTS.with(|events| events.replace(Events::default()));
        let previous_current = CURRENT.with(|current| current.replace((17, 0)));
        let closure = HEAP.with(|heap| heap.borrow_mut().new_closure(123, (0, false), 0, 0));
        HEAP.with(|heap| heap.borrow_mut().set_global_root(MESSAGE_ROOT, closure));
        CURRENT.with(|current| {
            current.replace((17, closure));
        });
        dartforge_native_DartForge_scheduleImmediate(closure);
        let timer = dartforge_native_DartForge_Timer_new(100, closure, 0);
        let was_registered = LIVE_REGISTERED.with(|live| live.get());
        let guard = EventLoopGuard::enter().unwrap();
        dartforge_event_loop(never_run);
        assert_eq!(dartforge_exception_pending(), 1);
        let error = dartforge_exception_peek_ref();
        HEAP.with(|heap| assert_eq!(heap.borrow().object(error).unwrap().class_id, 1002));
        dartforge_event_loop(never_run);
        assert_eq!(
            dartforge_exception_peek_ref(),
            error,
            "existing exception was overwritten"
        );
        assert_eq!(CURRENT.with(|current| *current.borrow()), (17, closure));
        assert_eq!(LIVE_REGISTERED.with(|live| live.get()), was_registered);
        EVENTS.with(|events| {
            let events = events.borrow();
            assert_eq!(events.immediates.len(), 1);
            assert!(events.active.contains_key(&timer));
        });
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            heap.collect();
            assert!(heap.is_live_object(closure));
        });
        dartforge_exception_clear();
        let original_error = allocate_state_error("Original outer exception");
        with_roots(&[original_error], || {
            dartforge_exception_throw(original_error, 3)
        });
        dartforge_event_loop(never_run);
        assert_eq!(dartforge_exception_peek_ref(), original_error);
        dartforge_exception_clear();
        // Leave only the message root. Its lifetime must not have been erased
        // by a refused nested dispatch, even after the queued roots are gone.
        dartforge_native_DartForge_Timer_cancel(timer);
        let queued_root =
            EVENTS.with(|events| events.borrow_mut().immediates.pop_front().unwrap().0);
        release_root(queued_root);
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            heap.collect();
            assert!(heap.is_live_object(closure), "message root was overwritten");
            heap.set_global_root(MESSAGE_ROOT, 0);
            heap.collect();
            assert!(!heap.is_live_object(closure));
        });
        drop(guard);
        assert!(
            EventLoopGuard::enter().is_some(),
            "refusal corrupted the outer guard"
        );
        CURRENT.with(|current| {
            current.replace(previous_current);
        });
        EVENTS.with(|events| {
            events.replace(previous_events);
        });
        HEAP.with(|heap| {
            heap.replace(previous_heap);
        });
    }

    #[test]
    fn outer_turns_continue_after_caught_refusal_in_tracing_and_arc() {
        for arc in [false, true] {
            let previous_heap = HEAP.with(|heap| heap.replace(Heap::new(true)));
            let previous_events = EVENTS.with(|events| events.replace(Events::default()));
            EXECUTED.with(|executed| executed.borrow_mut().clear());
            if arc {
                HEAP.with(|heap| heap.borrow_mut().enable_arc());
            }
            let mut closures = Vec::new();
            for code in [123, 456] {
                let closure =
                    HEAP.with(|heap| heap.borrow_mut().new_closure(code, (0, false), 0, 0));
                dartforge_native_DartForge_scheduleImmediate(closure);
                closures.push(closure);
            }
            dartforge_event_loop(reenter_then_catch);
            EXECUTED.with(|executed| assert_eq!(executed.borrow().as_slice(), closures));
            assert_eq!(dartforge_exception_pending(), 0);
            assert!(!EVENT_LOOP_ACTIVE.with(|active| active.get()));
            EVENTS.with(|events| assert!(events.borrow().immediates.is_empty()));
            EVENTS.with(|events| {
                events.replace(previous_events);
            });
            HEAP.with(|heap| {
                heap.replace(previous_heap);
            });
        }
    }
}

#[cfg(test)]
mod tests_event_owners {
    use super::*;
    thread_local! { static TIMER: std::cell::Cell<i64> = const { std::cell::Cell::new(0) }; }

    extern "C" fn callback(closure: i64) -> i64 {
        let timer = TIMER.with(|t| t.get());
        if timer != 0 {
            dartforge_native_DartForge_Timer_cancel(timer);
        }
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(
                h.is_live_object(closure),
                "callback lost its owner during the call"
            );
        });
        0
    }

    fn verify(periodic: bool) {
        let previous_heap = HEAP.with(|h| h.replace(Heap::new(true)));
        let previous_events = EVENTS.with(|e| e.replace(Events::default()));
        let closure = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            h.new_closure(123, (0, false), 0, 0)
        });
        if periodic {
            let id = dartforge_native_DartForge_Timer_new(0, closure, 1);
            TIMER.with(|t| t.set(id));
            call_event(callback, closure, None);
        } else {
            TIMER.with(|t| t.set(0));
            dartforge_native_DartForge_scheduleImmediate(closure);
            let (root, value) = EVENTS.with(|e| e.borrow_mut().immediates.pop_front().unwrap());
            call_event(callback, value, Some(root));
        }
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(
                !h.is_live_object(closure),
                "residual active owner after the callback"
            );
        });
        TIMER.with(|t| t.set(0));
        EVENTS.with(|e| {
            e.replace(previous_events);
        });
        HEAP.with(|h| {
            h.replace(previous_heap);
        });
    }

    #[test]
    fn single_event_transfers_queue_owner_and_releases_after_callback() {
        verify(false);
    }

    #[test]
    fn periodic_timer_cancelled_in_callback_keeps_active_owner() {
        verify(true);
    }

    extern "C" fn callback_throws(closure: i64) -> i64 {
        dartforge_exception_throw(closure, 3);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(h.is_live_object(closure));
        });
        0
    }

    #[test]
    fn callback_with_exception_releases_active_owner_and_keeps_pending() {
        let previous_heap = HEAP.with(|h| h.replace(Heap::new(true)));
        let previous_events = EVENTS.with(|e| e.replace(Events::default()));
        let closure = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            h.new_closure(123, (0, false), 0, 0)
        });
        dartforge_native_DartForge_scheduleImmediate(closure);
        let (root, value) = EVENTS.with(|e| e.borrow_mut().immediates.pop_front().unwrap());
        call_event(callback_throws, value, Some(root));
        assert_eq!(dartforge_exception_pending(), 1);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(
                h.is_live_object(closure),
                "the pending exception must keep its owner"
            );
        });
        dartforge_exception_clear();
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(
                !h.is_live_object(closure),
                "active or queue owner left residual"
            );
        });
        EVENTS.with(|e| {
            e.replace(previous_events);
        });
        HEAP.with(|h| {
            h.replace(previous_heap);
        });
    }
}

#[cfg(test)]
mod tests_event_errors {
    use super::*;

    thread_local! {
        static LOG: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
        static PORT: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
    }

    extern "C" fn describe_without_a_collection(_error: i64, _trace: i64) -> i64 {
        materialize(&Portable::List(vec![]).to_graph())
    }

    extern "C" fn describe(error: i64, trace: i64) -> i64 {
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(h.is_live_object(trace));
            assert!(h.is_live_object(error));
        });
        materialize(
            &Portable::List(vec![
                Portable::Str("error".into()),
                Portable::Str("trace".into()),
            ])
            .to_graph(),
        )
    }

    fn closure(code: i64) -> i64 {
        HEAP.with(|h| h.borrow_mut().new_closure(code, (0, false), 0, 0))
    }

    extern "C" fn run(event: i64) -> i64 {
        let code = dartforge_closure_code(event);
        LOG.with(|log| log.borrow_mut().push(code));
        match code {
            1 => {
                dartforge_native_DartForge_scheduleImmediate(closure(4));
                dartforge_exception_throw(1.5_f64.to_bits() as i64, 4);
            }
            2 | 4 => dartforge_exception_throw(event, 3),
            3 => dartforge_native_DartForge_scheduleImmediate(closure(5)),
            7 => {
                with_state(|e| e.errors_fatal = true);
                dartforge_exception_throw(event, 3);
            }
            9 => dartforge_native_DartForge_port_close(PORT.with(|port| port.get())),
            _ => {}
        }
        0
    }

    fn expire_timers() {
        EVENTS.with(|e| {
            e.borrow_mut().start =
                crate::clock::Instant::now().checked_sub(std::time::Duration::from_secs(1));
        });
    }

    #[test]
    fn microtasks_of_an_event_that_threw_wait_for_the_next_one() {
        for (arc, ms) in [(false, 0), (true, 1)] {
            std::thread::spawn(move || {
                HEAP.with(|h| {
                    h.replace(Heap::new(true));
                    if arc {
                        h.borrow_mut().enable_arc();
                    }
                });
                HELPERS.with(|h| {
                    h.borrow_mut()
                        .insert("_dartforgeDescribeError".into(), describe as usize)
                });
                let (send, receive) = std::sync::mpsc::channel();
                let listener = open_native_port(std::sync::Arc::new(move |_, g| {
                    send.send(g.to_portable()).unwrap();
                }));
                with_state(|e| {
                    e.errors_fatal = false;
                    e.error_listeners.add(listener, ());
                });
                for code in [1, 2, 3, 6, 7, 8] {
                    dartforge_native_DartForge_Timer_new(ms, closure(code), u8::from(code == 1));
                }
                expire_timers();
                dartforge_event_loop(run);
                LOG.with(|log| assert_eq!(*log.borrow(), [1, 2, 3, 4, 6, 5, 7]));
                assert_eq!(dartforge_exception_pending(), 0);
                // The periodic one stays active without being scheduled.
                EVENTS.with(|e| {
                    assert_eq!(
                        (
                            e.borrow().active.len(),
                            e.borrow().queue.len() + e.borrow().zeros.len()
                        ),
                        (2, 1)
                    )
                });
                let reports: Vec<_> = receive.try_iter().collect();
                assert_eq!(reports.len(), 4);
                for report in reports {
                    let items = report.list().unwrap();
                    assert_eq!(
                        (items[0].str(), items[1].str()),
                        (Some("error"), Some("trace"))
                    );
                }
                close_native_port(listener);
                shut_down_isolate();
            })
            .join()
            .unwrap();
        }
    }

    /// Microtasks that wait are not ready work. With them and a live port alone, the loop
    /// waits, and the collection that was asked for happens: here its finalizer, which
    /// runs none of them either, closes the port.
    #[test]
    fn microtasks_that_wait_do_not_keep_an_idle_collection_from_happening() {
        let (send, receive) = std::sync::mpsc::channel();
        // Not joined: a loop that turns without waiting never ends.
        std::thread::spawn(move || {
            HEAP.with(|h| h.replace(Heap::new(false)));
            HELPERS.with(|h| {
                h.borrow_mut().insert(
                    "_dartforgeDescribeError".into(),
                    describe_without_a_collection as usize,
                )
            });
            with_state(|e| e.errors_fatal = false);
            PORT.with(|port| port.set(dartforge_native_DartForge_port_open(0)));
            HEAP.with(|h| {
                let mut h = h.borrow_mut();
                let owner = h.new_object(1234, &[]);
                h.set_global_root(42, owner);
                let value = h.new_object(1235, &[]);
                let action = h.new_closure(9, (0, false), 0, 0);
                h.add_attachment(crate::heap::FinalizerAttachment {
                    owner,
                    value,
                    detach: 0,
                    action: crate::heap::FinalizerAction::Dart(action),
                });
                assert_eq!(
                    h.gc_policy_defer(std::time::Duration::from_millis(5), 1024),
                    1
                );
                h.gc_policy_request_idle();
            });
            dartforge_native_DartForge_Timer_new(0, closure(1), 0);
            dartforge_event_loop(run);
            send.send(LOG.with(|log| log.borrow().clone())).unwrap();
            shut_down_isolate();
        });
        let log = receive.recv_timeout(std::time::Duration::from_secs(30));
        assert_eq!(log.expect("the loop ends"), [1, 9]);
    }

    #[test]
    fn fatal_error_without_listener_stays_pending() {
        std::thread::spawn(|| {
            let error = closure(7);
            dartforge_native_DartForge_Timer_new(0, error, 0);
            dartforge_native_DartForge_Timer_new(0, closure(8), 0);
            dartforge_event_loop(run);
            assert_eq!(dartforge_exception_peek_ref(), error);
            LOG.with(|log| assert_eq!(*log.borrow(), [7]));
            dartforge_exception_clear();
            shut_down_isolate();
        })
        .join()
        .unwrap();
    }
}

#[cfg(test)]
mod tests_periodic_timer_deadlines {
    use super::*;

    #[test]
    fn missed_periods_match_the_sdk_strict_boundary() {
        assert_eq!(periodic_firing(100, 100, 10), (100, 1));
        assert_eq!(periodic_firing(100, 109, 10), (100, 1));
        assert_eq!(periodic_firing(100, 110, 10), (100, 1));
        assert_eq!(periodic_firing(100, 111, 10), (110, 2));
        assert_eq!(periodic_firing(100, 130, 10), (130, 4));
        assert_eq!(periodic_firing(100, 135, 10), (130, 4));
    }

    #[test]
    fn callback_delay_is_accounted_at_the_next_firing() {
        let (first, delta) = periodic_firing(100, 100, 10);
        assert_eq!(delta, 1);
        let next = first + 10; // Rescheduled after the callback, preserving its phase.
        assert_eq!(periodic_firing(next, 145, 10), (140, 4));
        assert_eq!(periodic_firing(0, 0, 0), (0, 1));
        assert_eq!(periodic_firing(100, 10000, 0), (100, 1));
    }

    #[test]
    fn deadline_arithmetic_does_not_overflow() {
        assert_eq!(periodic_firing(i64::MAX - 30, i64::MAX, 10), (i64::MAX, 4));
        assert_eq!(periodic_firing(0, i64::MAX, 1), (i64::MAX, i64::MAX));
    }

    #[test]
    fn tick_lookup_observes_firing_and_cancellation() {
        let previous = EVENTS.with(|e| e.replace(Events::default()));
        EVENTS.with(|e| {
            e.borrow_mut().active.insert(
                42,
                LoopTimer {
                    closure: 0,
                    root: 0,
                    ms: 10,
                    periodic: true,
                    tick: 17,
                },
            );
        });
        assert_eq!(dartforge_native_DartForge_Timer_tick(42), 17);
        EVENTS.with(|e| {
            e.borrow_mut().active.remove(&42);
        });
        assert_eq!(dartforge_native_DartForge_Timer_tick(42), 0);
        EVENTS.with(|e| {
            e.replace(previous);
        });
    }
}

#[cfg(test)]
mod tests_native_dispatcher_roots {
    use super::*;
    thread_local! {
        static ACTION: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
        static REPLACEMENT: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
    }

    extern "C" fn callback(closure: i64) -> i64 {
        match ACTION.with(|action| action.get()) {
            0 => replace_native_event_dispatcher(None),
            1 => {
                let replacement =
                    HEAP.with(|heap| heap.borrow_mut().new_closure(456, (0, false), 0, 0));
                replace_native_event_dispatcher(Some(replacement));
                REPLACEMENT.with(|value| value.set(replacement));
            }
            2 => QUEUE.with(|queue| native_pump_detach(queue)),
            3 => dartforge_exception_throw(closure, 3),
            _ => unreachable!(),
        }
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            heap.collect();
            assert!(
                heap.is_live_object(closure),
                "active dispatcher lost its root"
            );
        });
        0
    }

    fn verify(action: u8, arc: bool) {
        let previous_heap = HEAP.with(|heap| heap.replace(Heap::new(true)));
        let previous_events = EVENTS.with(|events| events.replace(Events::default()));
        let previous_enabled = NATIVE_PUMP_ENABLED.with(|enabled| enabled.replace(true));
        let previous_ready = NATIVE_PUMP_DISPATCH_READY.with(|ready| ready.replace(true));
        let closure = HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            if arc {
                heap.enable_arc();
            }
            heap.new_closure(123, (0, false), 0, 0)
        });
        replace_native_event_dispatcher(Some(closure));
        ACTION.with(|value| value.set(action));
        assert!(dispatch_native_events(callback));
        if action == 3 {
            assert_eq!(dartforge_exception_pending(), 1);
            replace_native_event_dispatcher(None);
            HEAP.with(|heap| {
                let mut heap = heap.borrow_mut();
                heap.collect();
                assert!(
                    heap.is_live_object(closure),
                    "pending exception lost its owner"
                );
            });
            dartforge_exception_clear();
        }
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            heap.collect();
            assert!(!heap.is_live_object(closure));
            if action == 1 {
                let replacement = REPLACEMENT.with(|value| value.get());
                assert!(heap.is_live_object(replacement));
            }
        });
        replace_native_event_dispatcher(None);
        assert!(
            !dispatch_native_events(callback),
            "dispatcher ran without new native work"
        );
        NATIVE_PUMP_ENABLED.with(|enabled| enabled.set(previous_enabled));
        NATIVE_PUMP_DISPATCH_READY.with(|ready| ready.set(previous_ready));
        EVENTS.with(|events| {
            events.replace(previous_events);
        });
        HEAP.with(|heap| {
            heap.replace(previous_heap);
        });
    }

    #[test]
    fn self_clear_preserves_active_root_in_tracing_and_arc() {
        verify(0, false);
        verify(0, true);
    }
    #[test]
    fn self_replace_preserves_both_lifetimes() {
        verify(1, false);
        verify(1, true);
    }
    #[test]
    fn disable_clears_registration_after_active_callback() {
        verify(2, false);
        verify(2, true);
    }
    #[test]
    fn exception_survives_registration_cleanup() {
        verify(3, false);
        verify(3, true);
    }
    #[test]
    fn foreign_owner_cannot_register_or_clear() {
        let (supported, set, clear) = std::thread::spawn(|| {
            (
                dartforge_native_DartForge_native_pump_dispatcher_supported(),
                dartforge_native_DartForge_native_pump_set_dispatcher(0),
                dartforge_native_DartForge_native_pump_clear_dispatcher(),
            )
        })
        .join()
        .unwrap();
        assert_eq!(supported, 0);
        let expected = if cfg!(target_os = "macos") { -1 } else { 0 };
        assert_eq!(set, expected);
        assert_eq!(clear, expected);
    }
}

#[cfg(test)]
mod tests_event_deadline_snapshot {
    use super::*;

    struct Snapshot {
        events: Events,
        heap: Heap,
        queues: Queues,
        isolate: Option<IsolateState>,
        enabled: bool,
        ready: bool,
    }
    impl Snapshot {
        fn new() -> Self {
            Self {
                events: EVENTS.with(|state| state.replace(Events::default())),
                heap: HEAP.with(|state| state.replace(Heap::new(true))),
                queues: QUEUE.with(|queue| std::mem::take(&mut *queue.messages.lock().unwrap())),
                isolate: ISOLATE.with(|state| state.replace(None)),
                enabled: NATIVE_PUMP_ENABLED.with(|state| state.replace(false)),
                ready: NATIVE_PUMP_DISPATCH_READY.with(|state| state.replace(false)),
            }
        }
    }
    impl Drop for Snapshot {
        fn drop(&mut self) {
            EVENTS.with(|state| {
                state.replace(std::mem::take(&mut self.events));
            });
            HEAP.with(|state| std::mem::swap(&mut *state.borrow_mut(), &mut self.heap));
            QUEUE.with(|queue| {
                std::mem::swap(&mut *queue.messages.lock().unwrap(), &mut self.queues)
            });
            ISOLATE.with(|state| {
                state.replace(self.isolate.take());
            });
            NATIVE_PUMP_ENABLED.with(|state| state.set(self.enabled));
            NATIVE_PUMP_DISPATCH_READY.with(|state| state.set(self.ready));
        }
    }
    fn active(events: &mut Events, id: i64, deadline: i64) {
        events.queue.insert((deadline, id), id);
        events.active.insert(
            id,
            LoopTimer {
                closure: 0,
                root: 0,
                ms: 0,
                periodic: false,
                tick: 0,
            },
        );
    }

    #[test]
    fn active_deadlines_use_submillisecond_relative_clock_and_clean_cancellations() {
        let start = crate::clock::Instant::now();
        let mut events = Events {
            start: Some(start),
            ..Events::default()
        };
        events.queue.insert((1, 90), 90); // Stale canceled timer before the live frontier.
        active(&mut events, 1, 20);
        assert_eq!(
            events.timer_delay_micros(start + std::time::Duration::from_micros(10_750)),
            9_250
        );
        assert!(!events.queue.contains_key(&(1, 90)));
        assert_eq!(
            events.timer_delay_micros(start + std::time::Duration::from_millis(20)),
            0
        );
        events.active.clear();
        assert_eq!(events.timer_delay_micros(start), -1);
        assert!(events.queue.is_empty());
    }

    #[test]
    fn fractional_microsecond_future_is_positive_and_large_deadlines_saturate() {
        let start = crate::clock::Instant::now();
        let mut events = Events {
            start: Some(start),
            ..Events::default()
        };
        active(&mut events, 1, 1);
        assert_eq!(
            events.timer_delay_micros(start + std::time::Duration::from_nanos(999_999)),
            1
        );
        events.queue.clear();
        active(&mut events, 2, i64::MAX);
        assert_eq!(events.timer_delay_micros(start), i64::MAX);
    }

    #[test]
    fn queued_work_overrides_future_timers_without_consuming_it() {
        let _snapshot = Snapshot::new();
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), -1);
        EVENTS.with(|events| {
            let mut events = events.borrow_mut();
            events.start = Some(crate::clock::Instant::now());
            active(&mut events, 1, 10_000);
            events.immediates.push_back((0, 0));
        });
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
        EVENTS.with(|events| {
            assert_eq!(events.borrow_mut().immediates.pop_front(), Some((0, 0)));
        });
        QUEUE.with(|queue| {
            queue.messages.lock().unwrap().normal.push_back(Message {
                port: 0,
                graph: Graph::null_val(),
                owners: vec![],
                arrival: crate::clock::Instant::now(),
            })
        });
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
        QUEUE.with(|queue| {
            queue.messages.lock().unwrap().normal.clear();
        });
        QUEUE.with(|queue| {
            queue
                .messages
                .lock()
                .unwrap()
                .control
                .push_back(Graph::null_val())
        });
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
        QUEUE.with(|queue| {
            queue.messages.lock().unwrap().control.clear();
        });
        let closure = HEAP.with(|heap| heap.borrow_mut().new_closure(123, (0, false), 0, 0));
        HEAP.with(|heap| heap.borrow_mut().add_ready_finalization(closure));
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
        assert!(!HEAP.with(|heap| heap.borrow().ready_finalizations.is_empty()));
    }

    #[test]
    fn only_dispatchable_native_work_is_ready_and_paused_owner_promises_nothing() {
        let _snapshot = Snapshot::new();
        NATIVE_PUMP_DISPATCH_READY.with(|state| state.set(true));
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), -1);
        NATIVE_PUMP_ENABLED.with(|state| state.set(true));
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), -1);
        EVENTS.with(|events| {
            events.borrow_mut().native_dispatcher = Some((0, 0));
        });
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
        assert!(NATIVE_PUMP_DISPATCH_READY.with(|state| state.get()));
        ISOLATE.with(|state| {
            state.replace(Some(IsolateState {
                control: 0,
                pause: 0,
                termination: 0,
                errors_fatal: true,
                pauses: vec![1],
                exit_listeners: Listeners::default(),
                error_listeners: Listeners::default(),
                shut_down: false,
                shut_down_now: false,
                before_next_event: Default::default(),
            }));
        });
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), -1);
        HEAP.with(|heap| heap.borrow_mut().gc_policy_request_idle());
        let collections = HEAP.with(|heap| heap.borrow().stats().collections);
        assert!(!collect_at_event_idle_boundary());
        assert_eq!(
            HEAP.with(|heap| heap.borrow().stats().collections),
            collections
        );
    }
    thread_local! {
        static EXECUTED: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
    }

    extern "C" fn observe_microtask(closure: i64) -> i64 {
        assert!(EVENTS.with(|events| events.borrow().immediates.is_empty()));
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
        EXECUTED.with(|executed| executed.borrow_mut().push(closure));
        0
    }

    extern "C" fn observe_order(closure: i64) -> i64 {
        EXECUTED.with(|executed| executed.borrow_mut().push(closure));
        0
    }

    #[test]
    fn actual_sdk_microtask_drain_reports_ready_and_restores_on_return_and_unwind() {
        let _snapshot = Snapshot::new();
        EXECUTED.with(|executed| executed.borrow_mut().clear());
        let registered = LIVE_REGISTERED.with(|registered| registered.get());
        let closure = HEAP.with(|heap| heap.borrow_mut().new_closure(123, (0, false), 0, 0));
        dartforge_native_DartForge_scheduleImmediate(closure);
        dartforge_event_loop(observe_microtask);
        if !registered {
            remove_live_isolate();
        }
        EXECUTED.with(|executed| assert_eq!(&*executed.borrow(), &[closure]));
        assert!(!MICROTASK_DRAIN_ACTIVE.with(|active| active.get()));
        assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), -1);
        assert!(
            std::panic::catch_unwind(|| {
                let _guard = MicrotaskDrainGuard::enter();
                assert_eq!(dartforge_native_DartForge_event_next_deadline_micros(), 0);
                panic!("Expected microtask guard unwind");
            })
            .is_err()
        );
        assert!(!MICROTASK_DRAIN_ACTIVE.with(|active| active.get()));
    }

    #[test]
    fn idle_collection_expiry_wakes_before_timer_and_runs_generated_finalizer_first() {
        let _snapshot = Snapshot::new();
        HEAP.with(|heap| {
            heap.replace(Heap::new(false));
        });
        EXECUTED.with(|executed| executed.borrow_mut().clear());
        let registered = LIVE_REGISTERED.with(|registered| registered.get());
        let (action, timer) = HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            let owner = heap.new_object(1234, &[]);
            heap.set_global_root(42, owner);
            let value = heap.new_object(1235, &[]);
            let action = heap.new_closure(123, (0, false), 0, 0);
            heap.add_attachment(crate::heap::FinalizerAttachment {
                owner,
                value,
                detach: 0,
                action: crate::heap::FinalizerAction::Dart(action),
            });
            let timer = heap.new_closure(456, (0, false), 0, 0);
            (action, timer)
        });
        dartforge_native_DartForge_Timer_new(100, timer, 0);
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            assert_eq!(
                heap.gc_policy_defer(std::time::Duration::from_millis(20), 1024),
                1
            );
            heap.gc_policy_request_idle();
        });
        let policy = gc_policy_idle_deadline().unwrap();
        let timer_due = EVENTS.with(|events| {
            let mut events = events.borrow_mut();
            let (deadline, _, _) = events.next_active_timer().unwrap();
            events.timer_instant(deadline).unwrap()
        });
        assert_eq!(event_wait_deadline(Some(timer_due)), Some(policy));
        dartforge_event_loop(observe_order);
        if !registered {
            remove_live_isolate();
        }
        EXECUTED.with(|executed| assert_eq!(&*executed.borrow(), &[action, timer]));
        assert!(HEAP.with(|heap| heap.borrow().ready_finalizations.is_empty()));
        assert!(gc_policy_idle_deadline().is_none());
    }
}
