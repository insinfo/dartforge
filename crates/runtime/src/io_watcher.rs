// Native runtime: file watching in `dart:io` (`FileSystemEntity.watch`, the VM's
// `runtime/bin/file_system_watcher_*.cc`).
//
// The contract is that of `_FileSystemWatcher` in `file_patch.dart`, which is not
// replaced: `_initWatcher` returns the watcher's descriptor, `_listenOnSocket`
// hands it to the event handler as an internal socket (`_NativeSocket.watch`)
// and, on each ready read, `_readEvents` returns the events as
// `[mask, cookie, name or null, is move target, path id]`, with the mask in the
// bits of `FileSystemEvent` (`create` 1, `modify` 2, `delete` 4, `move` 8,
// `_modifyAttributes` 16, `_deleteSelf` 32, `_isDir` 64).
//
// Linux: inotify, like the VM. The descriptor belongs to the internal socket that
// `_listenOnSocket` creates right after `_initWatcher`: closing that socket (by
// the event handler) releases the descriptor, and `_closeWatcher` does not close
// it again — closing twice could close a descriptor already reused by another
// open.
//
// Windows: `ReadDirectoryChangesW` on the completion port, like the VM
// (`file_system_watcher_win.cc`). There is no watcher descriptor (`Init` is 0):
// each path is a directory handle (`DirectoryWatchHandle`, in
// `io_windows_events.rs`), and its pointer is the path id and that of the
// internal socket. `_unwatchPath` stops reading and closes the handle; the
// reference stays with the socket, which Dart closes right after. The events
// carry neither "is directory" (`_Win32FileSystemWatcher` checks the disk) nor
// rename pairs (the cookie is always 1, and Dart pairs them).
//
// macOS: FSEvents, like the VM (`file_system_watcher_macos.cc`). The watcher
// (`Init`) is a thread with a `CFRunLoop`; each path is an `FSEventStream`
// (per-file events, 0.1 s latency) scheduled on that loop and a pipe: the
// *callback* writes each event into the pipe as the VM's `FSEvent` (exists, flags,
// relative path with `PATH_MAX` bytes), and the read end is the path's internal
// socket. FSEvents comes from `CoreServices`, loaded on the first watch
// (`dlopen`): no program that does not watch files loads the framework, and the
// link does not ask for it.

/// The `FileSystemEvent` bits (and the internal ones of `_FileSystemWatcher`).
#[cfg(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    windows
))]
#[allow(dead_code)]
mod fs_event {
    pub const CREATE: i64 = 1 << 0;
    pub const MODIFY_CONTENT: i64 = 1 << 1;
    pub const DELETE: i64 = 1 << 2;
    pub const MOVER: i64 = 1 << 3;
    pub const MODIFY_ATTRIBUTES: i64 = 1 << 4;
    pub const DELETE_SELF: i64 = 1 << 5;
    pub const IS_DIRECTORY: i64 = 1 << 6;
    /// The path is the target of a move (3.14).
    pub const MOVED_TO: i64 = 1 << 7;
}

#[cfg(any(target_os = "linux", target_os = "android"))]
mod inotify {
    pub const IN_MODIFY: u32 = 0x0000_0002;
    pub const IN_ATTRIB: u32 = 0x0000_0004;
    pub const IN_CLOSE_WRITE: u32 = 0x0000_0008;
    pub const IN_MOVED_FROM: u32 = 0x0000_0040;
    pub const IN_MOVED_TO: u32 = 0x0000_0080;
    pub const IN_MOVE: u32 = IN_MOVED_FROM | IN_MOVED_TO;
    pub const IN_CREATE: u32 = 0x0000_0100;
    pub const IN_DELETE: u32 = 0x0000_0200;
    pub const IN_DELETE_SELF: u32 = 0x0000_0400;
    pub const IN_MOVE_SELF: u32 = 0x0000_0800;
    pub const IN_IGNORED: u32 = 0x0000_8000;
    pub const IN_ISDIR: u32 = 0x4000_0000;
    pub const IN_NONBLOCK: i32 = 0o4000;
    pub const IN_CLOEXEC: i32 = 0o2_000_000;
    /// `sizeof(struct inotify_event)`: `wd`, `mask`, `cookie`, `len`.
    pub const EVENT_SIZE: usize = 16;

