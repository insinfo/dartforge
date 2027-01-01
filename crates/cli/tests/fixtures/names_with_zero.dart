// The names of files with a zero character are refused by every operation of
// dart:io, before anything changes on the disk. Prints only what is the same on
// every system.
import 'dart:async';
import 'dart:ffi' show DynamicLibrary;
import 'dart:io';
import 'dart:typed_data';

late final String base;
final sep = Platform.pathSeparator;
int wrong = 0;
final texts = <String>{};

Future<void> refused(String what, FutureOr<Object?> Function() run) async {
  try {
    final value = await run();
    print('$what: NOT REFUSED ($value)');
  } on FileSystemException catch (e) {
    texts.add('${e.osError?.message} ${e.osError?.errorCode}');
    return;
  } catch (e) {
    print('$what: ANOTHER ERROR ${e.runtimeType} $e');
  }
  wrong++;
}

Future<void> answers(String what, Object? expected, FutureOr<Object?> Function() run) async {
  Object? value;
  try {
    value = await run();
  } catch (e) {
    value = '${e.runtimeType} $e';
  }
  if (value == expected) return;
  print('$what: $value, not $expected');
  wrong++;
}

/// Everything under [base], with the contents.
String disk() {
  final lines = <String>[];
  for (final e in Directory(base).listSync(recursive: true, followLinks: false)) {
    final name = e.path.substring(base.length + 1);
    final content = e is File
        ? '${e.readAsStringSync()} ${e.lastModifiedSync()}'
        : e is Link
            ? e.targetSync()
            : 'directory';
    lines.add('$name: $content');
  }
  lines.sort();
  return lines.join('\n');
}

Future<void> files(String name) async {
  for (final f in [File(name), File.fromUri(Uri.file(name)), File.fromRawPath(Uint8List.fromList([...name.codeUnits, 0]))]) {
    await refused('readAsBytesSync', f.readAsBytesSync);
    await refused('readAsBytes', f.readAsBytes);
    await refused('readAsStringSync', f.readAsStringSync);
    await refused('readAsString', f.readAsString);
    await refused('readAsLinesSync', f.readAsLinesSync);
    await refused('readAsLines', f.readAsLines);
    await refused('openRead', () => f.openRead().drain<void>());
    await refused('openWrite', () {
      final sink = f.openWrite()..write('other');
      return sink.close();
    });
    for (final mode in [FileMode.read, FileMode.write, FileMode.append, FileMode.writeOnly, FileMode.writeOnlyAppend]) {
      await refused('openSync', () => f.openSync(mode: mode)..closeSync());
      await refused('open', () async => (await f.open(mode: mode)).close());
    }
    await refused('writeAsBytesSync', () => f.writeAsBytesSync([1]));
    await refused('writeAsBytes', () => f.writeAsBytes([1]));
    await refused('writeAsStringSync', () => f.writeAsStringSync('other'));
    await refused('writeAsString', () => f.writeAsString('other', mode: FileMode.append));
    await refused('createSync', f.createSync);
    await refused('create', f.create);
    await refused('createSync exclusive', () => f.createSync(exclusive: true));
    await refused('lengthSync', f.lengthSync);
    await refused('length', f.length);
    await refused('lastModifiedSync', f.lastModifiedSync);
    await refused('lastModified', f.lastModified);
    await refused('lastAccessedSync', f.lastAccessedSync);
    await refused('lastAccessed', f.lastAccessed);
    await refused('setLastModifiedSync', () => f.setLastModifiedSync(DateTime(2001)));
    await refused('setLastModified', () => f.setLastModified(DateTime(2001)));
    await refused('setLastAccessedSync', () => f.setLastAccessedSync(DateTime(2001)));
    await refused('setLastAccessed', () => f.setLastAccessed(DateTime(2001)));
    await refused('copySync', () => f.copySync('$base${sep}copy'));
    await refused('copy', () => f.copy('$base${sep}copy'));
    await refused('renameSync', () => f.renameSync('$base${sep}moved'));
    await refused('rename', () => f.rename('$base${sep}moved'));
    await refused('resolveSymbolicLinksSync', f.resolveSymbolicLinksSync);
    await refused('resolveSymbolicLinks', f.resolveSymbolicLinks);
    await refused('deleteSync', f.deleteSync);
    await refused('delete', f.delete);
    await refused('deleteSync recursive', () => f.deleteSync(recursive: true));
    await refused('delete recursive', () => f.delete(recursive: true));
    await refused('watch', () => f.watch().first.timeout(const Duration(seconds: 5)));
    await answers('existsSync', false, f.existsSync);
    await answers('exists', false, f.exists);
    await answers('statSync', FileSystemEntityType.notFound, () => f.statSync().type);
    await answers('stat', FileSystemEntityType.notFound, () async => (await f.stat()).type);
  }
  final good = File('$base${sep}notes');
  await refused('copySync to', () => good.copySync(name));
  await refused('copy to', () => good.copy(name));
  await refused('renameSync to', () => good.renameSync(name));
  await refused('rename to', () => good.rename(name));
  await refused('identicalSync', () => FileSystemEntity.identicalSync(good.path, name));
  await refused('identical', () => FileSystemEntity.identical(name, good.path));
  for (final follow in [true, false]) {
    await answers('typeSync', FileSystemEntityType.notFound, () => FileSystemEntity.typeSync(name, followLinks: follow));
    await answers('type', FileSystemEntityType.notFound, () => FileSystemEntity.type(name, followLinks: follow));
  }
  await answers('isFileSync', false, () => FileSystemEntity.isFileSync(name));
  await answers('isFile', false, () => FileSystemEntity.isFile(name));
  await answers('isDirectorySync', false, () => FileSystemEntity.isDirectorySync(name));
  await answers('isDirectory', false, () => FileSystemEntity.isDirectory(name));
  await answers('isLinkSync', false, () => FileSystemEntity.isLinkSync(name));
  await answers('isLink', false, () => FileSystemEntity.isLink(name));
}

