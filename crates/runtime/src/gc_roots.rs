// Native runtime: the collector's root protocol (frames, globals, collection).

/// Runs `f` with `handles` rooted in a temporary frame (G6).
///
/// For an extern that allocates more than once: the first object is only
/// referenced by a Rust variable while the second one is allocated, and that
/// allocation may collect. The frame is the same protocol as generated code's.
fn with_roots<R>(handles: &[i64], f: impl FnOnce() -> R) -> R {
    let frame = HEAP.with(|h| {
        let mut h = h.borrow_mut();
        let frame = h.push_frame_with_slots(handles.len());
        for (i, &x) in handles.iter().enumerate() {
            h.set_root(frame, i, x);
        }
        frame
    });
    let r = f();
    HEAP.with(|h| h.borrow_mut().pop_frame(frame));
    r
}

/// The address of the current thread's context (`heap::Context`): the pending
/// exception and the top of the shadow stack, which generated code reads and writes
/// without a call.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_context() -> *const crate::heap::Context {
    crate::heap::CONTEXT.with(|c| {
        if c.tables.get().is_null() {
            c.tables
                .set(crate::heap::TABLES.with(|t| std::ptr::from_ref(t)));
        }
        if c.stack_floor.get() == 0 {
            let (limit, enough) = thread_stack();
            set_stack_limit(c, limit);
            c.enough_stack.set(enough);
            if c.areas.get().is_null() {
                c.areas.set(empty_area_table());
            }
            #[cfg(target_arch = "wasm32")]
            if c.empties.get().is_null() {
                // SAFETY: the empty object lives for the whole process.
                c.empties
                    .set(unsafe { &raw const (*crate::heap::empty_object()).header });
            }
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            publish_in_tsd(c);
            #[cfg(target_arch = "wasm32")]
            WASM_CONTEXT.store(
                std::ptr::from_ref(c).cast_mut(),
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        c as *const crate::heap::Context
    })
}

/// WebAssembly: the address of the module's only context, which the production
/// prologue loads instead of calling [`dartforge_context`]
/// (`sdk_module::context_in_wasm_global`). `dartforge_init` publishes it before
/// any generated code runs, and it never changes: a module has one thread.
#[cfg(target_arch = "wasm32")]
#[unsafe(export_name = "dartforge_wasm_context")]
pub static WASM_CONTEXT: std::sync::atomic::AtomicPtr<crate::heap::Context> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// The first `dartforge_context` of each thread also puts the address of the
/// context in the `pthread` key slot that the production prologue reads directly
/// (`heap::dartforge_context_slot`). The key is created once per process; the slot
/// offset is published only after the key exists. The prologue reads the slot
/// without a null check (`sdk_module::context_in_tsd`), so the runtime calls
/// `dartforge_context` before any generated code of a thread (`dartforge_init`,
/// `run_isolate`) and a thread that cannot publish its context is fatal here.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[allow(unsafe_code)]
fn publish_in_tsd(c: &crate::heap::Context) {
    use std::sync::atomic::Ordering;
    unsafe extern "C" {
        fn pthread_key_create(key: *mut usize, destructor: Option<extern "C" fn(*mut u8)>) -> i32;
        fn pthread_setspecific(key: usize, value: *const crate::heap::Context) -> i32;
    }
    static KEY: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    let key = *KEY.get_or_init(|| {
        let mut key = 0usize;
        // SAFETY: a local `pthread_key_t` (`unsigned long` on Darwin), no destructor.
        (unsafe { pthread_key_create(&mut key, None) } == 0).then_some(key)
    });
    // Without a key (the process ran out of them: 512 per process on Darwin) a
    // prologue would read slot 0 (`pthread_self`) as the context; without the
    // slot value it would read null. Neither happens in practice; both abort,
    // before any Dart code of the thread.
    let Some(key) = key else {
        fatal_context(
            "pthread_key_create failed: no thread-specific key left for the Dart context",
        );
    };
    // SAFETY: the key exists; the value is the address of this thread's context,
    // which does not change while the thread lives.
    if unsafe { pthread_setspecific(key, c) } != 0 {
        fatal_context(
            "pthread_setspecific failed: the Dart context of this thread could not be published",
        );
    }
    crate::heap::dartforge_context_slot.store(key * 8, Ordering::Release);
}

/// Ends the process with `message` on stderr: the context of this thread could
/// not be published for the generated prologue ([`publish_in_tsd`]).
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn fatal_context(message: &str) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = writeln!(std::io::stderr().lock(), "error: {message}");
    std::process::abort()
}

/// The stack Dart code may use on one thread: that of the main thread
/// ([`crate::layout::PROGRAM_STACK`]). An isolate thread reserves more ([`crate::isolates`], 64 MiB) as room
/// for the runtime, not for deeper Dart recursion: an unbounded recursion on it
/// went 2 million frames deep, and unwinding them by tables (`--exceptions
/// tables`) took 2.9 s. The VM gives every Dart thread, the main isolate's
/// included, 1 MiB (`OSThread::GetMaxStackSize`, `128 * kWordSize * KB`) minus
/// up to 128 KiB of headroom, and throws at about 58 thousand frames of a simple
/// recursion; frames here are larger (the roots frame), so the budget stays
/// above the VM's rather than risk a recursion the VM accepts.
const DART_STACK: usize = crate::layout::PROGRAM_STACK;

/// The limit of the main thread's stack in the system's resource limits.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[repr(C)]
struct ResourceLimit {
    soft: u64,
    hard: u64,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
const RLIMIT_STACK: i32 = 3;

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[allow(unsafe_code)]
unsafe extern "C" {
    fn getrlimit(resource: i32, limit: *mut ResourceLimit) -> i32;
    #[cfg(target_os = "linux")]
    fn setrlimit(resource: i32, limit: *const ResourceLimit) -> i32;
}

/// The soft limit that this process found, when [`raise_stack_limit`] changed it.
#[cfg(target_os = "linux")]
static FOUND_STACK_LIMIT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The top and the size of the main thread's stack after [`raise_stack_limit`]. On
/// macOS `pthread_get_stacksize_np` goes on with the size from before; on Linux the
/// top is that of the frame that raised it.
#[cfg(any(target_os = "linux", target_os = "macos"))]
static RAISED_STACK: [std::sync::atomic::AtomicUsize; 2] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; 2];

