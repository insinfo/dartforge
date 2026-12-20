//! Whole pages from the system, given back for good when they are released.
//!
//! The systems' `malloc`s keep large blocks for a while after they are released
//! (macOS counts them in the resident size of the process until memory runs
//! short). A compiler goes through phases that each build and drop hundreds of
//! megabytes, so the large blocks are mapped and unmapped directly.

#[cfg(all(
    any(target_os = "macos", target_os = "linux"),
    target_pointer_width = "64"
))]
mod system {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    unsafe extern "C" {
        fn mmap(
            address: *mut c_void,
            length: usize,
            protection: i32,
            flags: i32,
            file: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(address: *mut c_void, length: usize) -> i32;
        fn getpagesize() -> i32;
        #[cfg(target_os = "linux")]
        fn madvise(address: *mut c_void, length: usize, advice: i32) -> i32;
    }

    /// `PROT_READ | PROT_WRITE`.
    const READ_WRITE: i32 = 3;
    /// `MAP_PRIVATE | MAP_ANONYMOUS`.
    const PRIVATE_ANONYMOUS: i32 = if cfg!(target_os = "macos") {
        0x1002
    } else {
        0x22
    };

    fn map(length: usize) -> *mut u8 {
        // SAFETY: a new private mapping, at an address the system chooses,
        // aliases nothing.
        let p = unsafe { mmap(null_mut(), length, READ_WRITE, PRIVATE_ANONYMOUS, -1, 0) };
        // `MAP_FAILED` is -1.
        if p.addr() == usize::MAX {
            return null_mut();
        }
        p.cast()
    }

    pub fn take(length: usize, align: usize) -> *mut u8 {
        let first = map(length);
        if first.is_null() || first.addr().is_multiple_of(align) {
            return first;
        }
        // SAFETY: the mapping was just made, with this length, and nobody has it.
        unsafe { give(first, length) };
        // With room for an aligned start, without the two ends.
        let whole = map(length + align);
        if whole.is_null() {
            return whole;
        }
        let before = whole.addr().next_multiple_of(align) - whole.addr();
        // SAFETY: `before < align`, so the aligned block and both ends are inside
        // the mapping; the ends are whole pages, because `align` and `length` are
        // multiples of one, and nobody has them.
        unsafe {
            let block = whole.add(before);
            if before > 0 {
                give(whole, before);
            }
            give(block.add(length), align - before);
            block
        }
    }

    pub fn page_size() -> usize {
        // SAFETY: it only answers.
        unsafe { getpagesize() as usize }
    }

    /// # Safety
    ///
    /// Whole pages, inside a mapping of [`map`], which nobody uses.
    pub unsafe fn discard(pages: *mut u8, length: usize) {
        // On Linux the advice drops the pages at once. On macOS it only marks
        // them, and they stay in the resident size; new ones in their place do
        // not. A failure leaves the old pages, which is as good.
        #[cfg(target_os = "linux")]
        // SAFETY: the caller's contract. `MADV_DONTNEED` is 4.
        unsafe {
            madvise(pages.cast(), length, 4)
        };
        #[cfg(target_os = "macos")]
        // SAFETY: the caller's contract; `MAP_FIXED` (0x10) replaces only the
        // range given.
        unsafe {
            mmap(
                pages.cast(),
                length,
                READ_WRITE,
                PRIVATE_ANONYMOUS | 0x10,
                -1,
                0,
            )
        };
    }

    /// # Safety
    ///
    /// The pages came from [`map`] and nobody uses them any more.
    pub unsafe fn give(pages: *mut u8, length: usize) {
        // SAFETY: the caller's contract.
        unsafe { munmap(pages.cast(), length) };
    }
}

#[cfg(not(all(
    any(target_os = "macos", target_os = "linux"),
    target_pointer_width = "64"
)))]
mod system {
    use std::alloc::{GlobalAlloc, Layout, System};

    pub fn take(length: usize, align: usize) -> *mut u8 {
        match Layout::from_size_align(length, align) {
            // SAFETY: the length is not zero.
            Ok(layout) => unsafe { System.alloc_zeroed(layout) },
            Err(_) => std::ptr::null_mut(),
        }
    }
}

/// `length` zeroed bytes at a multiple of `align`, or null. Both are multiples of
/// [`PAGE`], and `align` is a power of two.
pub fn take(length: usize, align: usize) -> *mut u8 {
    debug_assert!(length > 0 && length.is_multiple_of(PAGE) && align.is_multiple_of(PAGE));
    system::take(length, align)
}

/// Gives back what [`take`] gave.
///
/// # Safety
///
/// `pages` came from [`take`] with the same `length` and `align`, and nobody uses
/// it any more.
pub unsafe fn give(pages: *mut u8, length: usize, align: usize) {
    #[cfg(all(
        any(target_os = "macos", target_os = "linux"),
        target_pointer_width = "64"
    ))]
    {
        let _ = align;
        // SAFETY: the caller's contract.
        unsafe { system::give(pages, length) };
    }
    #[cfg(not(all(
        any(target_os = "macos", target_os = "linux"),
        target_pointer_width = "64"
    )))]
    {
        use std::alloc::{GlobalAlloc, Layout, System};
        // SAFETY: `take` made the same layout, so it is valid; the rest is the
        // caller's contract.
        unsafe { System.dealloc(pages, Layout::from_size_align_unchecked(length, align)) };
    }
}

/// Gives the memory of `length` bytes at `pages` back and keeps the addresses,
/// which read as zeros from then on. Both are multiples of `granule`, for which
/// [`can_discard`] said yes.
///
/// # Safety
///
/// The range is inside what one [`take`] gave, and nobody uses it.
pub unsafe fn discard(pages: *mut u8, length: usize) {
    #[cfg(all(
        any(target_os = "macos", target_os = "linux"),
        target_pointer_width = "64"
    ))]
    // SAFETY: the caller's contract.
    unsafe {
        system::discard(pages, length)
    };
    #[cfg(not(all(
        any(target_os = "macos", target_os = "linux"),
        target_pointer_width = "64"
    )))]
    let _ = (pages, length);
}

/// Can [`discard`] give back blocks of `granule` bytes, at multiples of it?
pub fn can_discard(granule: usize) -> bool {
    #[cfg(all(
        any(target_os = "macos", target_os = "linux"),
        target_pointer_width = "64"
    ))]
    {
        granule.is_multiple_of(system::page_size())
    }
    #[cfg(not(all(
        any(target_os = "macos", target_os = "linux"),
        target_pointer_width = "64"
    )))]
    {
        let _ = granule;
        false
    }
}

/// A multiple of the page of every system here (16 KiB on the Macs, up to 64 KiB
/// on Linux for ARM).
pub const PAGE: usize = 64 << 10;
