//! The memory allocator of the compiler's command line tools.
//!
//! A compilation makes tens of millions of small, short-lived allocations, and
//! the systems' allocators (checked, hardened, with pages given back) took a
//! sixth of its processor time. [`PoolAllocator`] serves them from free lists of
//! the thread, by size class:
//!
//! - each thread keeps, for each class, two *magazines* (lists of free blocks
//!   with a bounded length), so that it only reaches the shared *depot* after a
//!   whole magazine of allocations or releases in a row (Bonwick and Adams,
//!   "Magazines and Vmem", 2001);
//! - a full magazine goes to the depot, where any thread takes it: what a worker
//!   allocates and another thread releases is used again, and so is what a
//!   thread that ended had;
//! - new blocks are cut from chunks, one at a time, and a page is only touched
//!   when its first block is used.
//!
//! The larger blocks of the chunks (from [`DIRECT`] on) go straight to the depot,
//! so that no thread hoards them, and what is larger than [`LARGEST`] has pages
//! of its own, given back as soon as it is released. The memory of the chunks
//! stays with the process until [`trim`], which a tool calls where a phase ends,
//! gives back the pages nobody uses: a few blocks that outlive a phase are spread
//! over most of the chunks, but over few of the pages.

#![allow(unsafe_code)]

mod pages;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

/// The largest size, in bytes, served from the free lists.
pub const LARGEST: usize = 1 << 20;
/// Alignment of every block; a stricter one goes to the system.
const ALIGN: usize = 16;
/// Up to here the classes are [`ALIGN`] apart; above, four per doubling.
const FINE: usize = 512;
const CLASSES: usize = FINE / ALIGN + 4 * 11;
/// What a thread takes from the system at a time, and the alignment of it: the
/// chunk of a block is at its address rounded down.
const CHUNK: usize = 4 << 20;
/// What [`trim`] gives back at a time.
const GRANULE: usize = 16 << 10;
/// The beginning of a chunk, which is not cut into blocks.
const HEADER: usize = std::mem::size_of::<Chunk>().next_multiple_of(ALIGN);
/// The first class no thread keeps.
const DIRECT: usize = class_of(16 << 10) + 1;
/// The bytes of a magazine, and the least blocks it has.
const MAGAZINE: usize = 32 << 10;

/// The class whose blocks fit `size` bytes (from 1 to [`LARGEST`]).
const fn class_of(size: usize) -> usize {
    if size <= FINE {
        return (size - 1) / ALIGN;
    }
    // `size` is in (2^k, 2^(k+1)], cut in four.
    let k = (usize::BITS - 1 - (size - 1).leading_zeros()) as usize;
    let quarter = (size - 1 - (1 << k)) >> (k - 2);
    FINE / ALIGN + 4 * (k - FINE.trailing_zeros() as usize) + quarter
}

/// The size of the blocks of a class.
const fn size_of_class(class: usize) -> usize {
    if class < FINE / ALIGN {
        return (class + 1) * ALIGN;
    }
    let c = class - FINE / ALIGN;
    let base = FINE << (c / 4);
    base + (base / 4) * (c % 4 + 1)
}

const SIZES: [usize; CLASSES] = {
    let mut sizes = [0; CLASSES];
    let mut c = 0;
    while c < CLASSES {
        sizes[c] = size_of_class(c);
        c += 1;
    }
    sizes
};

/// How many blocks a magazine of the class has at most.
const fn capacity(class: usize) -> u32 {
    let n = MAGAZINE / SIZES[class];
    if class >= DIRECT {
        1
    } else if n < 8 {
        8
    } else {
        n as u32
    }
}

const CAPACITY: [u32; CLASSES] = {
    let mut all = [0; CLASSES];
    let mut c = 0;
    while c < CLASSES {
        all[c] = capacity(c);
        c += 1;
    }
    all
};

/// A free block. Every class has room for it.
#[repr(C)]
struct Free {
    next: *mut Free,
    /// In the first block of a magazine of the depot: the next magazine.
    next_magazine: *mut Free,
}