/// The main thread has the stack of the soft limit of the process, 8 MiB by default:
/// the program raises it to [`crate::layout::PROGRAM_STACK`] when it starts. A
/// smaller limit was somebody's choice, and stays.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[allow(unsafe_code)]
pub fn raise_stack_limit() {
    const DEFAULT: u64 = 8 * 1024 * 1024;
    // macOS takes a little from the 8 MiB.
    const ROUNDING: u64 = 64 * 1024;
    let mut limit = ResourceLimit { soft: 0, hard: 0 };
    // SAFETY: a local structure with the layout of `struct rlimit` in 64 bits.
    if unsafe { getrlimit(RLIMIT_STACK, &mut limit) } != 0 {
        return;
    }
    let wanted = (crate::layout::PROGRAM_STACK as u64).min(limit.hard);
    if limit.soft + ROUNDING < DEFAULT || limit.soft >= wanted {
        return;
    }
    if let Some(top) = extend_stack(&limit, wanted) {
        for (place, value) in RAISED_STACK.iter().zip([top, wanted as usize]) {
            place.store(value, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// Linux reads the limit when the stack grows, and keeps at least 128 MiB below its
/// top free of mappings. Returns the top.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn extend_stack(limit: &ResourceLimit, wanted: u64) -> Option<usize> {
    let raised = ResourceLimit {
        soft: wanted,
        hard: limit.hard,
    };
    // SAFETY: a local structure with the layout of `struct rlimit` in 64 bits.
    if unsafe { setrlimit(RLIMIT_STACK, &raised) } != 0 {
        return None;
    }
    FOUND_STACK_LIMIT.store(limit.soft, std::sync::atomic::Ordering::Relaxed);
    Some(std::ptr::from_ref(limit) as usize)
}

/// macOS sets aside 64 MiB below the top of the stack and leaves what is below the
/// soft limit without access: the part that the program wants gets it here. The
/// limit stays, for the processes that this one starts: a child made by the thread
/// of an isolate cannot lower it back. Returns the top.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn extend_stack(limit: &ResourceLimit, wanted: u64) -> Option<usize> {
    const BASIC_INFO_64: i32 = 9;
    const READ_WRITE: i32 = 3;
    unsafe extern "C" {
        static mach_task_self_: u32;
        fn mach_vm_region(
            task: u32,
            address: *mut u64,
            size: *mut u64,
            flavor: i32,
            info: *mut i32,
            count: *mut u32,
            object: *mut u32,
        ) -> i32;
        fn mprotect(address: *mut u8, size: usize, protection: i32) -> i32;
    }
    // The thread of the JIT is not the main one, and has its own stack.
    let (low, top) = stack_bounds().filter(|(low, high)| (high - low) as u64 == limit.soft)?;
    let bottom = top - wanted as usize;
    // `struct vm_region_basic_info_64`: the protection and the greatest one come first.
    let (mut address, mut size, mut info, mut count, mut object) =
        (bottom as u64, 0u64, [0i32; 9], 9u32, 0u32);
    // SAFETY: local variables, with the size of `info` in `count`.
    let found = unsafe {
        mach_vm_region(
            mach_task_self_,
            &mut address,
            &mut size,
            BASIC_INFO_64,
            info.as_mut_ptr(),
            &mut count,
            &mut object,
        )
    };
    let reserved = found == 0
        && address <= bottom as u64
        && address + size >= low as u64
        && info[0] == 0
        && info[1] & READ_WRITE == READ_WRITE;
    // SAFETY: the pages between the wanted bottom and the accessible part of the
    // stack are the ones that the system reserved for it, still without access.
    (reserved && unsafe { mprotect(bottom as *mut u8, low - bottom, READ_WRITE) } == 0)
        .then_some(top)
}

/// In the child of a `fork`, before it becomes another program: that one gets the
/// limit that this process found. Not when the main thread made the `fork` with more
/// of its stack in use, or almost: the child still runs there.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
pub fn restore_stack_limit() {
    let found = FOUND_STACK_LIMIT.load(std::sync::atomic::Ordering::Relaxed);
    let mut limit = ResourceLimit { soft: 0, hard: 0 };
    let [top, size] = [0, 1].map(|k| RAISED_STACK[k].load(std::sync::atomic::Ordering::Relaxed));
    let used = top.wrapping_sub(std::ptr::from_ref(&limit) as usize);
    if used < size && used as u64 + (1 << 20) > found {
        return;
    }
    // SAFETY: system calls that are safe after a `fork`, with a local structure.
    unsafe {
        if found != 0 && getrlimit(RLIMIT_STACK, &mut limit) == 0 {
            limit.soft = found;
            setrlimit(RLIMIT_STACK, &limit);
        }
    }
}

/// The lowest address Dart code on the current thread may use: the bottom of the
/// stack plus the [`crate::layout::STACK_SLACK`], and no more than [`DART_STACK`] below its top;
/// 1 when the system does not tell (no check). With it, the room in which any frame
/// is taken to fit ([`dartforge_stack_room`]): half of what is above that address.
fn thread_stack() -> (usize, usize) {
    // The `slack` sabotage (D8, docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md §7.3):
    // without slack, building and throwing the `StackOverflowError` overflows the
    // stack. (4 KiB were not enough on Windows x86-64, but they are for the code
    // with roots by maps on macOS arm64.)
    let slack = if crate::heap::sabotage("slack") {
        0
    } else {
        crate::layout::STACK_SLACK
    };
    match stack_bounds() {
        Some((low, high)) if low != 0 => {
            let limit = (low + slack).max(high.saturating_sub(DART_STACK));
            (limit, high.saturating_sub(limit) / 2)
        }
        _ => (1, 0),
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn stack_bounds() -> Option<(usize, usize)> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadStackLimits(low: *mut usize, high: *mut usize);
    }
    let (mut low, mut high) = (0usize, 0usize);
    // SAFETY: two pointers to local `usize`s.
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
    Some((low, high))
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn stack_bounds() -> Option<(usize, usize)> {
    // `pthread_attr_t` has 56 bytes on glibc x86-64 and 64 on aarch64.
    #[repr(C, align(8))]
    struct PthreadAttr([u8; 64]);
    unsafe extern "C" {
        fn pthread_self() -> usize;
        fn pthread_getattr_np(t: usize, a: *mut PthreadAttr) -> i32;
        fn pthread_attr_getstack(
            a: *const PthreadAttr,
            address: *mut usize,
            size: *mut usize,
        ) -> i32;
        fn pthread_attr_destroy(a: *mut PthreadAttr) -> i32;
    }
    let mut a = PthreadAttr([0; 64]);
    let (mut address, mut size) = (0usize, 0usize);
    // SAFETY: local attributes, initialized by `pthread_getattr_np` and destroyed
    // at the end.
    unsafe {
        if pthread_getattr_np(pthread_self(), &mut a) != 0 {
            return None;
        }
        let ok = pthread_attr_getstack(&a, &mut address, &mut size) == 0;
        pthread_attr_destroy(&mut a);
        ok.then(|| (address, address.saturating_add(size)))
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn stack_bounds() -> Option<(usize, usize)> {
    unsafe extern "C" {
        fn pthread_self() -> usize;
        fn pthread_get_stackaddr_np(t: usize) -> usize;
        fn pthread_get_stacksize_np(t: usize) -> usize;
    }
    // SAFETY: queries about the current thread; the address is the top of the stack.
    unsafe {
        let t = pthread_self();
        let high = pthread_get_stackaddr_np(t);
        let [top, raised] =
            [0, 1].map(|k| RAISED_STACK[k].load(std::sync::atomic::Ordering::Relaxed));
        let size = if high == top {
            raised
        } else {
            pthread_get_stacksize_np(t)
        };
        Some((high.saturating_sub(size), high))
    }
}

/// The linear-memory stack of a WebAssembly module: the bounds `wasm-ld` defines
/// around the `-z stack-size` region (`linker_wasm.rs`). The stack check of the
/// generated code compares LLVM's `__stack_pointer` with the limit below it.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
fn stack_bounds() -> Option<(usize, usize)> {
    unsafe extern "C" {
        static __stack_low: u8;
        static __stack_high: u8;
    }
    // SAFETY: symbols the linker defines; only their addresses are taken.
    let (low, high) = unsafe {
        (
            &raw const __stack_low as usize,
            &raw const __stack_high as usize,
        )
    };
    (low < high).then_some((low, high))
}

#[cfg(not(any(
    windows,
    target_os = "linux",
    target_os = "macos",
    target_arch = "wasm32"
)))]
fn stack_bounds() -> Option<(usize, usize)> {
    None
}

/// Sets the limit that the prologues of this thread compare with. A request stays in
/// its place: whoever makes one writes it before the limit ([`request_interrupt`]),
/// and it is read here after the limit, in the single order of `SeqCst`. So either
/// this thread sees the request, or the other one writes the limit last.
fn set_stack_limit(c: &crate::heap::Context, limit: usize) {
    use std::sync::atomic::Ordering::SeqCst;
    c.stack_floor.set(limit);
    c.stack_limit.store(limit, SeqCst);
    if cfg!(not(target_arch = "wasm32")) && c.interrupt.load(SeqCst) != 0 {
        c.stack_limit.store(crate::heap::STACK_REQUEST, SeqCst);
    }
}

/// Asks the thread of `context` to serve its control queue, from any thread: the next
/// iteration of a loop finds the request in `Context::interrupt`, and the next
/// prologue finds it in `Context::stack_limit`.
///
/// # Safety
/// `context` is that of a live thread.
#[allow(unsafe_code)]
unsafe fn request_interrupt(context: *const crate::heap::Context) {
    use std::sync::atomic::Ordering::SeqCst;
    // SAFETY: references to the two atomics alone; the rest of the context belongs to
    // its thread.
    let (interrupt, limit) = unsafe { (&(*context).interrupt, &(*context).stack_limit) };
    interrupt.store(1, SeqCst);
    // A WebAssembly module has a single isolate, without requests.
    if cfg!(not(target_arch = "wasm32")) {
        limit.store(crate::heap::STACK_REQUEST, SeqCst);
    }
}

/// The prologue may have found a request instead of the end of the stack: serves it, as
/// [`dartforge_safepoint`] does in a loop, and returns whether the isolate unwinds.
/// `None` at the end of the stack, which comes before the request, as in the VM
/// (`DRT_InterruptOrStackOverflow`).
///
/// It neither allocates in the heap nor runs Dart code ([`handle_control_message`] reads
/// the message where it is): the references that the function received are in no frame
/// yet, nor are those of a caller that takes the call for one that does not collect
/// (`Heap::defer_collection`).
fn serve_request_at_entry() -> Option<u8> {
    let (limit, floor) = crate::heap::CONTEXT.with(|c| {
        (
            c.stack_limit.load(std::sync::atomic::Ordering::Relaxed),
            c.stack_floor.get(),
        )
    });
    let here = std::ptr::from_ref(&limit) as usize;
    if limit != crate::heap::STACK_REQUEST || here < floor {
        return None;
    }
    let unwinding = unwinding_now();
    // Also when there is nothing to serve, or nobody to serve it: the limit goes back.
    clear_interrupt_request();
    dartforge_safepoint();
    Some(u8::from(!unwinding && unwinding_now()))
}

/// A function's prologue found the frame below the stack limit
/// (`Context::stack_limit`; on WebAssembly also the engine stack budget). With a
/// request for the isolate, serves it. Otherwise
/// throws the SDK's `StackOverflowError`, and the function returns with the
/// pending exception, as after a call that threw. The limit is disabled while
/// the error is built (the stack trace and the allocation use the slack; the
/// engine budget gets its reserve) and enabled again afterwards. Returns 0 when the
/// function goes on.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_stack_overflow() -> u8 {
    if let Some(unwinds) = serve_request_at_entry() {
        return unwinds;
    }
    #[cfg(target_arch = "wasm32")]
    ENGINE_BUDGET.fetch_add(ENGINE_RESERVE, std::sync::atomic::Ordering::Relaxed);
    let limit = crate::heap::CONTEXT.with(|c| {
        let limit = c.stack_floor.get();
        set_stack_limit(c, 1);
        limit
    });
    // No collection while the error is built and thrown: the callers on the
    // stack may hold live references outside their roots frames across a call
    // the emitter proved non-collecting, and the overflow is the only
    // allocation such a call can reach.
    HEAP.with(|heap| heap.borrow_mut().defer_collection(true));
    let error = dartforge_stack_overflow_error_new();
    if dartforge_exception_pending() == 0 {
        with_roots(&[error], || dartforge_exception_throw(error, 3));
    }
    HEAP.with(|heap| heap.borrow_mut().defer_collection(false));
    crate::heap::CONTEXT.with(|c| set_stack_limit(c, limit));
    #[cfg(target_arch = "wasm32")]
    ENGINE_BUDGET.fetch_sub(ENGINE_RESERVE, std::sync::atomic::Ordering::Relaxed);
    1
}

