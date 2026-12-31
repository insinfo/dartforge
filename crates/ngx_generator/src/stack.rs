//! The stack of the threads that read and compile the sources: the parsers and
//! the evaluation of Less recurse over what is nested.

/// Only the pages that a thread touches take memory.
#[cfg(target_pointer_width = "64")]
pub(crate) const STACK: usize = 1 << 30;
#[cfg(not(target_pointer_width = "64"))]
pub(crate) const STACK: usize = 64 << 20;

/// Runs `f` on a thread with [`STACK`] bytes of stack, and waits for it: the
/// main thread has 1 MB on Windows.
///
/// # Panics
///
/// When `f` panics, with its payload, or when the thread cannot be created.
pub fn on_deep_stack<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(s, f)
            .unwrap_or_else(|e| panic!("the thread of the command: {e}"))
            .join()
            .unwrap_or_else(|p| std::panic::resume_unwind(p))
    })
}
