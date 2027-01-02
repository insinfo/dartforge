// A file that is open cannot be deleted, renamed or replaced on Windows, and can on the
// other systems: the runtime opens it with the sharing of the VM.
import 'dart:io';

void attempt(String what, void Function() action) {
  try {
    action();
    print('  $what: done');
  } on FileSystemException catch (e) {
    // The message has the path of the destination.
    final message = e.message.split(" '").first;
    print('  $what: ${e.runtimeType} $message ${e.osError?.errorCode}');
  }
}

void main() {
  final top = Directory.systemTemp.createTempSync('dartforge_open');
  var count = 0;
  const modes = {
    'read': FileMode.read,
    'write': FileMode.write,
    'append': FileMode.append,
    'writeOnly': FileMode.writeOnly,
    'writeOnlyAppend': FileMode.writeOnlyAppend,
  };
  modes.forEach((name, mode) {
    print(name);
    void open(String what, void Function(Directory, File) action) {
      final dir = Directory('${top.path}/${count++}')..createSync();
      final file = File('${dir.path}/a')..writeAsStringSync('abc');
      final opened = file.openSync(mode: mode);
      attempt(what, () => action(dir, file));
      opened.closeSync();
    }

    open('delete', (dir, file) => file.deleteSync());
    open('rename', (dir, file) => file.renameSync('${dir.path}/b'));
    open('rename over it', (dir, file) {
      File('${dir.path}/b')
        ..writeAsStringSync('b')
        ..renameSync(file.path);
    });
    open('rename the directory', (dir, file) => dir.renameSync('${dir.path}x'));
    open(
      'delete the directory',
      (dir, file) => dir.deleteSync(recursive: true),
    );
    open(
      'open it again',
      (dir, file) => file.openSync(mode: FileMode.append).closeSync(),
    );
    open('read it', (dir, file) => file.readAsStringSync());
    open('copy it', (dir, file) => file.copySync('${dir.path}/b'));
    open('copy over it', (dir, file) {
      File('${dir.path}/b')
        ..writeAsStringSync('b')
        ..copySync(file.path);
    });
  });
  top.deleteSync(recursive: true);
  print('left: ${top.existsSync()}');
}