Future<void> directories(String name) async {
  for (final d in [Directory(name), Directory.fromUri(Uri.file(name))]) {
    for (final recursive in [false, true]) {
      await refused('directory createSync', () => d.createSync(recursive: recursive));
      await refused('directory create', () => d.create(recursive: recursive));
      await refused('listSync', () => d.listSync(recursive: recursive));
      await refused('list', () => d.list(recursive: recursive).toList());
      await refused('directory deleteSync', () => d.deleteSync(recursive: recursive));
      await refused('directory delete', () => d.delete(recursive: recursive));
    }
    await refused('createTempSync', d.createTempSync);
    await refused('createTemp', d.createTemp);
    await refused('directory renameSync', () => d.renameSync('$base${sep}moved'));
    await refused('directory rename', () => d.rename('$base${sep}moved'));
    await refused('directory resolveSymbolicLinksSync', d.resolveSymbolicLinksSync);
    await refused('directory resolveSymbolicLinks', d.resolveSymbolicLinks);
    await refused('directory watch', () => d.watch().first.timeout(const Duration(seconds: 5)));
    await refused('current', () => Directory.current = d);
    await refused('current text', () => Directory.current = d.path);
    await answers('directory existsSync', false, d.existsSync);
    await answers('directory exists', false, d.exists);
    await answers('directory statSync', FileSystemEntityType.notFound, () => d.statSync().type);
  }
  final good = Directory('$base${sep}box');
  await refused('directory renameSync to', () => good.renameSync(name));
  await refused('directory rename to', () => good.rename(name));
  final prefix = name.substring(base.length + 1);
  await refused('createTempSync prefix', () => good.createTempSync(prefix));
  await refused('createTemp prefix', () => good.createTemp(prefix));
}

Future<void> links(String name) async {
  final l = Link(name);
  for (final recursive in [false, true]) {
    await refused('link createSync', () => l.createSync('notes', recursive: recursive));
    await refused('link create', () => l.create('notes', recursive: recursive));
    final inner = Link('$base${sep}new${sep}link');
    await refused('link createSync to', () => inner.createSync(name, recursive: recursive));
    await refused('link create to', () => inner.create(name, recursive: recursive));
  }
  await refused('link updateSync', () => l.updateSync('notes'));
  await refused('link update', () => l.update('notes'));
  await refused('targetSync', l.targetSync);
  await refused('target', l.target);
  await refused('link renameSync', () => l.renameSync('$base${sep}moved'));
  await refused('link rename', () => l.rename('$base${sep}moved'));
  await refused('link deleteSync', l.deleteSync);
  await refused('link delete', l.delete);
  await answers('link existsSync', false, l.existsSync);
  await answers('link exists', false, l.exists);
  // The link there is stays when its new target is refused.
  final good = Link('$base${sep}link');
  await refused('link updateSync to', () => good.updateSync(name));
  await refused('link update to', () => good.update(name));
  await refused('link renameSync to', () => good.renameSync(name));
  await refused('link rename to', () => good.rename(name));
}