/// The first bytes of a chunk.
struct Chunk {
    /// The next one in [`Shared::chunks`].
    next: *mut Chunk,
    /// The bytes [`trim`] found free. Only it uses this and what follows, one
    /// thread at a time.
    free: usize,
    /// The bytes of the blocks that are in no list any more because one of their
    /// granules was given back.
    retired: usize,
    /// The free bytes of each granule.
    free_in: [u16; CHUNK / GRANULE],
    /// The retired bytes of each granule; [`GIVEN`] once it was given back.
    retired_in: [u16; CHUNK / GRANULE],
}

/// In [`Chunk::retired_in`]: more bytes than a granule has.
const GIVEN: u16 = GRANULE as u16 + 1;

// A granule with the header is never all free.
const _: () = assert!(HEADER < GRANULE && GRANULE < GIVEN as usize);

impl Chunk {
    /// Is nothing of it in use?
    fn is_free(&self) -> bool {
        self.free + self.retired == CHUNK - HEADER
    }

    /// Can granule `g` be given back? Moving bytes from `free_in` to `retired_in`
    /// does not change the answer.
    fn is_granule_free(&self, g: usize) -> bool {
        usize::from(self.free_in[g]) + usize::from(self.retired_in[g]) == GRANULE
    }
}

/// The granules that a block of `size` bytes is in, with its bytes in each.
fn granules(block: *mut Free, size: usize) -> impl Iterator<Item = (usize, u16)> {
    let start = block.addr() & (CHUNK - 1);
    let end = start + size;
    (start / GRANULE..=(end - 1) / GRANULE).map(move |g| {
        let (from, to) = (g * GRANULE, (g + 1) * GRANULE);
        (g, (end.min(to) - start.max(from)) as u16)
    })
}

/// The chunk a block was cut from.
fn chunk_of(block: *mut Free) -> *mut Chunk {
    block.map_addr(|a| a & !(CHUNK - 1)).cast()
}

#[derive(Clone, Copy)]
struct Magazine {
    first: *mut Free,
    count: u32,
}

impl Magazine {
    const EMPTY: Magazine = Magazine {
        first: null_mut(),
        count: 0,
    };
}

struct Shared {
    /// The magazines no thread has, by class.
    magazines: [*mut Free; CLASSES],
    /// Every chunk of the process.
    chunks: *mut Chunk,
}

/// What the threads share.
struct Depot {
    locked: AtomicBool,
    shared: UnsafeCell<Shared>,
}

// SAFETY: `shared` is only reached in `Depot::with`, under the lock, and the
// blocks in it belong to nobody else.
unsafe impl Sync for Depot {}

static DEPOT: Depot = Depot {
    locked: AtomicBool::new(false),
    shared: UnsafeCell::new(Shared {
        magazines: [null_mut(); CLASSES],
        chunks: null_mut(),
    }),
};

impl Depot {
    /// `f` with what is shared. The lock is held for a few instructions and
    /// neither allocates nor panics inside (the standard `Mutex` may allocate).
    fn with<R>(&self, f: impl FnOnce(&mut Shared) -> R) -> R {
        let mut turns = 0u32;
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            turns += 1;
            if turns.is_multiple_of(64) {
                std::thread::yield_now();
            } else {
                std::hint::spin_loop();
            }
        }
        // SAFETY: the lock was taken above, so this is the only reference.
        let r = f(unsafe { &mut *self.shared.get() });
        self.locked.store(false, Ordering::Release);
        r
    }

    /// Gives a list of free blocks of `class` (`first` is not null).
    fn put(&self, class: usize, first: *mut Free) {
        self.with(|s| {
            let m = &mut s.magazines;
            // SAFETY: the caller owns the free blocks of the list, and a block
            // has room for a `Free`.
            unsafe { (*first).next_magazine = m[class] };
            m[class] = first;
        });
    }

    /// Takes a list of free blocks of `class`, or null.
    fn take(&self, class: usize) -> *mut Free {
        self.with(|s| {
            let m = &mut s.magazines;
            let first = m[class];
            if !first.is_null() {
                // SAFETY: a list in the depot has the next one in its first
                // block, written by `put`.
                m[class] = unsafe { (*first).next_magazine };
            }
            first
        })
    }
}

