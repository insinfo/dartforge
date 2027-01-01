// Members of the file watcher of Dart 3.14 (`_internal/vm/bin/file_patch.dart`)
// over the watcher of the runtime (`io_watcher.rs`), which serves both versions.

part of "common_patch.dart";

@patch
abstract class _FileSystemWatcher {
  /// The events in the layout of `_NativeFSEvent`.
  @pragma("vm:external-name", "DartForge_FileSystemWatcher_events")
  external static List _readEvents(int watcherId, int pathId);

  @pragma("vm:external-name", "FileSystemWatcher_CloseWatcher")
  external static void _closeWatcher(int watcherId);

  @ffi.Native<ffi.Void Function(ffi.Pointer<ffi.Void>)>(
    symbol: "dartforge_file_watch_destroy",
  )
  external static void _destroyWatch(ffi.Pointer<ffi.Void> pathId);
}

abstract class _MultiplexingFileSystemWatcher extends _FileSystemWatcher {
  /// A path that cannot be watched does not leave the watcher running without one
  /// (UP137): the program would never end.
  @override
  _WatchedPath _startWatching(String path, int events, bool recursive) {
    _ensureWatcherIsRunning();
    final int pathId;
    try {
      pathId = super._watchPath(path, events, recursive);
    } catch (_) {
      if (_watchedPaths.isEmpty) _stopWatcher();
      rethrow;
    }
    return _watchedPaths[pathId] ??= _WatchedPath(pathId, path, events);
  }
}

/// macOS: the VM of 3.14 posts the events to a port. Here the runtime writes those
/// of each path to a pipe, read like the handle of a path on Windows.
class _FSEventStreamFileSystemWatcher extends _MultiplexingFileSystemWatcher {
  int? _id;

  @override
  int get _watcherId => _id!;

  @override
  void _ensureWatcherIsRunning() {
    _id ??= _FileSystemWatcher._initWatcher();
  }

  @override
  _WatchedPath _startWatching(String path, int events, bool recursive) {
    final watchedPath = super._startWatching(path, events, recursive);
    watchedPath.source ??=
        _eventsStreamFromSocket(
          _FileSystemWatcher._getSocketId(0, watchedPath.pathId),
          watchedPath.pathId,
        ).listen((events) {
          for (final event in events) {
            watchedPath.addEvent(event);
          }
          watchedPath.flushUnmatchedMoves();
        });
    return watchedPath;
  }

  @override
  FutureOr<void> _stopWatcher() {
    final id = _id!;
    _id = null;
    _FileSystemWatcher._closeWatcher(id);
  }
}