Future<void> others(String name) async {
  final context = SecurityContext();
  await refused('useCertificateChain', () => context.useCertificateChain(name));
  await refused('usePrivateKey', () => context.usePrivateKey(name));
  await refused('setTrustedCertificates', () => context.setTrustedCertificates(name));
  await refused('setClientAuthorities', () => context.setClientAuthorities(name));
  Future<void> fails<E>(String what, FutureOr<Object?> Function() run) async {
    await answers(what, '$E', () async {
      try {
        return 'NOT REFUSED ${await run()}';
      } catch (e) {
        return e is E ? '$E' : '${e.runtimeType} $e';
      }
    });
  }

  final self = Platform.resolvedExecutable;
  await fails<ProcessException>('run', () => Process.run(name, ['child']));
  await fails<ProcessException>('runSync', () => Process.runSync(name, ['child']));
  await fails<ProcessException>('run argument', () => Process.run(self, ['child', name]));
  await fails<ProcessException>('runSync argument', () => Process.runSync(self, ['child', name]));
  await fails<ProcessException>('run directory', () => Process.run(self, ['child'], workingDirectory: name));
  await fails<ProcessException>('run environment', () => Process.run(self, ['child'], environment: {'NOTES': name}));
  await fails<ProcessException>('run environment name', () => Process.run(self, ['child'], environment: {'NO\x00TES': 'x'}));
  await fails<ArgumentError>('DynamicLibrary.open', () => DynamicLibrary.open(name));
  await fails<SocketException>('lookup', () => InternetAddress.lookup('localhost\x00.other'));
  await answers('tryParse', null, () => InternetAddress.tryParse('127.0.0.1\x00.other'));
  if (!Platform.isWindows) {
    final address = InternetAddress(name, type: InternetAddressType.unix);
    await fails<SocketException>('unix bind', () => ServerSocket.bind(address, 0));
    await fails<SocketException>('unix connect', () => Socket.connect(address, 0));
  }
}

Future<void> main(List<String> args) async {
  if (args.isNotEmpty) return;
  // The short name of a Unix socket has about a hundred bytes.
  base = Directory.systemTemp.createTempSync('df').resolveSymbolicLinksSync();
  final before = Directory.current.path;
  try {
    File('$base${sep}notes').writeAsStringSync('first');
    Directory('$base${sep}box').createSync();
    File('$base${sep}box${sep}inner').writeAsStringSync('second');
    try {
      Link('$base${sep}link').createSync('notes');
    } on FileSystemException {
      // Windows asks for a permission that an account may not have.
      if (!Platform.isWindows) rethrow;
    }
    final first = disk();
    for (final name in ['notes\x00.more', 'notes\x00', 'box\x00${sep}inner', 'new${sep}notes\x00', 'new\x00${sep}notes', '\x00notes']) {
      final shown = name.replaceAll('\x00', '<0>').replaceAll(sep, '/');
      final full = '$base$sep$name';
      await files(full);
      await directories(full);
      await links(full);
      await others(full);
      final now = disk();
      print('$shown: ${now == first ? 'the disk is the same' : 'THE DISK CHANGED\n$now'}');
      if (Directory.current.path != before) print('THE DIRECTORY CHANGED ${Directory.current.path}');
    }
    // The good names go on working.
    print(File('$base${sep}notes').readAsStringSync());
    print(Directory('$base${sep}box').listSync().length);
    final deep = Directory('$base${sep}one${sep}two')..createSync(recursive: true);
    await Directory('$base${sep}three${sep}four').create(recursive: true);
    File('${deep.path}${sep}five${sep}six').createSync(recursive: true);
    await File('${deep.path}${sep}seven${sep}eight').create(recursive: true);
    print(Directory(base).listSync(recursive: true, followLinks: false).whereType<Directory>().length);
    print(FileSystemEntity.typeSync(''));
    print('errors: ${texts.join(', ')}');
    print('wrong: $wrong');
  } finally {
    Directory.current = before;
    Directory(base).deleteSync(recursive: true);
  }
}