    unsafe extern "C" {
        pub fn inotify_init1(flags: i32) -> i32;
        pub fn inotify_add_watch(fd: i32, file_path: *const std::ffi::c_char, mask: u32) -> i32;
        pub fn inotify_rm_watch(fd: i32, wd: i32) -> i32;
    }
}

/// The `ReadDirectoryChangesW` filters and the `FILE_NOTIFY_INFORMATION` actions.
#[cfg(windows)]
mod notification {
    pub const FILE_NOTIFY_CHANGE_FILE_NAME: u32 = 0x0000_0001;
    pub const FILE_NOTIFY_CHANGE_DIR_NAME: u32 = 0x0000_0002;
    pub const FILE_NOTIFY_CHANGE_LAST_WRITE: u32 = 0x0000_0010;
    pub const FILE_ACTION_ADDED: u32 = 1;
    pub const FILE_ACTION_REMOVED: u32 = 2;
    pub const FILE_ACTION_MODIFIED: u32 = 3;
    pub const FILE_ACTION_RENAMED_OLD_NAME: u32 = 4;
    pub const FILE_ACTION_RENAMED_NEW_NAME: u32 = 5;
    /// `NextEntryOffset`, `Action` and `FileNameLength` before the name.
    pub const HEADER: usize = 12;
}

/// `FileSystemWatcher::IsSupported`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_IsSupported() -> u8 {
    u8::from(cfg!(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        windows
    )))
}

/// `FileSystemWatcher::Init`: the inotify descriptor, non-blocking; throws the
/// `OSError`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_InitWatcher() -> i64 {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // SAFETY: call without pointers.
        let fd = unsafe { inotify::inotify_init1(inotify::IN_CLOEXEC | inotify::IN_NONBLOCK) };
        if fd < 0 {
            throw_os_error(&last_error());
            return 0;
        }
        i64::from(fd)
    }
    // Windows: `FileSystemWatcher::Init` returns 0; the watcher is each path.
    #[cfg(windows)]
    {
        0
    }
    // macOS: the `CFRunLoop` thread (`FSEventsWatcher`).
    #[cfg(target_os = "macos")]
    {
        match fsevents::Watcher::start() {
            Ok(o) => Box::into_raw(o) as i64,
            Err(e) => {
                throw_os_error(&e);
                0
            }
        }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        windows
    )))]
    {
        throw_os_error(&OsError::invalid_argument());
        0
    }
}

/// `FileSystemWatcher::Close`: on Linux the descriptor belongs to the internal
/// socket (see the header), and on Windows there is no watcher; on macOS, stops
/// the `CFRunLoop` and waits for its thread.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_CloseWatcher(id: i64) {
    #[cfg(target_os = "macos")]
    if id != 0 {
        // SAFETY: `id` came from `InitWatcher`'s `Box::into_raw`, and Dart closes
        // each watcher once.
        drop(unsafe { Box::from_raw(id as *mut fsevents::Watcher) });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = id;
}