/// Is there room on the stack for a frame of up to `frame` bytes? The entry of a
/// function whose frame the slack may not hold asks before the body takes it
/// (`llvm/mod.rs`, `emit_large_frame_entry`). `frame` is an estimate, often many
/// times the real one, so it refuses nothing while half of the stack of this thread
/// is left (`Context::enough_stack`): a program that fits must not fail because of
/// the estimate. Of the 16 MiB of [`DART_STACK`], a frame that really takes more than
/// that half has over 340 thousand references alive at once.
/// With a request for the isolate the answer is no: [`dartforge_stack_overflow`] serves
/// it, and the entry asks again.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_stack_room(frame: i64) -> i64 {
    let (limit, enough) = crate::heap::CONTEXT.with(|c| {
        (
            c.stack_limit.load(std::sync::atomic::Ordering::Relaxed),
            c.enough_stack.get(),
        )
    });
    let here = std::ptr::from_ref(&limit) as usize;
    let room = here.checked_sub(limit);
    i64::from(room.is_some_and(|room| room >= (frame as usize).min(enough)))
}

/// Current value of a program `Ref` global, kept as a permanent root.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_gc_global_root(id: i64, handle: i64) {
    HEAP.with(|heap| heap.borrow_mut().set_global_root(id, handle));
}
/// Marks a canonical value (constant, enum value, `const` global) as permanent and
/// immutable: a message within the same isolate passes it by identity
/// (`ports.rs`). The value is already a global root of the caller.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_mark_permanent(handle: i64) {
    HEAP.with(|heap| heap.borrow_mut().mark_permanent(handle));
}
/// Marks the canonical constant `handle`, produced by the generated getter at
/// address `getter` (see `Heap::mark_constant`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_mark_constant(handle: i64, getter: i64) {
    HEAP.with(|heap| heap.borrow_mut().mark_constant(handle, getter as usize));
}
/// The canonical form of a constant's value, before the getter stores it: the
/// built string (`const s = 'a${'b'}'`) becomes the canonical literal with the same
/// content, like the VM's constant canonicalization.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_canonical_constant(handle: i64) -> i64 {
    HEAP.with(|heap| heap.borrow_mut().canonical_constant(handle))
}
/// Allows an explicit collection in tests and future maintenance routines.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_gc_collect() {
    HEAP.with(|heap| heap.borrow_mut().collect());
}