struct Class {
    /// Where the thread takes from and gives to.
    loaded: Magazine,
    /// Full or empty: what `loaded` was before.
    previous: Magazine,
}

/// What a thread keeps.
struct Cache {
    classes: [Class; CLASSES],
    /// The rest of the thread's chunk.
    chunk: *mut u8,
    left: usize,
}

impl Cache {
    const fn new() -> Cache {
        Cache {
            classes: [const {
                Class {
                    loaded: Magazine::EMPTY,
                    previous: Magazine::EMPTY,
                }
            }; CLASSES],
            chunk: null_mut(),
            left: 0,
        }
    }

    #[inline]
    fn alloc(&mut self, class: usize) -> *mut u8 {
        let c = &mut self.classes[class];
        let block = c.loaded.first;
        if block.is_null() {
            return self.refill(class);
        }
        // SAFETY: a block in a magazine is free, and its `next` was written when
        // it got there.
        c.loaded.first = unsafe { (*block).next };
        c.loaded.count = c.loaded.count.wrapping_sub(1);
        block.cast()
    }

    /// [`Cache::alloc`] when the loaded magazine is empty.
    #[cold]
    #[inline(never)]
    fn refill(&mut self, class: usize) -> *mut u8 {
        let c = &mut self.classes[class];
        if c.previous.first.is_null() {
            c.loaded.first = DEPOT.take(class);
            if c.loaded.first.is_null() {
                c.loaded.count = 0;
                return self.cut(class);
            }
            // Whether it was full is not recorded: taking it as full only makes
            // the thread change magazines earlier.
            c.loaded.count = CAPACITY[class];
        } else {
            std::mem::swap(&mut c.loaded, &mut c.previous);
            c.previous = Magazine::EMPTY;
        }
        self.alloc(class)
    }

    /// A new block, from the chunk.
    fn cut(&mut self, class: usize) -> *mut u8 {
        let size = SIZES[class];
        if self.left < size {
            self.keep_rest();
            let chunk: *mut Chunk = pages::take(CHUNK, CHUNK).cast();
            if chunk.is_null() {
                return null_mut();
            }
            DEPOT.with(|s| {
                // SAFETY: the chunk is new, zeroed, aligned to `CHUNK` and larger
                // than its header.
                unsafe { (*chunk).next = s.chunks };
                s.chunks = chunk;
            });
            // SAFETY: the header is smaller than the chunk.
            self.chunk = unsafe { chunk.cast::<u8>().add(HEADER) };
            self.left = CHUNK - HEADER;
        }
        let block = self.chunk;
        // SAFETY: `size <= left`, the bytes of the chunk not cut yet, so the
        // pointer stays in the chunk (or at its end).
        self.chunk = unsafe { block.add(size) };
        self.left -= size;
        block
    }

    /// The rest of the chunk, too small for the block asked for, as free blocks.
    fn keep_rest(&mut self) {
        while self.left >= ALIGN {
            // The largest class that fits.
            let mut class = class_of(self.left.min(LARGEST));
            if SIZES[class] > self.left {
                class -= 1;
            }
            let block = self.chunk;
            // SAFETY: as in `cut`.
            self.chunk = unsafe { block.add(SIZES[class]) };
            self.left -= SIZES[class];
            if class < DIRECT {
                self.free(block, class);
            } else {
                free_to_depot(block, class);
            }
        }
    }

    /// Takes back a block of `class`, which nobody uses any more.
    #[inline]
    fn free(&mut self, block: *mut u8, class: usize) {
        if self.classes[class].loaded.count >= CAPACITY[class] {
            self.unload(class);
        }
        let c = &mut self.classes[class];
        let block: *mut Free = block.cast();
        // SAFETY: the block is the allocator's again, aligned to `ALIGN` and with
        // room for a `Free`.
        unsafe { (*block).next = c.loaded.first };
        c.loaded.first = block;
        c.loaded.count += 1;
    }