/// `FileSystemWatcher::WatchPath`: the path's `wd`, with the requested events (and
/// always `IN_DELETE_SELF | IN_MOVE_SELF`); throws the `OSError`. inotify does not
/// watch subdirectories: `recursive` is ignored, as in the VM.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_WatchPath(
    id: i64,
    _ns: i64,
    file_path: i64,
    events: i64,
    recursive: u8,
) -> i64 {
    let name = utf8_of_string(file_path);
    if let Err(e) = checked_name(&name) {
        throw_os_error(&e);
        return 0;
    }
    let recursive = recursive != 0;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let _ = recursive;
        use inotify::*;
        let mut mask = IN_DELETE_SELF | IN_MOVE_SELF;
        if events & fs_event::CREATE != 0 {
            mask |= IN_CREATE;
        }
        if events & fs_event::MODIFY_CONTENT != 0 {
            mask |= IN_CLOSE_WRITE | IN_ATTRIB | IN_MODIFY;
        }
        if events & fs_event::DELETE != 0 {
            mask |= IN_DELETE;
        }
        if events & fs_event::MOVER != 0 {
            mask |= IN_MOVE;
        }
        let Ok(c) = std::ffi::CString::new(name) else {
            throw_os_error(&OsError::invalid_argument());
            return 0;
        };
        // SAFETY: `c` is a valid C path.
        let wd = unsafe { inotify_add_watch(id as i32, c.as_ptr(), mask) };
        if wd < 0 {
            throw_os_error(&last_error());
            return 0;
        }
        i64::from(wd)
    }
    #[cfg(windows)]
    {
        use notification::*;
        let _ = id;
        let mut filter_obj = 0;
        if events & (fs_event::CREATE | fs_event::MOVER | fs_event::DELETE) != 0 {
            filter_obj |= FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME;
        }
        if events & fs_event::MODIFY_CONTENT != 0 {
            filter_obj |= FILE_NOTIFY_CHANGE_LAST_WRITE;
        }
        match watch_directory(&String::from_utf8_lossy(&name), filter_obj, recursive) {
            Ok(d) => d,
            Err(e) => {
                throw_os_error(&e);
                0
            }
        }
    }
    // macOS: all events (Dart filters by the path's mask).
    #[cfg(target_os = "macos")]
    {
        let _ = events;
        // SAFETY: `id` is the live watcher from `InitWatcher`.
        let observer = unsafe { &*(id as *const fsevents::Watcher) };
        match observer.watch_path(&name, recursive) {
            Ok(no) => no,
            Err(e) => {
                throw_os_error(&e);
                0
            }
        }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        windows
    )))]
    {
        let _ = (id, name, events, recursive);
        throw_os_error(&OsError::invalid_argument());
        0
    }
}

/// `FileSystemWatcher::UnwatchPath`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_UnwatchPath(id: i64, file_path: i64) {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    // SAFETY: call without pointers; an already removed `wd` only gives `EINVAL`.
    unsafe {
        inotify::inotify_rm_watch(id as i32, file_path as i32);
    }
    #[cfg(windows)]
    {
        let _ = id;
        stop_watch(file_path);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = id;
        fsevents::stop(file_path);
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        windows
    )))]
    let _ = (id, file_path);
}

/// `FileSystemWatcher::GetSocketId`: on Linux, the descriptor itself; on Windows,
/// the path's handle; on macOS, the read end of the path's pipe.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_GetSocketId(id: i64, file_path: i64) -> i64 {
    #[cfg(target_os = "macos")]
    {
        let _ = id;
        fsevents::read_descriptor(file_path).map_or(-1, i64::from)
    }
    #[cfg(not(target_os = "macos"))]
    if cfg!(windows) { file_path } else { id }
}

/// The `FileSystemEvent` mask of an inotify event (`InotifyEventToMask`).
#[cfg(any(target_os = "linux", target_os = "android"))]
fn inotify_mask(m: u32) -> i64 {
    use inotify::*;
    let mut r = 0;
    if m & IN_CLOSE_WRITE != 0 {
        r |= fs_event::MODIFY_CONTENT;
    }
    if m & IN_ATTRIB != 0 {
        r |= fs_event::MODIFY_ATTRIBUTES;
    }
    if m & IN_CREATE != 0 {
        r |= fs_event::CREATE;
    }
    if m & IN_MOVE != 0 {
        r |= fs_event::MOVER;
    }
    if m & IN_DELETE != 0 {
        r |= fs_event::DELETE;
    }
    if m & (IN_DELETE_SELF | IN_MOVE_SELF) != 0 {
        r |= fs_event::DELETE_SELF;
    }
    if m & IN_ISDIR != 0 {
        r |= fs_event::IS_DIRECTORY;
    }
    r
}

/// The size of the inotify read: several events at once (each one fits in
/// `16 + NAME_MAX + 1` bytes, and the system never splits an event).
#[cfg(any(target_os = "linux", target_os = "android"))]
const EVENT_READ_SIZE: usize = 4096;

/// `FileSystemWatcher::ReadEvents`: the ready events (an empty list when there are
/// none, which ends the `_listenOnSocket` read loop); throws the `OSError`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_FileSystemWatcher_ReadEvents(id: i64, file_path: i64) -> i64 {
    ready_events(id, file_path, Layout::V36)
}

/// The same events for the libraries of Dart 3.14 (`native_sdk/3.14/io/file_patch.dart`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_FileSystemWatcher_events(
    id: i64,
    file_path: i64,
) -> i64 {
    ready_events(id, file_path, Layout::V314)
}