// ---------------------------------------------------------------------------
// The isolate's globals area.
//
// Dart statics (and the caches of call sites by selector) are per isolate, like
// the VM's *field table*: each compiled module describes its slots (`@df.area`:
// `[key, n, name_0…name_{n-1}]`, with hashes; in the production executable, which
// does not reload, only `[key, -n]`) and each isolate — a thread — has one zeroed
// area per module, created on first access. The `Ref` globals are roots through
// the slot's address (`dartforge_gc_global_root`).
//
// On a reload (JIT), the new module has another descriptor with the same key. The
// new generation is emitted with the live one's layout (`emit_reloadable_ir`):
// the slots that remain keep their index and the new ones come after, so both
// generations use the SAME area — which grows in place (the capacity is reserved
// with slack) — and old code that still runs (a suspended `async` frame, a closure
// created earlier) sees the same statics as the new code. A descriptor that does
// not extend the layout (a module emitted without the previous layout) gets a new
// area, with the values of the remaining slots, by name; the selector caches (a
// name with `CACHE_BIT`, one pair per call site, named after the function and
// the position) restart zeroed, and every publication zeroes them
// (`empty_area_caches`).
//
// An area's memory is never freed while the isolate lives: a frame may keep its
// address (the `%area` at the start of the function). Growing beyond the capacity
// copies into another allocation and retires the old one.

/// A module's area in this isolate.
struct GlobalsArea {
    /// The descriptors (the module's generations) that use this area.
    descriptors: Vec<usize>,
    key: i64,
    /// The names of the longest layout seen (that of the newest generation).
    names: Vec<i64>,
    slots: Vec<i64>,
}

impl Drop for GlobalsArea {
    /// The collector must not read the slots of a freed area: forget them (the
    /// heap of the thread may already be gone at thread exit, then nothing
    /// collects anymore).
    fn drop(&mut self) {
        let p = self.slots.as_ptr();
        let _ = HEAP.try_with(|heap| {
            if let Ok(mut heap) = heap.try_borrow_mut() {
                heap.forget_area_roots(p);
            }
        });
    }
}

thread_local! {
    static AREAS: RefCell<Vec<GlobalsArea>> = const { RefCell::new(Vec::new()) };
    /// The allocations that stopped being an area's (see above).
    static RETIRED_AREAS: RefCell<Vec<Vec<i64>>> = const { RefCell::new(Vec::new()) };
    /// The last requested descriptor and its area (the fast path).
    static LAST_AREA: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    /// The table by module id that the `Context` points to (`areas`, `n_areas`).
    static AREA_TABLE: RefCell<Vec<*mut i64>> = const { RefCell::new(Vec::new()) };
}

/// The table of a thread without areas yet: the production `@df.get_area` reads
/// an entry below `AREA_CAPACITY` without the bound and finds null. Atomic words
/// (never written) so that the table is zero-fill memory, not 32 KiB of the
/// executable's constants.
#[cfg(not(target_arch = "wasm32"))]
static EMPTY_AREA_TABLE: [std::sync::atomic::AtomicUsize; crate::layout::context::AREA_CAPACITY] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; crate::layout::context::AREA_CAPACITY];

/// The address of [`EMPTY_AREA_TABLE`].
#[cfg(not(target_arch = "wasm32"))]
fn empty_area_table() -> *mut *mut i64 {
    EMPTY_AREA_TABLE.as_ptr().cast_mut().cast()
}

/// The empty area table of WebAssembly: a zeroed allocation made once. A
/// static is not zero-fill memory there: the module's LTO sees that nothing
/// writes it and moves it into the constants, 16 KiB of zeros in the module.
#[cfg(target_arch = "wasm32")]
fn empty_area_table() -> *mut *mut i64 {
    static TABLE: std::sync::atomic::AtomicPtr<*mut i64> =
        std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
    let t = TABLE.load(std::sync::atomic::Ordering::Relaxed);
    if !t.is_null() {
        return t;
    }
    let layout = std::alloc::Layout::array::<usize>(crate::layout::context::AREA_CAPACITY)
        .expect("area table layout");
    // SAFETY: a non-zero layout; the table lives for the whole process.
    let t = unsafe { std::alloc::alloc_zeroed(layout) }.cast::<*mut i64>();
    assert!(!t.is_null(), "out of memory for the area table");
    TABLE.store(t, std::sync::atomic::Ordering::Relaxed);
    t
}

