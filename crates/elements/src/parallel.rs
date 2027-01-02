//! Splitting a phase over threads, with a result that does not depend on how
//! many there are.
//!
//! Every function here returns its results in the order of the items. What a
//! worker keeps between items (a context, its memos) must therefore never show
//! in a result.

use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The stack of a worker: like the compilation's own thread, deep enough for
/// the recursion over nested expressions. Only the pages it touches take
/// memory.
#[cfg(target_pointer_width = "64")]
pub const STACK: usize = 1 << 30;
#[cfg(not(target_pointer_width = "64"))]
pub const STACK: usize = 64 << 20;

/// Runs `f` on a thread with the stack of a compilation, and waits for it. The
/// caller's stack may be small: 1 MB in the main thread on Windows, 2 MB in a
/// thread of the tests.
///
/// # Panics
///
/// When `f` panics, with its payload, or when the thread cannot be created.
pub fn on_deep_stack<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(s, f)
            .expect("the thread of the compilation")
            .join()
            .unwrap_or_else(|p| std::panic::resume_unwind(p))
    })
}

/// The limit set by [`set_jobs`]; 0 while there is none.
static LIMIT: AtomicUsize = AtomicUsize::new(0);

/// Limits the threads of the process (`--jobs=N`). It wins over
/// `DARTFORGE_JOBS`.
pub fn set_jobs(jobs: usize) {
    LIMIT.store(jobs.max(1), Ordering::Relaxed);
}

/// What a compilation may trade for time. The result is the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// Every processor, and the structures that make the phases shorter.
    Fast,
    /// Few threads, nothing kept to save time, and each phase's memory given
    /// back when it ends.
    Low,
}

impl Memory {
    /// The profile named `fast` or `low`.
    pub fn parse(name: &str) -> Option<Memory> {
        match name {
            "fast" => Some(Memory::Fast),
            "low" => Some(Memory::Low),
            _ => None,
        }
    }
}

/// The threads of [`Memory::Low`] when nothing limits them explicitly: each has
/// its own tables and the text it is writing.
const LOW_JOBS: usize = 2;

/// The profile set by [`set_memory`]; 0 while there is none.
static MEMORY: AtomicUsize = AtomicUsize::new(0);

/// Chooses the memory profile of the process (`--memory=fast|low`). It wins over
/// `DARTFORGE_MEMORY_PROFILE`.
pub fn set_memory(memory: Memory) {
    MEMORY.store(memory as usize + 1, Ordering::Relaxed);
}

/// The memory profile: [`set_memory`], `DARTFORGE_MEMORY_PROFILE`, or
/// [`Memory::Fast`].
pub fn memory() -> Memory {
    match MEMORY.load(Ordering::Relaxed) {
        0 => crate::env_switch!("DARTFORGE_MEMORY_PROFILE")
            .and_then(Memory::parse)
            .unwrap_or(Memory::Fast),
        n if n == Memory::Low as usize + 1 => Memory::Low,
        _ => Memory::Fast,
    }
}

/// How many threads a phase may use: [`set_jobs`], `DARTFORGE_JOBS`, or the
/// processors of the machine (at most two with [`Memory::Low`]).
pub fn jobs() -> usize {
    match LIMIT.load(Ordering::Relaxed) {
        0 => crate::env_switch!("DARTFORGE_JOBS")
            .and_then(|v| v.parse().ok())
            .filter(|&n| n > 0)
            .unwrap_or_else(|| {
                let processors = std::thread::available_parallelism().map_or(1, |n| n.get());
                match memory() {
                    Memory::Fast => processors,
                    Memory::Low => processors.min(LOW_JOBS),
                }
            }),
        n => n,
    }
}

/// The items nobody took yet.
pub struct Queue {
    next: AtomicUsize,
    count: usize,
    batch: usize,
}

impl Queue {
    /// The next items to work on: neighbours, which share most of what a
    /// worker keeps.
    pub fn take(&self) -> Option<Range<usize>> {
        let start = self.next.fetch_add(self.batch, Ordering::Relaxed);
        (start < self.count).then(|| start..(start + self.batch).min(self.count))
    }
}

/// Runs `worker` on up to `jobs` threads until the items `0..count` end, and
/// returns the result of each one in order. A worker takes `batch` items at a
/// time from the [`Queue`] and adds each result with the index of its item.
///
/// # Panics
///
/// When a worker panics, or leaves an item without a result.
pub fn run<R: Send>(
    jobs: usize,
    count: usize,
    batch: usize,
    worker: impl Fn(&Queue, &mut Vec<(usize, R)>) + Sync,
) -> Vec<R> {
    let batch = batch.max(1);
    let queue = Queue {
        next: AtomicUsize::new(0),
        count,
        batch,
    };
    let threads = jobs.min(count.div_ceil(batch));
    let mut done: Vec<(usize, R)> = Vec::with_capacity(count);
    if threads <= 1 {
        worker(&queue, &mut done);
    } else {
        let (queue, worker) = (&queue, &worker);
        let parts: Vec<Vec<(usize, R)>> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    std::thread::Builder::new()
                        .stack_size(STACK)
                        .spawn_scoped(s, move || {
                            let mut out = Vec::new();
                            worker(queue, &mut out);
                            out
                        })
                        .expect("a worker thread")
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                .collect()
        });
        done.extend(parts.into_iter().flatten());
    }
    done.sort_unstable_by_key(|(i, _)| *i);
    assert!(
        done.len() == count && done.iter().enumerate().all(|(k, (i, _))| k == *i),
        "one result per item"
    );
    done.into_iter().map(|(_, r)| r).collect()
}

/// `f` of every item, in order, on up to `jobs` threads.
pub fn map<T: Sync, R: Send>(jobs: usize, items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    run(jobs, items.len(), 1, |queue, out| {
        while let Some(range) = queue.take() {
            out.extend(range.map(|i| (i, f(&items[i]))));
        }
    })
}

/// Runs `a` on another thread and `b` on this one, at the same time, when
/// `jobs` allows two; one after the other when it does not.
///
/// # Panics
///
/// When either panics.
pub fn join<A: Send, B>(
    jobs: usize,
    a: impl FnOnce() -> A + Send,
    b: impl FnOnce() -> B,
) -> (A, B) {
    if jobs <= 1 {
        let a = a();
        return (a, b());
    }
    std::thread::scope(|s| {
        let a = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(s, a)
            .expect("a worker thread");
        let b = b();
        (a.join().unwrap_or_else(|p| std::panic::resume_unwind(p)), b)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_the_order_of_the_items_for_any_number_of_threads() {
        let items: Vec<usize> = (0..1000).collect();
        let expected: Vec<usize> = items.iter().map(|i| i * 3).collect();
        for jobs in [1, 2, 7, 64] {
            assert_eq!(map(jobs, &items, |i| i * 3), expected);
            let batched = run(jobs, items.len(), 13, |queue, out| {
                while let Some(range) = queue.take() {
                    out.extend(range.map(|i| (i, i * 3)));
                }
            });
            assert_eq!(batched, expected);
        }
        assert_eq!(map(4, &[] as &[usize], |i| *i), Vec::<usize>::new());
    }

    #[test]
    fn join_gives_both_results() {
        for jobs in [1, 2] {
            let text = String::from("two");
            assert_eq!(join(jobs, || text.len(), || &text[1..]), (3, "wo"));
        }
    }

    #[test]
    #[should_panic(expected = "item 5")]
    fn the_panic_of_a_worker_reaches_the_caller() {
        map(4, &(0..10).collect::<Vec<_>>(), |i| {
            assert!(*i != 5, "item {i}")
        });
    }
}
