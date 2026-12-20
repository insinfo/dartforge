//! Wall time and memory of each phase of a production compilation
//! (`dartforge-jsprod --timings`).

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// What a phase took and what the process held when it last ended.
#[derive(Clone, Copy, Debug)]
pub struct Phase {
    pub name: &'static str,
    pub time: Duration,
    /// Physical memory in use, in bytes (0 where the system does not say).
    pub memory: u64,
    /// The process's peak so far, in bytes (0 where the system does not say).
    pub peak: u64,
}

thread_local! {
    static PHASES: RefCell<Vec<Phase>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` and adds its time to the phase `name`.
pub fn phase<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
    let t = Instant::now();
    let r = f();
    add(name, t.elapsed());
    r
}

/// Gives back to the system the memory the last phase left, when the process has
/// the pool allocator. It is a phase of its own in the report.
pub fn give_back() {
    phase("give memory back", dartforge_allocator::trim);
}

/// [`give_back`] only with [`Memory::Low`], where keeping the memory for the next
/// phase would be faster.
///
/// [`Memory::Low`]: dartforge_elements::parallel::Memory::Low
pub fn give_back_when_low() {
    if dartforge_elements::parallel::memory() == dartforge_elements::parallel::Memory::Low {
        give_back();
    }
}

/// Adds `time` to the phase `name`, in the order the phases first ran.
pub fn add(name: &'static str, time: Duration) {
    let memory = dartforge_instrument::current_memory().unwrap_or(0);
    let peak = dartforge_instrument::peak_memory().unwrap_or(0);
    PHASES.with_borrow_mut(|v| match v.iter_mut().find(|p| p.name == name) {
        Some(p) => {
            p.time += time;
            (p.memory, p.peak) = (memory, peak);
        }
        None => v.push(Phase {
            name,
            time,
            memory,
            peak,
        }),
    });
}

/// The phases of this thread so far, which start over.
///
/// ```
/// use dartforge_emit_js_production::timing;
/// assert_eq!(timing::phase("a", || 1 + 1), 2);
/// timing::phase("a", || ());
/// let phases = timing::take();
/// assert_eq!(phases.len(), 1);
/// assert_eq!(phases[0].name, "a");
/// assert!(timing::take().is_empty());
/// ```
pub fn take() -> Vec<Phase> {
    PHASES.take()
}