    /// Makes room in the loaded magazine, which is full.
    #[cold]
    #[inline(never)]
    fn unload(&mut self, class: usize) {
        let c = &mut self.classes[class];
        if !c.previous.first.is_null() {
            DEPOT.put(class, c.previous.first);
        }
        c.previous = c.loaded;
        c.loaded = Magazine::EMPTY;
        if c.previous.first.is_null() {
            c.previous = Magazine::EMPTY;
        }
    }
}

impl Cache {
    /// Gives everything to the depot.
    fn empty(&mut self) {
        self.keep_rest();
        for (class, c) in self.classes.iter_mut().enumerate() {
            for m in [&mut c.loaded, &mut c.previous] {
                if !m.first.is_null() {
                    DEPOT.put(class, m.first);
                }
                *m = Magazine::EMPTY;
            }
        }
    }
}

impl Drop for Cache {
    /// The thread ends: the others may use what it had.
    fn drop(&mut self) {
        self.empty();
    }
}

/// Gives back to the system the memory without a block in use, in granules of
/// 16 KiB, and returns how many bytes it was. It looks at every free block, so it
/// is for the end of a phase that dropped much of what it built; what other
/// threads keep in their magazines counts as in use.
///
/// ```
/// // Nothing to give back when the allocator is not installed.
/// assert_eq!(dartforge_allocator::trim(), 0);
/// ```
pub fn trim() -> usize {
    static TRIMMING: AtomicBool = AtomicBool::new(false);
    if TRIMMING.swap(true, Ordering::Acquire) {
        return 0;
    }
    // SAFETY: the cache is this thread's, and `empty` does not allocate.
    let _ = CACHE.try_with(|c| unsafe { (*c.get()).empty() });
    let taken = DEPOT.with(|s| std::mem::replace(&mut s.magazines, [null_mut(); CLASSES]));
    let mut blocks = [null_mut::<Free>(); CLASSES];
    for (class, first) in taken.into_iter().enumerate() {
        let mut magazine = first;
        while !magazine.is_null() {
            // SAFETY: the magazines were taken from the depot, so their blocks are
            // this thread's: each is a free block of its class, inside a chunk
            // that is not given back while the block is in a list. Only the
            // thread that set `TRIMMING` writes `free`.
            unsafe {
                let next_magazine = (*magazine).next_magazine;
                let mut block = magazine;
                loop {
                    let chunk = &mut *chunk_of(block);
                    chunk.free += SIZES[class];
                    for (g, bytes) in granules(block, SIZES[class]) {
                        chunk.free_in[g] += bytes;
                    }
                    if (*block).next.is_null() {
                        break;
                    }
                    block = (*block).next;
                }
                // One list per class, to go through again below.
                (*block).next = blocks[class];
                blocks[class] = magazine;
                magazine = next_magazine;
            }
        }
    }
    let discard = pages::can_discard(GRANULE);
    for (class, first) in blocks.into_iter().enumerate() {
        let mut kept = Magazine::EMPTY;
        let mut block = first;
        while !block.is_null() {
            // SAFETY: as above.
            unsafe {
                let next = (*block).next;
                let chunk = &mut *chunk_of(block);
                if chunk.is_free() {
                    // It goes with the chunk, below.
                } else if discard
                    && granules(block, SIZES[class]).any(|(g, _)| chunk.is_granule_free(g))
                {
                    // Also the part in a granule that stays: it is free until
                    // the whole of that one is.
                    chunk.retired += SIZES[class];
                    chunk.free -= SIZES[class];
                    for (g, bytes) in granules(block, SIZES[class]) {
                        chunk.free_in[g] -= bytes;
                        chunk.retired_in[g] += bytes;
                    }
                } else {
                    (*block).next = kept.first;
                    kept.first = block;
                    kept.count += 1;
                    if kept.count == CAPACITY[class] {
                        DEPOT.put(class, kept.first);
                        kept = Magazine::EMPTY;
                    }
                }
                block = next;
            }
        }
        if !kept.first.is_null() {
            DEPOT.put(class, kept.first);
        }
    }
    // The chunks other threads add meanwhile go before these.
    let mut chunk = DEPOT.with(|s| std::mem::replace(&mut s.chunks, null_mut()));
    let mut given = 0;
    while !chunk.is_null() {
        // SAFETY: the list has every chunk once, and is this thread's now. A
        // chunk whose bytes were all free has no block in use, and none is in a
        // list any more; it came from `pages::take` with this size. The same
        // holds for the granules: every block in a free one was retired above.
        unsafe {
            let next = (*chunk).next;
            if (*chunk).is_free() {
                pages::give(chunk.cast(), CHUNK, CHUNK);
                given += CHUNK;
            } else {
                if discard {
                    given += discard_free_granules(chunk);
                }
                (*chunk).free = 0;
                (*chunk).free_in.fill(0);
                DEPOT.with(|s| {
                    (*chunk).next = s.chunks;
                    s.chunks = chunk;
                });
            }
            chunk = next;
        }
    }
    TRIMMING.store(false, Ordering::Release);
    given
}