/// The next module id (`@df.area_id`), the same on every thread.
static NEXT_AREA_ID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);

/// An area changed address (reload): this thread's table is emptied and each
/// module goes through the runtime once again.
fn forget_area_table() {
    AREA_TABLE.with(|t| {
        t.borrow_mut()
            .iter_mut()
            .for_each(|p| *p = std::ptr::null_mut())
    });
    LAST_AREA.with(|u| u.set((0, 0)));
}

/// After the publication of a new generation in this isolate (with no Dart frame on
/// the stack, J02): each area keeps only the descriptor of the newest generation
/// (the last one to arrive) — that of a retired generation is an address in its
/// memory, which the JIT may free and reuse — and the retired allocations, which
/// only a `%area` of an old frame would still use, are released.
pub fn forget_previous_area_generations() {
    AREAS.with(|areas| {
        for a in areas.borrow_mut().iter_mut() {
            if let Some(&new) = a.descriptors.last() {
                a.descriptors.clear();
                a.descriptors.push(new);
            }
        }
    });
    RETIRED_AREAS.with(|x| x.borrow_mut().clear());
    forget_area_table();
}

/// A constant of the program with a slot in the live generation of a reload: one row
/// of the table of `df.prepare_constants` (`emit_native`, `llvm/refresh.rs`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantSlot {
    /// The slot of the value and the one of its flag (1: already read).
    value: i64,
    ready: i64,
    /// One of the `CONSTANT_*` kinds.
    kind: i64,
    /// The getter that makes the value; for [`CONSTANT_DELETED`], the text of the
    /// name, zero terminated.
    getter: usize,
}

/// A number or `bool`: the next read evaluates it again.
pub const CONSTANT_SCALAR: i64 = 0;
/// Any other `const`.
pub const CONSTANT_OBJECT: i64 = 1;
/// A value of an `enum`: its object stays, with the index and the fields of the new code.
pub const CONSTANT_ENUM: i64 = 2;
/// A value the `enum` no longer has: its object stays in the slot, for the code of the
/// earlier generations that is still alive.
pub const CONSTANT_DELETED: i64 = 3;
/// A constant that only the earlier generations read. It stays as it is, but its getter may
/// run a constructor of the new one: a message to another isolate copies it.
pub const CONSTANT_REPLACED: i64 = 4;
/// No constant: the getter is the function that moves the values of the variables that
/// changed their types, `() -> void`. It comes first.
pub const CONSTANT_VARIABLES: i64 = 5;

/// The constants already read take the value they have in the new generation, at the
/// end of its publication in this isolate. A constant has no state of its own, so
/// its getter runs again: contents that did not change give the same canonical
/// object (`Heap::canonical_instance`), and others a new one, while an old object that
/// is still referenced stays as it was. The values of an `enum` keep their identity
/// (they are keys and are compared with `==`), and only their contents change.
///
/// # Safety
/// `area` is the area of the program, with the slots of the `n` rows of `table`;
/// their getters are functions of the new generation, already published.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_refresh_constants(
    area: *mut i64,
    table: *const ConstantSlot,
    n: i64,
) {
    // SAFETY: guaranteed by the caller.
    let rows = unsafe { std::slice::from_raw_parts(table, usize::try_from(n).unwrap_or(0)) };
    let slot = |i: i64| area.wrapping_add(i as usize);
    let (mut read, mut deleted, mut refreshed) = (Vec::new(), Vec::new(), Vec::new());
    for row in rows {
        if row.kind == CONSTANT_VARIABLES {
            in_native_scope_if_arc(|| dart_v0(row.getter));
            continue;
        }
        let (value, ready) = (slot(row.value), slot(row.ready));
        // SAFETY: slots of the area, which only this thread writes.
        let old = unsafe {
            if *ready == 0 {
                continue;
            }
            // A constant may use any other one: none of the old ones is read again.
            if matches!(row.kind, CONSTANT_SCALAR | CONSTANT_OBJECT) {
                *ready = 0;
            }
            *value
        };
        match row.kind {
            CONSTANT_DELETED => {
                // SAFETY: a constant of the module, zero terminated.
                let name =
                    unsafe { std::ffi::CStr::from_ptr(row.getter as *const std::ffi::c_char) };
                let name = name.to_string_lossy();
                HEAP.with(|h| h.borrow_mut().delete_enum_value(old, &name));
                deleted.push(old);
            }
            CONSTANT_OBJECT => {
                HEAP.with(|h| h.borrow_mut().forget_constant(old));
                read.push((row, old));
            }
            CONSTANT_ENUM => read.push((row, old)),
            CONSTANT_REPLACED => HEAP.with(|h| h.borrow_mut().forget_constant(old)),
            _ => {}
        }
    }
    HEAP.with(|h| h.borrow_mut().rekey_constants(&deleted));
    for (row, old) in read {
        // The getter is Dart code of the program, `() -> Object`.
        if row.kind == CONSTANT_OBJECT {
            in_native_scope_if_arc(|| dart_r0(row.getter));
            continue;
        }
        let (value, ready) = (slot(row.value), slot(row.ready));
        // The getter makes another object, and the old one takes its contents. While
        // it runs, the flag's address is the root of the old one.
        dartforge_gc_global_root(ready as i64, old);
        // SAFETY: as above. The slot is emptied first: under ARC the getter would
        // release the object that is there.
        unsafe {
            *value = 0;
            *ready = 0;
        }
        in_native_scope_if_arc(|| {
            let new = dart_r0(row.getter);
            HEAP.with(|h| h.borrow_mut().take_contents(old, new));
        });
        // SAFETY: as above; the getter left the flag at 1.
        unsafe { *value = old };
        dartforge_gc_global_root(value as i64, old);
        dartforge_gc_global_root(ready as i64, 0);
        refreshed.push(old);
    }
    HEAP.with(|h| h.borrow_mut().rekey_constants(&refreshed));
}