/// The finalizer of `_WatchedPath` (`FileSystemWatcher::DestroyWatch` of Dart 3.14): an
/// isolate that ends with the path still watched. A path already released is ignored.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_file_watch_destroy(file_path: i64) {
    if cfg!(any(windows, target_os = "macos")) {
        dartforge_native_FileSystemWatcher_UnwatchPath(0, file_path);
    }
}

/// How the library of the program reads an event.
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    /// `[flags, cookie, path, is the target of a move, path id]`.
    V36,
    /// `[flags, cookie, path, path id]`: the target of a move is a flag, a write to
    /// an open file counts as a modification on Linux, and macOS has no cookie.
    V314,
}

#[cfg(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    windows
))]
fn event_of(layout: Layout, flags: i64, cookie: i64, text: i64, target: bool, path_id: i64) -> i64 {
    match layout {
        Layout::V36 => dart_fixed_list(&[
            dart_int(flags),
            dart_int(cookie),
            text,
            dart_bool(target),
            dart_int(path_id),
        ]),
        Layout::V314 => {
            let moved = flags & fs_event::MOVER != 0 && target;
            let flags = if moved {
                flags | fs_event::MOVED_TO
            } else {
                flags
            };
            dart_fixed_list(&[dart_int(flags), dart_int(cookie), text, dart_int(path_id)])
        }
    }
}

fn ready_events(id: i64, file_path: i64, layout: Layout) -> i64 {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use inotify::*;
        let _ = file_path;
        let mut buf = vec![0u8; EVENT_READ_SIZE];
        let read_list = match read_from_socket(id, &mut buf) {
            Ok(n) => n,
            Err(e) => {
                throw_os_error(&e);
                return 0;
            }
        };
        let mut events: Vec<i64> = Vec::new();
        let mut p = 0;
        while p + EVENT_SIZE <= read_list {
            let field = |i: usize| u32::from_ne_bytes(buf[p + i..p + i + 4].try_into().unwrap());
            let (wd, mask, cookie, size) =
                (field(0) as i32, field(4), field(8), field(12) as usize);
            let name = &buf[p + EVENT_SIZE..(p + EVENT_SIZE + size).min(read_list)];
            p += EVENT_SIZE + size;
            if mask & IN_IGNORED != 0 {
                continue;
            }
            let name = &name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())];
            let event = with_roots(&events, || {
                let text = if size > 0 {
                    allocate_str(&String::from_utf8_lossy(name))
                } else {
                    0
                };
                with_roots(&[text], || {
                    let mut flags = inotify_mask(mask);
                    if layout == Layout::V314 && mask & IN_MODIFY != 0 {
                        flags |= fs_event::MODIFY_CONTENT;
                    }
                    event_of(
                        layout,
                        flags,
                        i64::from(cookie),
                        text,
                        mask & IN_MOVED_TO != 0,
                        i64::from(wd),
                    )
                })
            });
            events.push(event);
        }
        with_roots(&events, || dart_fixed_list(&events))
    }
    #[cfg(windows)]
    {
        use notification::*;
        let _ = id;
        let buf = match directory_events(file_path) {
            Ok(b) => b,
            Err(e) => {
                throw_os_error(&e);
                return 0;
            }
        };
        let field = |i: usize| u32::from_ne_bytes(buf[i..i + 4].try_into().unwrap());
        let mut events: Vec<i64> = Vec::new();
        let mut p = 0;
        while p + HEADER <= buf.len() {
            let (next_offset, action, size) =
                (field(p) as usize, field(p + 4), field(p + 8) as usize);
            let end = (p + HEADER + size).min(buf.len());
            let name: Vec<u16> = buf[p + HEADER..end]
                .chunks_exact(2)
                .map(|b| u16::from_ne_bytes([b[0], b[1]]))
                .collect();
            let mask = match action {
                FILE_ACTION_ADDED => fs_event::CREATE,
                FILE_ACTION_REMOVED => fs_event::DELETE,
                FILE_ACTION_MODIFIED => fs_event::MODIFY_CONTENT,
                FILE_ACTION_RENAMED_OLD_NAME | FILE_ACTION_RENAMED_NEW_NAME => fs_event::MOVER,
                _ => 0,
            };
            let event = with_roots(&events, || {
                let text = allocate_str(&String::from_utf16_lossy(&name));
                with_roots(&[text], || {
                    // Cookie 1 for all, like the VM: Dart pairs the renames. "Is
                    // target" is true for all in 3.6 and right in 3.14.
                    let target = layout == Layout::V36 || action == FILE_ACTION_RENAMED_NEW_NAME;
                    event_of(layout, mask, 1, text, target, file_path)
                })
            });
            events.push(event);
            if next_offset == 0 {
                break;
            }
            p += next_offset;
        }
        with_roots(&events, || dart_fixed_list(&events))
    }
    #[cfg(target_os = "macos")]
    {
        let _ = id;
        let Some(fd) = fsevents::read_descriptor(file_path) else {
            return dart_fixed_list(&[]);
        };
        // Only whole records (`FDUtils::AvailableBytes` / size), like the VM: a
        // record larger than `PIPE_BUF` may arrive in parts.
        let n = (available_bytes(i64::from(fd)).max(0) as usize) / fsevents::RECORD_SIZE;
        let mut events: Vec<i64> = Vec::new();
        let mut rec = vec![0u8; fsevents::RECORD_SIZE];
        for _ in 0..n {
            let mut read_so_far = 0;
            while read_so_far < rec.len() {
                match read_from_socket(i64::from(fd), &mut rec[read_so_far..]) {
                    Ok(0) => break,
                    Ok(k) => read_so_far += k,
                    Err(e) => {
                        throw_os_error(&e);
                        return 0;
                    }
                }
            }
            if read_so_far < rec.len() {
                break;
            }
            let (mask, name) = fsevents::registry_event(&rec);
            let event = with_roots(&events, || {
                let text = allocate_str(&String::from_utf8_lossy(name));
                with_roots(&[text], || {
                    // Cookie 1 and "is target" true, like the VM of 3.6.
                    event_of(
                        layout,
                        mask,
                        i64::from(layout == Layout::V36),
                        text,
                        true,
                        file_path,
                    )
                })
            });
            events.push(event);
        }
        with_roots(&events, || dart_fixed_list(&events))
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        windows
    )))]
    {
        let _ = (id, file_path, layout == Layout::V314);
        dart_fixed_list(&[])
    }
}