/// Gives back the free granules of `chunk`, and returns how many bytes they have.
///
/// # Safety
///
/// `chunk` is a whole chunk, whose header nobody else uses, and no block in its
/// free granules is in use or in a list.
unsafe fn discard_free_granules(chunk: *mut Chunk) -> usize {
    let (mut given, mut g) = (0, 0);
    while g < CHUNK / GRANULE {
        let first = g;
        // SAFETY: the caller's contract; the reference ends with the loop.
        unsafe {
            let header = &mut *chunk;
            while g < CHUNK / GRANULE && header.is_granule_free(g) {
                header.retired_in[g] = GIVEN;
                g += 1;
            }
        }
        if g > first {
            let length = (g - first) * GRANULE;
            // SAFETY: inside the chunk, and free by the caller's contract.
            unsafe { pages::discard(chunk.cast::<u8>().add(first * GRANULE), length) };
            given += length;
        }
        g += 1;
    }
    given
}

thread_local! {
    static CACHE: UnsafeCell<Cache> = const { UnsafeCell::new(Cache::new()) };
}

/// The class of a layout, when the free lists serve it.
#[inline]
fn class_of_layout(layout: Layout) -> Option<usize> {
    (layout.size() <= LARGEST && layout.align() <= ALIGN && layout.size() > 0)
        .then(|| class_of(layout.size()))
}

/// The length of the pages of a layout that has its own.
#[inline]
fn pages_of_layout(layout: Layout) -> Option<usize> {
    (layout.size() > LARGEST && layout.align() <= pages::PAGE)
        .then(|| layout.size().next_multiple_of(pages::PAGE))
}

/// An allocation after the thread's cache is gone (from the destructor of
/// another thread-local value).
#[cold]
fn alloc_without_cache(class: usize) -> *mut u8 {
    let mut first = DEPOT.take(class);
    if first.is_null() {
        // A cache for this block: the rest of its chunk goes to the depot.
        first = Cache::new().alloc(class).cast();
        if first.is_null() {
            return null_mut();
        }
        // SAFETY: the new block has room for a `Free`.
        unsafe { (*first).next = null_mut() };
    }
    // SAFETY: the list came from the depot, so its blocks are this thread's.
    let rest = unsafe { (*first).next };
    if !rest.is_null() {
        DEPOT.put(class, rest);
    }
    first.cast()
}