/// The slow path of `@df.get_area`: the area (`dartforge_globals_area`) and,
/// in this thread's table, the entry for the module id (assigned now, if it does
/// not have one yet).
///
/// # Safety
/// `descriptor` as in [`dartforge_globals_area`]; `id` points to the
/// `@df.area_id` of the same module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_globals_area_id(
    descriptor: *const i64,
    id: *const std::sync::atomic::AtomicI64,
) -> *mut i64 {
    use std::sync::atomic::Ordering;
    // SAFETY: guaranteed by the caller.
    let p = unsafe { dartforge_globals_area(descriptor) };
    // SAFETY: the module's global, alive for the whole process.
    let id = unsafe { &*id };
    let mut k = id.load(Ordering::Relaxed);
    if k == 0 {
        let new = NEXT_AREA_ID.fetch_add(1, Ordering::Relaxed);
        k = match id.compare_exchange(0, new, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => new,
            Err(current) => current,
        };
    }
    let k = k as usize;
    AREA_TABLE.with(|t| {
        let mut t = t.borrow_mut();
        if t.len() <= k {
            // The production `@df.get_area` may reuse a table address it loaded
            // before this call: the first table has the whole capacity, and one that
            // grows past it leaves the old allocation alive.
            let n = (k + 16).max(crate::layout::context::AREA_CAPACITY);
            let mut grown = Vec::with_capacity(n);
            grown.extend_from_slice(&t);
            grown.resize(n, std::ptr::null_mut());
            std::mem::forget(std::mem::replace(&mut *t, grown));
        }
        t[k] = p;
        CONTEXT.with(|c| {
            c.areas.set(t.as_ptr());
            c.n_areas.set(t.len());
        });
    });
    p
}

/// How many slots an area made with `n` of them can have without a new address: code that
/// runs while a generation is published goes on with the address it has.
pub const fn area_capacity(n: usize) -> usize {
    n + n / 2 + 256
}

/// Zeroed slots for `n` names, with slack for the following generations to grow in
/// place.
fn new_slots(n: usize) -> Vec<i64> {
    let mut v = Vec::with_capacity(area_capacity(n));
    v.resize(n, 0);
    v
}

/// The globals area of `descriptor`'s module in this isolate.
///
/// # Safety
/// `descriptor` points to a module's `@df.area`: `n + 2` words (`[key, n, names…]`),
/// or `m + 3` (`[key, -n, m, slot_1…slot_m]`, the lean production one, with the
/// `m` slots that hold `Ref` globals), constant for the whole process.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_globals_area(descriptor: *const i64) -> *mut i64 {
    let d = descriptor as usize;
    let (last_one, area) = LAST_AREA.with(|u| u.get());
    if last_one == d {
        return area as *mut i64;
    }
    // SAFETY: guaranteed by the caller. The lean descriptor of the production
    // executable (`[key, -n]`, without the names) does not reload: n zeroed slots,
    // without names and without slack.
    // The lean descriptor also lists the `Ref` slots, `[key, -n, m, slot…]`:
    // the collector reads them as roots (`Heap::register_area_roots`).
    let (key, names, lean, ref_slots) = unsafe {
        let raw = *descriptor.add(1);
        if raw < 0 {
            let m = usize::try_from(*descriptor.add(2)).unwrap_or(0);
            let slots = std::slice::from_raw_parts(descriptor.add(3), m);
            (
                *descriptor,
                &[][..],
                Some(raw.unsigned_abs() as usize),
                slots,
            )
        } else {
            (
                *descriptor,
                std::slice::from_raw_parts(descriptor.add(2), raw as usize),
                None,
                &[][..],
            )
        }
    };
    let p = AREAS.with(|areas| {
        let mut areas = areas.borrow_mut();
        if let Some(a) = areas.iter_mut().find(|a| a.descriptors.contains(&d)) {
            return a.slots.as_mut_ptr();
        }
        if let Some(n) = lean {
            areas.push(GlobalsArea {
                descriptors: vec![d],
                key,
                names: Vec::new(),
                slots: vec![0; n],
            });
            let p = areas.last_mut().expect("just pushed").slots.as_mut_ptr();
            let refs: Vec<u32> = ref_slots
                .iter()
                .filter_map(|&s| u32::try_from(s).ok().filter(|&s| (s as usize) < n))
                .collect();
            // SAFETY: a lean area never grows nor moves (no reload): its slots
            // live until the thread's areas drop, which forgets them first
            // (`AreaRootsGuard`).
            HEAP.with(|heap| unsafe { heap.borrow_mut().register_area_roots(p, &refs) });
            return p;
        }
        if let Some(i) = areas.iter().position(|a| a.key == key) {
            let a = &mut areas[i];
            if names.len() >= a.names.len() && names[..a.names.len()] == a.names[..] {
                extend_area(a, names);
                a.descriptors.push(d);
                return a.slots.as_mut_ptr();
            }
            // The descriptor of a previous generation (the layout only grows): its
            // code that is still in use — a function that the reload kept (J04) —
            // only knows slots that exist with the same name at the same index.
            if names.len() < a.names.len() && a.names[..names.len()] == *names {
                a.descriptors.push(d);
                return a.slots.as_mut_ptr();
            }
            let mut old_value = areas.remove(i);
            let mut new_area = GlobalsArea {
                descriptors: vec![d],
                key,
                names: names.to_vec(),
                slots: new_slots(names.len()),
            };
            migrate_area(&old_value, &mut new_area);
            RETIRED_AREAS.with(|x| x.borrow_mut().push(std::mem::take(&mut old_value.slots)));
            areas.push(new_area);
            forget_area_table();
        } else {
            areas.push(GlobalsArea {
                descriptors: vec![d],
                key,
                names: names.to_vec(),
                slots: new_slots(names.len()),
            });
        }
        areas.last_mut().expect("just pushed").slots.as_mut_ptr()
    });
    LAST_AREA.with(|u| u.set((d, p as usize)));
    p
}

/// Extends `a` to the layout `names` (which starts with its own): in place, if it
/// fits; otherwise into a larger allocation, with the roots moved and the old one
/// retired.
fn extend_area(a: &mut GlobalsArea, names: &[i64]) {
    if names.len() > a.slots.capacity() {
        let mut larger = new_slots(names.len());
        larger[..a.slots.len()].copy_from_slice(&a.slots);
        let address = |slots: &[i64], i: usize| (&slots[i] as *const i64) as i64;
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            for i in 0..a.slots.len() {
                heap.move_global_root(address(&a.slots, i), address(&larger, i));
            }
        });
        let old_value = std::mem::replace(&mut a.slots, larger);
        RETIRED_AREAS.with(|x| x.borrow_mut().push(old_value));
        forget_area_table();
    } else {
        a.slots.resize(names.len(), 0);
    }
    a.names = names.to_vec();
}

