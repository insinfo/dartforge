// sdk-3.14 linux: vm-wrong: UP137, the program never ends.
// A watch that fails leaves nothing running: the program ends, alone or beside
// a path that is still watched, which goes on (N262).
import 'dart:async';
import 'dart:io';

/// Whether the watch of `path`, which does not exist, is an error and its end.
/// macOS takes such a path.
Future<bool> refused(String path) async {
  if (Platform.isMacOS) return true;
  final received = <Object>[];
  final done = Completer<void>();
  Directory(path).watch().listen(received.add, onError: received.add, onDone: done.complete);
  await done.future;
  return received.length == 1 && received.single is PathNotFoundException;
}

Future<void> main() async {
  final base = Directory.systemTemp.createTempSync('df_watch');
  final missing = '${base.path}${Platform.pathSeparator}missing';
  print('alone: ${await refused(missing)}');

  final seen = Completer<void>();
  final subscription = base.watch(events: FileSystemEvent.create).listen((_) {
    if (!seen.isCompleted) seen.complete();
  });
  print('beside another: ${await refused(missing)}');
  await Future.delayed(const Duration(milliseconds: 200));
  File('${base.path}${Platform.pathSeparator}a').createSync();
  await seen.future;
  print('the other goes on');
  await subscription.cancel();

  print('after the other: ${await refused(missing)}');
  base.deleteSync(recursive: true);
}