/// A block of one of the classes from [`DIRECT`] on.
#[inline(never)]
fn alloc_direct(class: usize) -> *mut u8 {
    // The lists of these classes have one block each.
    let block = DEPOT.take(class);
    if !block.is_null() {
        return block.cast();
    }
    CACHE
        // SAFETY: the cache is this thread's, and `Cache::cut` does not call back
        // into the allocator.
        .try_with(|c| unsafe { (*c.get()).cut(class) })
        .unwrap_or_else(|_| alloc_without_cache(class))
}

/// A release past the thread's cache: it is gone, or the class is a direct one.
#[inline(never)]
fn free_to_depot(block: *mut u8, class: usize) {
    let block: *mut Free = block.cast();
    // SAFETY: the block is the allocator's again, with room for a `Free`.
    unsafe { (*block).next = null_mut() };
    DEPOT.put(class, block);
}

/// The allocator (see the [module](self)); install it with
/// `#[global_allocator]`.
pub struct PoolAllocator;

// SAFETY: a block is at least as large as the size asked for (its class's size)
// and aligned to `ALIGN`, or has its own pages, or comes from `System` with the
// same layout. The decision between the three depends only on the layout, which is the same in
// `alloc` and `dealloc`, so a block goes back where it came from. A block is in
// one place at a time: in use, in one thread's cache or in the depot.
unsafe impl GlobalAlloc for PoolAllocator {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match class_of_layout(layout) {
            // SAFETY: the cache is this thread's, and nothing in `Cache::alloc`
            // calls back into the allocator (the chunks come from `pages`).
            Some(class) if class >= DIRECT => alloc_direct(class),
            Some(class) => CACHE
                .try_with(|c| unsafe { (*c.get()).alloc(class) })
                .unwrap_or_else(|_| alloc_without_cache(class)),
            None => match pages_of_layout(layout) {
                Some(length) => pages::take(length, pages::PAGE),
                // SAFETY: the caller's contract is `System`'s.
                None => unsafe { System.alloc(layout) },
            },
        }
    }

    #[inline]
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        match class_of_layout(layout) {
            // SAFETY: as in `alloc`; the caller gives the block up.
            Some(class) if class >= DIRECT => free_to_depot(pointer, class),
            Some(class) => CACHE
                .try_with(|c| unsafe { (*c.get()).free(pointer, class) })
                .unwrap_or_else(|_| free_to_depot(pointer, class)),
            None => match pages_of_layout(layout) {
                // SAFETY: `alloc` took the pages with this length.
                Some(length) => unsafe { pages::give(pointer, length, pages::PAGE) },
                // SAFETY: the block came from `System` with this layout.
                None => unsafe { System.dealloc(pointer, layout) },
            },
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if class_of_layout(layout).is_none() {
            return match pages_of_layout(layout) {
                Some(length) => pages::take(length, pages::PAGE),
                // SAFETY: the caller's contract is `System`'s.
                None => unsafe { System.alloc_zeroed(layout) },
            };
        }
        // SAFETY: the same contract as `alloc`'s.
        let block = unsafe { self.alloc(layout) };
        if !block.is_null() {
            // SAFETY: the block has at least `layout.size()` bytes.
            unsafe { block.write_bytes(0, layout.size()) };
        }
        block
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller guarantees that `new_size` is not zero and does not
        // overflow when rounded up to the alignment.
        let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        match (class_of_layout(layout), class_of_layout(new)) {
            (Some(a), Some(b)) if a == b => pointer,
            (None, None)
                if pages_of_layout(layout).is_some()
                    && pages_of_layout(layout) == pages_of_layout(new) =>
            {
                pointer
            }
            (None, None) if pages_of_layout(layout).is_none() && pages_of_layout(new).is_none() => {
                // SAFETY: the block is `System`'s, and stays so.
                unsafe { System.realloc(pointer, layout, new_size) }
            }
            _ => {
                // SAFETY: a new block, which does not overlap the old one; both
                // have at least the bytes copied. The old one is given up with
                // its own layout.
                unsafe {
                    let block = self.alloc(new);
                    if !block.is_null() {
                        let n = layout.size().min(new_size);
                        std::ptr::copy_nonoverlapping(pointer, block, n);
                        self.dealloc(pointer, layout);
                    }
                    block
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[global_allocator]
    static ALLOCATOR: PoolAllocator = PoolAllocator;

    /// Held by the tests that count what [`trim`] gives back, which would
    /// otherwise count what the others dropped.
    static TRIMS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn classes_cover_every_size() {
        let mut last = 0;
        for size in 1..=LARGEST {
            let class = class_of(size);
            assert!(class < CLASSES && SIZES[class] >= size, "{size}");
            assert!(class == 0 || SIZES[class - 1] < size, "{size}");
            assert!(class >= last);
            last = class;
        }
        assert_eq!(last, CLASSES - 1);
        assert_eq!(SIZES[CLASSES - 1], LARGEST);
        assert!(SIZES.iter().all(|s| s % ALIGN == 0));
    }

    /// Blocks in use never overlap, whatever the sizes and the order.
    #[test]
    fn blocks_keep_what_was_written() {
        let mut seed = 7u64;
        let mut next = |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let mut live: Vec<Vec<u8>> = Vec::new();
        for i in 0..60_000usize {
            match next(5) {
                0 | 1 if !live.is_empty() => {
                    let v = live.swap_remove(next(live.len()));
                    assert!(v.iter().all(|&b| b == v[0]));
                }
                2 if !live.is_empty() => {
                    let k = next(live.len());
                    let (b, more) = (live[k][0], next(3000));
                    live[k].extend(std::iter::repeat_n(b, more));
                }
                _ => {
                    let size = 1 + next(if i % 50 == 0 { 48 << 10 } else { 700 });
                    live.push(vec![i as u8; size]);
                }
            }
        }
        assert!(live.iter().all(|v| v.iter().all(|&b| b == v[0])));
    }

    #[test]
    fn zeroed_blocks_are_zero_and_strict_alignments_hold() {
        for size in [1, 24, 700, 5000, 40_000, 300_000] {
            drop(vec![0xffu8; size]);
            assert!(vec![0u8; size].iter().all(|&b| b == 0));
        }
        #[repr(align(128))]
        struct Wide([u8; 200]);
        for _ in 0..100 {
            let b = Box::new(Wide([3; 200]));
            assert_eq!(std::ptr::from_ref(&*b) as usize % 128, 0);
            assert_eq!(b.0[199], 3);
        }
    }

    /// `trim` gives back what a phase dropped and leaves what is in use alone,
    /// also while other threads allocate.
    #[test]
    fn trim_gives_back_only_what_is_free() {
        let _turn = TRIMS.lock().unwrap_or_else(|e| e.into_inner());
        std::thread::scope(|s| {
            let busy: Vec<_> = (0..3u8)
                .map(|t| {
                    s.spawn(move || {
                        for k in 0..60usize {
                            let v: Vec<Vec<u8>> = (0..500)
                                .map(|i| vec![t ^ i as u8; 1 + (i * k) % 900])
                                .collect();
                            for (i, b) in v.iter().enumerate() {
                                assert!(b.iter().all(|&x| x == t ^ i as u8));
                            }
                        }
                    })
                })
                .collect();
            let mut most = 0;
            for round in 0..6u8 {
                let kept: Vec<Box<[u8; 40]>> = (0..2000).map(|_| Box::new([round; 40])).collect();
                let dropped: Vec<Box<[u8; 100]>> =
                    (0..60_000).map(|_| Box::new([1; 100])).collect();
                drop(dropped);
                most = most.max(trim());
                assert!(kept.iter().all(|b| b.iter().all(|&x| x == round)));
                // The free blocks left are still good.
                let again: Vec<Box<[u8; 100]>> = (0..3000).map(|_| Box::new([9; 100])).collect();
                assert!(again.iter().all(|b| b.iter().all(|&x| x == 9)));
            }
            assert!(most >= 4 << 20, "{most} bytes of the 6 MB dropped");
            for b in busy {
                b.join().unwrap();
            }
        });
    }

    /// A few blocks in use in every chunk do not keep the chunks, and the blocks
    /// around what was given back are still good, for any size.
    #[test]
    fn trim_gives_back_around_the_blocks_in_use() {
        let _turn = TRIMS.lock().unwrap_or_else(|e| e.into_inner());
        for size in [48usize, 1000, 12_000, 100_000] {
            let count = (24 << 20) / size;
            let mut most = 0;
            for round in 0..4usize {
                let byte = |i: usize| (i * 7 + round) as u8;
                let all: Vec<Vec<u8>> = (0..count).map(|i| vec![byte(i); size]).collect();
                // One block in each two megabytes or so stays.
                let every = (2 << 20) / size;
                let kept: Vec<(usize, Vec<u8>)> = (all.into_iter().enumerate())
                    .filter(|(i, _)| i % every == 0)
                    .collect();
                most = most.max(trim());
                let again: Vec<Vec<u8>> = (0..count).map(|i| vec![!byte(i); size]).collect();
                assert!(kept.iter().all(|(i, v)| v.iter().all(|&b| b == byte(*i))));
                assert!((again.iter().enumerate()).all(|(i, v)| v.iter().all(|&b| b == !byte(i))));
            }
            if pages::can_discard(GRANULE) {
                assert!(most >= 12 << 20, "{most} of 24 MiB, blocks of {size}");
            }
        }
    }

    /// Blocks with their own pages: zeroed, aligned, and their contents follow
    /// them through every kind of growth.
    #[test]
    fn large_blocks_have_their_pages() {
        let v = vec![0u8; 3 * LARGEST + 5];
        assert!(v.as_ptr().addr().is_multiple_of(ALIGN) && v.iter().all(|&b| b == 0));
        let mut v: Vec<u8> = Vec::new();
        while v.len() < 3 * LARGEST {
            v.push((v.len() % 251) as u8);
        }
        v.truncate(LARGEST + 3);
        v.shrink_to_fit();
        v.truncate(9000);
        v.shrink_to_fit();
        assert!(v.iter().enumerate().all(|(i, &b)| b == (i % 251) as u8));
        let p = pages::take(CHUNK, CHUNK);
        assert!(!p.is_null() && p.addr().is_multiple_of(CHUNK));
        // SAFETY: the pages above, with the same length.
        unsafe { pages::give(p, CHUNK, CHUNK) };
    }

    /// What one thread allocates and another releases is used again, also by
    /// the threads that come later.
    #[test]
    fn blocks_go_from_thread_to_thread() {
        for round in 0..20u32 {
            let (send, receive) = mpsc::channel::<Vec<Box<[u32; 12]>>>();
            std::thread::scope(|s| {
                for t in 0..4u32 {
                    let send = send.clone();
                    s.spawn(move || {
                        for k in 0..20 {
                            let v = (0..1000).map(|i| Box::new([round ^ t ^ k ^ i; 12]));
                            send.send(v.collect()).unwrap();
                        }
                    });
                }
                drop(send);
                for v in receive {
                    let first = v[0][0];
                    for (i, b) in v.iter().enumerate() {
                        assert!(b.iter().all(|&x| x == first ^ i as u32));
                    }
                }
            });
        }
    }

    /// A thread-local value whose destructor allocates and releases, which may
    /// run after the cache is gone.
    #[test]
    fn destructors_of_the_thread_may_allocate() {
        struct Late(Vec<String>);
        impl Drop for Late {
            fn drop(&mut self) {
                self.0.push(format!("{} values", self.0.len()));
                assert_eq!(self.0.last().unwrap(), "100 values");
            }
        }
        thread_local! {
            static LATE: std::cell::RefCell<Late> = const { std::cell::RefCell::new(Late(Vec::new())) };
        }
        for _ in 0..8 {
            std::thread::spawn(|| {
                LATE.with(|l| l.borrow_mut().0.extend((0..100).map(|i| i.to_string())));
            })
            .join()
            .unwrap();
        }
    }
}