/// The bit that marks, in the descriptor, the name of a selector cache slot (the
/// emitter's `CACHE_BIT`, `llvm/mod.rs`); 0 is the cache name of a descriptor
/// older than this mark.
const CACHE_BIT: i64 = 1 << 62;

fn is_cache(name: i64) -> bool {
    name == 0 || name & CACHE_BIT != 0
}

/// Zeroes the selector caches of every area of this isolate. The publication of a
/// generation does it with no Dart frame on the stack, after redoing the method
/// tables: the next use of each cache looks the entry up in the new table (the
/// visibility rule: new calls, also from the code of a previous generation, reach
/// the new implementation). A cache holds a class id and a code address, never a
/// heap reference.
pub fn empty_area_caches() {
    AREAS.with(|areas| {
        for a in areas.borrow_mut().iter_mut() {
            for (i, &name) in a.names.iter().enumerate() {
                if is_cache(name) && i < a.slots.len() {
                    a.slots[i] = 0;
                }
            }
        }
    });
}

/// Copies into `new_area` the slots of `old_value` with the same name and moves
/// their roots; those of the slots that disappeared are released. The caches do not
/// migrate.
fn migrate_area(old_value: &GlobalsArea, new_area: &mut GlobalsArea) {
    let address = |slots: &[i64], i: usize| (&slots[i] as *const i64) as i64;
    HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        for (i, &name) in old_value.names.iter().enumerate() {
            let dest = if is_cache(name) {
                None
            } else {
                new_area.names.iter().position(|&n| n == name)
            };
            match dest {
                Some(j) => {
                    new_area.slots[j] = old_value.slots[i];
                    heap.move_global_root(
                        address(&old_value.slots, i),
                        address(&new_area.slots, j),
                    );
                }
                None => heap.release_global_root(address(&old_value.slots, i)),
            }
        }
    });
}

/// Roots by stack maps (`--roots=maps`): a module with functions described by a
/// map registers, at startup, the image it was linked into
/// (`crate::heap::register_stack_map`; idempotent per image). Neither allocates on
/// the collector's heap nor throws.
///
/// # Safety
/// `base` is the `__ImageBase` of a loaded PE image.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_register_map(base: *const u8) {
    crate::heap::register_stack_map(base as usize);
}

/// The registration of the compact stack map of an ELF or Mach-O image
/// (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md, Stage 4): a module with functions
/// whose roots are in the map calls this at startup with the bounds of the `dfgcm`
/// section that the linker defined. Idempotent per image.
///
/// # Safety
/// `[start, end)` is the map section of a loaded image.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_register_map_section(start: *const u8, end: *const u8) {
    crate::heap::register_map_section(start as usize, end as usize);
}

/// The registration of an LLVM-format stack map of a Mach-O image (Stage 4): the
/// bounds of the `__LLVM_STACKMAPS,__llvm_stackmaps` section.
///
/// # Safety
/// `[start, end)` is the map section of a loaded image.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_register_map_llvm(start: *const u8, end: *const u8) {
    crate::heap::register_llvm_section(start as usize, end as usize);
}

/// Removes the map registered by [`dartforge_register_map_llvm`] with the same
/// `start` (the JIT, when releasing an object's memory).
///
/// # Safety
/// None: it only compares the address.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_unregister_map(start: *const u8) {
    crate::heap::unregister_map(start as usize);
}

/// The statistics that a targeted test reads at the end (§7.5, the proof that it
/// collected): writes into `out[0..4]` the current isolate's collections, the
/// native frames walked, the roots read from maps and the roots checked against the
/// shadow stack (the last three, process-wide).
///
/// # Safety
/// `out` points to four writable `u64`s.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_gc_stats(out: *mut u64) {
    if out.is_null() {
        return;
    }
    let gc_count = HEAP.with(|h| h.borrow().stats().collections);
    let (frames, roots, checked) = crate::heap::walk_counts();
    // SAFETY: the caller guarantees the four `u64`s.
    unsafe {
        *out = gc_count;
        *out.add(1) = frames;
        *out.add(2) = roots;
        *out.add(3) = checked;
    }
}

#[cfg(test)]
mod tests_gc_roots {
    use super::*;