/// macOS FSEvents (the VM's `file_system_watcher_macos.cc`).
#[cfg(target_os = "macos")]
mod fsevents {
    use std::ffi::{c_char, c_void};

    type Ref = *const c_void;

    /// macOS `PATH_MAX`.
    const PATH_MAX: usize = 1024;
    /// The VM's `FSEvent`: `exists`, `flags` and the relative path.
    pub const RECORD_SIZE: usize = PATH_MAX + 8;

    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
    const K_FS_EVENT_STREAM_EVENT_ID_SINCE_NOW: u64 = u64::MAX;
    const K_FS_EVENT_STREAM_CREATE_FLAG_FILE_EVENTS: u32 = 0x10;
    const ITEM_CREATED: u32 = 0x100;
    const ITEM_REMOVED: u32 = 0x200;
    const ITEM_RENAMED: u32 = 0x800;
    const ITEM_MODIFIED: u32 = 0x1000;
    const ITEM_XATTR_MOD: u32 = 0x8000;
    const ITEM_IS_DIR: u32 = 0x2_0000;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(a: Ref, s: *const c_char, encoding: u32) -> Ref;
        fn CFArrayCreate(a: Ref, value_list: *const Ref, n: isize, callbacks: Ref) -> Ref;
        fn CFRelease(r: Ref);
        fn CFRetain(r: Ref) -> Ref;
        fn CFRunLoopGetCurrent() -> Ref;
        fn CFRunLoopRun();
        fn CFRunLoopStop(rl: Ref);
        fn CFRunLoopWakeUp(rl: Ref);
        fn CFRunLoopTimerCreate(
            a: Ref,
            when: f64,
            interval: f64,
            flag_bits: u64,
            order: isize,
            cb: extern "C" fn(Ref, *mut c_void),
            context: *mut TimerContext,
        ) -> Ref;
        fn CFRunLoopAddTimer(rl: Ref, t: Ref, mode: Ref);
        fn CFAbsoluteTimeGetCurrent() -> f64;
        static kCFRunLoopDefaultMode: Ref;
        static kCFRunLoopCommonModes: Ref;
    }

    unsafe extern "C" {
        fn dlopen(file_path: *const c_char, mode: i32) -> *mut c_void;
        fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
        fn close(fd: i32) -> i32;
    }

    /// `CFRunLoopTimerContext`.
    #[repr(C)]
    struct TimerContext {
        version: isize,
        info: *mut c_void,
        retain: Ref,
        release: Ref,
        description: Ref,
    }

    /// `FSEventStreamContext`.
    #[repr(C)]
    struct StreamContext {
        version: isize,
        info: *mut c_void,
        retain: Ref,
        release: Option<extern "C" fn(*const c_void)>,
        description: Ref,
    }

    type Callback = extern "C" fn(Ref, *mut c_void, usize, *mut c_void, *const u32, *const u64);

    /// The FSEvents functions (`CoreServices`).
    struct Functions {
        create: unsafe extern "C" fn(Ref, Callback, *mut StreamContext, Ref, u64, f64, u32) -> Ref,
        schedule: unsafe extern "C" fn(Ref, Ref, Ref),
        start: unsafe extern "C" fn(Ref) -> u8,
        drain: unsafe extern "C" fn(Ref),
        stop: unsafe extern "C" fn(Ref),
        invalidate: unsafe extern "C" fn(Ref),
        free: unsafe extern "C" fn(Ref),
    }

    fn functions() -> Result<&'static Functions, super::OsError> {
        static F: std::sync::OnceLock<Option<Functions>> = std::sync::OnceLock::new();
        F.get_or_init(|| {
            // SAFETY: valid C path; each symbol has FSEvents' documented
            // signature.
            unsafe {
                let h = dlopen(
                    c"/System/Library/Frameworks/CoreServices.framework/CoreServices".as_ptr(),
                    1,
                );
                if h.is_null() {
                    return None;
                }
                let s = |n: &std::ffi::CStr| {
                    let p = dlsym(h, n.as_ptr());
                    (!p.is_null()).then_some(p)
                };
                Some(Functions {
                    create: std::mem::transmute::<*mut c_void, _>(s(c"FSEventStreamCreate")?),
                    schedule: std::mem::transmute::<*mut c_void, _>(s(
                        c"FSEventStreamScheduleWithRunLoop",
                    )?),
                    start: std::mem::transmute::<*mut c_void, _>(s(c"FSEventStreamStart")?),
                    drain: std::mem::transmute::<*mut c_void, _>(s(c"FSEventStreamFlushSync")?),
                    stop: std::mem::transmute::<*mut c_void, _>(s(c"FSEventStreamStop")?),
                    invalidate: std::mem::transmute::<*mut c_void, _>(s(
                        c"FSEventStreamInvalidate",
                    )?),
                    free: std::mem::transmute::<*mut c_void, _>(s(c"FSEventStreamRelease")?),
                })
            }
        })
        .as_ref()
        .ok_or_else(super::OsError::invalid_argument)
    }

    /// The `FSEventsWatcher`: the `CFRunLoop` thread where the streams run.
    pub struct Watcher {
        run_loop: usize,
        thread_handle: Option<std::thread::JoinHandle<()>>,
    }

    extern "C" fn nothing(_t: Ref, _i: *mut c_void) {}

    extern "C" fn stop_loop(_t: Ref, info: *mut c_void) {
        // SAFETY: `info` is the watcher's `CFRunLoop`, retained by it.
        unsafe { CFRunLoopStop(info as Ref) };
    }

    impl Watcher {
        /// Starts the thread and waits for its loop to exist.
        pub fn start() -> Result<Box<Watcher>, super::OsError> {
            let (tx, rx) = std::sync::mpsc::channel::<usize>();
            let thread_handle = std::thread::Builder::new()
                .name("dart:io FileWatcher".into())
                .spawn(move || {
                    // SAFETY: this thread's loop; the empty timer keeps it alive
                    // (without sources `CFRunLoopRun` returns right away).
                    unsafe {
                        let run_loop = CFRunLoopGetCurrent();
                        CFRetain(run_loop);
                        let t = CFRunLoopTimerCreate(
                            std::ptr::null(),
                            CFAbsoluteTimeGetCurrent() + 1.0,
                            1.0,
                            0,
                            0,
                            nothing,
                            std::ptr::null_mut(),
                        );
                        CFRunLoopAddTimer(run_loop, t, kCFRunLoopCommonModes);
                        CFRelease(t);
                        let _ = tx.send(run_loop as usize);
                        CFRunLoopRun();
                    }
                })
                .map_err(|e| super::OsError::of(&e))?;
            let run_loop = rx.recv().map_err(|_| super::OsError::invalid_argument())?;
            Ok(Box::new(Watcher {
                run_loop,
                thread_handle: Some(thread_handle),
            }))
        }

        /// `AddPath`: the pipe, the real path and the stream; returns the path id
        /// (the node).
        pub fn watch_path(&self, file_path: &[u8], recursive: bool) -> Result<i64, super::OsError> {
            use std::os::unix::ffi::OsStrExt;
            let f = functions()?;
            let [read_side, write_side] = super::cloexec_pipe()?;
            super::set_nonblocking(read_side);
            // The real path (`realpath`): FSEvents delivers already resolved paths
            // (`/private/var/…` for `/var/…`).
            let raw = std::ffi::OsStr::from_bytes(file_path);
            let real = std::fs::canonicalize(raw)
                .map(|p| p.as_os_str().as_bytes().to_vec())
                .unwrap_or_else(|_| file_path.to_vec());
            let c = std::ffi::CString::new(real.clone())
                .map_err(|_| super::OsError::invalid_argument())?;
            // SAFETY: `c` is a valid C string.
            let text = unsafe {
                CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), K_CF_STRING_ENCODING_UTF8)
            };
            let no = Box::into_raw(Box::new(No {
                base: real.len(),
                text,
                read_side,
                write_side,
                recursive,
                stream: std::ptr::null(),
            }));
            DESCRIPTORS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(no as i64, read_side);
            let mut context = StreamContext {
                version: 0,
                info: no.cast(),
                retain: std::ptr::null(),
                release: Some(free_node),
                description: std::ptr::null(),
            };
            // SAFETY: the FSEvents functions with the documented types; the node
            // lives until the context's `release` (the stream freed).
            unsafe {
                let list = CFArrayCreate(std::ptr::null(), &(*no).text, 1, std::ptr::null());
                let stream = (f.create)(
                    std::ptr::null(),
                    on_event,
                    &mut context,
                    list,
                    K_FS_EVENT_STREAM_EVENT_ID_SINCE_NOW,
                    0.10,
                    K_FS_EVENT_STREAM_CREATE_FLAG_FILE_EVENTS,
                );
                CFRelease(list);
                (*no).stream = stream;
                (f.schedule)(stream, self.run_loop as Ref, kCFRunLoopDefaultMode);
                (f.start)(stream);
                (f.drain)(stream);
            }
            Ok(no as i64)
        }
    }

    impl Drop for Watcher {
        /// `Stop`: schedules the stop on the loop itself and waits for the thread.
        fn drop(&mut self) {
            let run_loop = self.run_loop as Ref;
            let mut context = TimerContext {
                version: 0,
                info: run_loop as *mut c_void,
                retain: std::ptr::null(),
                release: std::ptr::null(),
                description: std::ptr::null(),
            };
            // SAFETY: the loop is retained until here; the timer copies the
            // context.
            unsafe {
                let t =
                    CFRunLoopTimerCreate(std::ptr::null(), 0.0, 0.0, 0, 0, stop_loop, &mut context);
                CFRunLoopAddTimer(run_loop, t, kCFRunLoopCommonModes);
                CFRelease(t);
                CFRunLoopWakeUp(run_loop);
            }
            if let Some(f) = self.thread_handle.take() {
                let _ = f.join();
            }
            // SAFETY: the retain done by the thread.
            unsafe { CFRelease(run_loop) };
        }
    }

    /// A watched path (`FSEventsWatcher::Node`).
    struct No {
        /// The size of the real path (the prefix removed from each event).
        base: usize,
        text: Ref,
        read_side: i32,
        write_side: i32,
        recursive: bool,
        stream: Ref,
    }

    /// The read end of each live path's pipe, by id: Dart may ask for events after
    /// `UnwatchPath`, when the node no longer exists.
    static DESCRIPTORS: std::sync::Mutex<std::collections::BTreeMap<i64, i32>> =
        std::sync::Mutex::new(std::collections::BTreeMap::new());

    /// The read descriptor of path `id`, if it is still watched.
    pub fn read_descriptor(id: i64) -> Option<i32> {
        DESCRIPTORS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&id)
            .copied()
    }

    /// `UnwatchPath`: stops and frees the stream (the context's `release` frees
    /// the node and closes the pipe's write end).
    pub fn stop(id: i64) {
        if DESCRIPTORS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id)
            .is_none()
        {
            return;
        }
        let Ok(f) = functions() else { return };
        // SAFETY: the node is alive until the stream is freed, the last call.
        unsafe {
            let stream = (*(id as *const No)).stream;
            (f.stop)(stream);
            (f.invalidate)(stream);
            (f.free)(stream);
        }
    }

    extern "C" fn free_node(info: *const c_void) {
        // SAFETY: `info` is the `Box` from `watch_path`, freed once (when the
        // stream stops existing).
        let no = unsafe { Box::from_raw(info as *mut No) };
        // SAFETY: the write end belongs only to this node; the string was created in it.
        unsafe {
            close(no.write_side);
            CFRelease(no.text);
        }
    }

    /// The stream's *callback*, on the watcher thread: each event becomes a record
    /// in the pipe (the path relative to the watched one; outside recursive mode,
    /// only those of the directory itself).
    extern "C" fn on_event(
        _stream: Ref,
        info: *mut c_void,
        n: usize,
        paths: *mut c_void,
        flag_bits: *const u32,
        _ids: *const u64,
    ) {
        use std::os::unix::ffi::OsStrExt;
        // SAFETY: `info` is the live node (the stream keeps it); `paths` and
        // `flag_bits` have `n` items.
        let no = unsafe { &*(info as *const No) };
        let paths = paths as *const *const c_char;
        for i in 0..n {
            // SAFETY: see above.
            let (c, flags) = unsafe {
                (
                    std::ffi::CStr::from_ptr(*paths.add(i)).to_bytes(),
                    *flag_bits.add(i),
                )
            };
            let exists = std::fs::symlink_metadata(std::ffi::OsStr::from_bytes(c)).is_ok();
            let mut rest = &c[no.base.min(c.len())..];
            if !rest.is_empty() {
                rest = &rest[1..];
            }
            if !no.recursive && rest.contains(&b'/') {
                continue;
            }
            let mut rec = [0u8; RECORD_SIZE];
            rec[..4].copy_from_slice(&u32::from(exists).to_ne_bytes());
            rec[4..8].copy_from_slice(&flags.to_ne_bytes());
            let k = rest.len().min(PATH_MAX - 1);
            rec[8..8 + k].copy_from_slice(&rest[..k]);
            super::write_blocking(no.write_side, &rec);
        }
    }

    /// The `FileSystemEvent` mask and the name of a record (the VM's
    /// `FileSystemWatcher::ReadEvents`).
    pub fn registry_event(r: &[u8]) -> (i64, &[u8]) {
        use super::fs_event::*;
        let exists = u32::from_ne_bytes(r[..4].try_into().unwrap()) != 0;
        let flags = u32::from_ne_bytes(r[4..8].try_into().unwrap());
        let file_path = &r[8..];
        let name = &file_path[..file_path
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(file_path.len())];
        let mut mask = 0;
        if flags & ITEM_RENAMED != 0 {
            mask |= if name.is_empty() {
                DELETE_SELF
            } else if exists {
                CREATE
            } else {
                DELETE
            };
        }
        if flags & ITEM_MODIFIED != 0 {
            mask |= MODIFY_CONTENT;
        }
        if flags & ITEM_XATTR_MOD != 0 {
            mask |= MODIFY_ATTRIBUTES;
        }
        if flags & ITEM_CREATED != 0 {
            mask |= CREATE;
        }
        if flags & ITEM_IS_DIR != 0 {
            mask |= IS_DIRECTORY;
        }
        if flags & ITEM_REMOVED != 0 {
            mask |= if name.is_empty() { DELETE_SELF } else { DELETE };
        }
        (mask, name)
    }
}