    #[test]
    fn dart_code_gets_at_most_the_stack_of_a_program_of_a_larger_one() {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let Some((low, high)) = stack_bounds() else {
                    return;
                };
                let here = &low as *const usize as usize;
                assert!(low < here && here < high);
                let (limit, enough) = thread_stack();
                assert_eq!((limit, enough), (high - DART_STACK, DART_STACK / 2));
                assert!(limit > low + crate::layout::STACK_SLACK);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    /// A request for this thread, as [`post_control`] makes it from any thread.
    #[allow(unsafe_code)]
    fn request() {
        // SAFETY: the context of this thread.
        crate::heap::CONTEXT.with(|c| unsafe { request_interrupt(c) });
    }

    /// The request and the limit of this thread, and its limit without a request.
    fn limits() -> (u8, usize, usize) {
        use std::sync::atomic::Ordering::SeqCst;
        crate::heap::CONTEXT.with(|c| {
            (
                c.interrupt.load(SeqCst),
                c.stack_limit.load(SeqCst),
                c.stack_floor.get(),
            )
        })
    }

    #[test]
    fn the_prologue_finds_a_request_in_the_stack_limit() {
        use crate::heap::STACK_REQUEST;
        std::thread::spawn(|| {
            // Made before the limit of the thread is known: it stays.
            request();
            dartforge_context();
            let (_, limit, floor) = limits();
            assert!(limit == STACK_REQUEST && floor != 0 && floor != STACK_REQUEST);
            // Served: the function goes on, with the limit of before.
            assert_eq!(dartforge_stack_overflow(), 0);
            assert_eq!(limits(), (0, floor, floor));
            assert_eq!(dartforge_exception_pending(), 0);
            // Nothing to serve any more (a loop did it): the limit comes back.
            request();
            crate::heap::CONTEXT
                .with(|c| c.interrupt.store(0, std::sync::atomic::Ordering::SeqCst));
            assert_eq!(dartforge_stack_overflow(), 0);
            assert_eq!(limits(), (0, floor, floor));
            // The end of the stack comes first, and the request waits for the next
            // prologue.
            request();
            crate::heap::CONTEXT.with(|c| set_stack_limit(c, STACK_REQUEST - 1));
            assert_eq!(dartforge_stack_overflow(), 1);
            assert_eq!(
                (
                    dartforge_exception_pending(),
                    dartforge_exception_catchable()
                ),
                (1, 1)
            );
            assert_eq!(limits(), (1, STACK_REQUEST, STACK_REQUEST - 1));
            dartforge_exception_clear();
        })
        .join()
        .unwrap();
    }

    #[test]
    #[allow(unsafe_code)]
    fn no_request_is_lost_between_two_threads() {
        std::thread::spawn(|| {
            dartforge_context();
            let context = crate::heap::CONTEXT.with(|c| std::ptr::from_ref(c) as usize);
            let other = std::thread::spawn(move || {
                for _ in 0..200_000 {
                    // SAFETY: the thread of the context waits for this one.
                    unsafe { request_interrupt(context as *const crate::heap::Context) };
                }
            });
            while !other.is_finished() {
                clear_interrupt_request();
            }
            other.join().unwrap();
            // Either the last one was cleared, or the prologue finds it.
            let (interrupt, limit, _) = limits();
            assert!(interrupt == 0 || limit == crate::heap::STACK_REQUEST);
            assert_eq!(
                dartforge_stack_overflow(),
                u8::from(limit != crate::heap::STACK_REQUEST)
            );
            dartforge_exception_clear();
        })
        .join()
        .unwrap();
    }

    #[test]
    fn a_large_frame_has_room_until_the_limit_or_while_half_of_the_stack_is_left() {
        /// The answers for a frame of `frame` bytes, and for one larger than any
        /// stack, where less than `left` bytes are left.
        #[inline(never)]
        fn answers(left: usize, frame: usize) -> (i64, i64) {
            let mut used = [0u8; 16 * 1024];
            std::hint::black_box(&mut used);
            let limit = crate::heap::CONTEXT.with(|c| c.stack_floor.get());
            if used.as_ptr() as usize - limit > left {
                let result = answers(left, frame);
                std::hint::black_box(&mut used);
                return result;
            }
            (
                dartforge_stack_room(frame as i64),
                dartforge_stack_room(1 << 30),
            )
        }
        // The stack is what the system gave the thread, not always the same.
        for size in [DART_STACK / 8, DART_STACK] {
            // Nor always what was asked for: glibc keeps the stack of a thread that
            // ended, and gives this one to the next that asks for less.
            std::thread::Builder::new()
                .stack_size(2 * size)
                .spawn(|| ())
                .unwrap()
                .join()
                .unwrap();
            std::thread::Builder::new()
                .stack_size(size)
                .spawn(move || {
                    dartforge_context();
                    let Some((low, high)) = stack_bounds() else {
                        return;
                    };
                    let enough = crate::heap::CONTEXT.with(|c| c.enough_stack.get());
                    assert!(enough <= (high - low) / 2 && enough <= DART_STACK / 2);
                    assert_eq!(dartforge_stack_room(1 << 30), 1);
                    assert_eq!(answers(enough * 3 / 2, enough / 4), (1, 1));
                    assert_eq!(answers(enough * 3 / 4, enough / 4), (1, 0));
                    assert_eq!(answers(enough / 5, enough / 4), (0, 0));
                    // With a request, the entry goes to who serves it and asks again.
                    request();
                    assert_eq!(dartforge_stack_room(1), 0);
                    assert_eq!(dartforge_stack_overflow(), 0);
                    assert_eq!(dartforge_stack_room(1), 1);
                })
                .unwrap()
                .join()
                .unwrap();
        }
    }

    #[test]
    fn lean_descriptor_gives_n_zeroed_slots_and_same_area() {
        std::thread::spawn(|| {
            // `[key, -n, m, slot…]` (production) and `[key, n, names…]`
            // (reload), from different modules, in the same isolate. The lean
            // form always carries `m`, the count of `Ref` slots, even when it
            // is 0: without it the runtime reads the word after the descriptor
            // as `m` and walks that many words past it.
            static LEAN: [i64; 4] = [0x1234, -3, 1, 1];
            static COMPLETE: [i64; 4] = [0x5678, 2, 11, 12];
            // SAFETY: constant descriptors for the whole process.
            let (a, b, c) = unsafe {
                (
                    dartforge_globals_area(LEAN.as_ptr()),
                    dartforge_globals_area(COMPLETE.as_ptr()),
                    dartforge_globals_area(LEAN.as_ptr()),
                )
            };
            assert_eq!(a, c);
            assert_ne!(a, b);
            // SAFETY: the area has the descriptor's 3 slots.
            let slots = unsafe { std::slice::from_raw_parts_mut(a, 3) };
            assert_eq!(slots, [0, 0, 0]);
            slots[2] = 7;
            AREAS.with(|areas| {
                let areas = areas.borrow();
                let e = areas.iter().find(|x| x.key == 0x1234).expect("lean area");
                assert!(e.names.is_empty());
                assert_eq!(e.slots, [0, 0, 7]);
                let c = areas.iter().find(|x| x.key == 0x5678).expect("full area");
                assert_eq!(c.names, [11, 12]);
            });
        })
        .join()
        .unwrap();
    }
}

// ─── Unified space (docs/NATIVO-ESPACO-UNIFICADO.md §3.6) ───────────────────

/// Generated code's slow allocation (`@df.allocate`): a zeroed block of `words`
/// body words, class `cid`, state `YOUNG`; collects if needed and refills the TLAB
/// of `words` (up to `layout::TLAB_N`). Does not throw.
///
/// `flags` are bits 8–31 of word 0 of the header that generated code built
/// (`header >> 8`): the block's `flags` in the low 8 and, for `INSTANCE`, the
/// number of fields in the next 16 (for `RAW`/`REFS`, `n` is `words`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_allocate(cid: i64, words: i64, flags: i64) -> i64 {
    let w = usize::try_from(words).expect("compiler bug: negative words in dartforge_allocate");
    let f = (flags & 0xFF) as u8;
    let n = if f & crate::layout::flags::FORMAT == crate::layout::flags::INSTANCE {
        ((flags >> 8) & 0xFFFF) as usize
    } else {
        w
    };
    let cid = i32::try_from(cid).expect("compiler bug: cid beyond 32 bits");
    HEAP.with(|h| {
        let mut h = h.borrow_mut();
        let r = h.allocate_block(cid, w, f, n);
        h.refill_tlab(w);
        r
    })
}

/// Registers the static object section `[start, end)` of an image (the executable,
/// the SDK DLL): called by each one's `@df.prepare_isolate`
/// (docs/NATIVO-ESPACO-UNIFICADO.md §2.11). Neither allocates nor throws.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_register_image(start: *const u8, end: *const u8) {
    crate::heap::register_image(start as usize, end as usize);
}
