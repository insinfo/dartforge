// The functions of dart:core and dart:io that search with a RegExp in the VM
// and without one here, so that a program without RegExp has no engine: the
// parent of a path, the characters a Windows path refuses and the line ends
// of stdout.
import 'dart:io';

void every(String alphabet, int length, void Function(String) f,
    [String s = '']) {
  f(s);
  if (s.length == length) return;
  for (var i = 0; i < alphabet.length; i++) {
    every(alphabet, length, f, s + alphabet[i]);
  }
}

void main() {
  for (final path in [
    '', '.', '/', '//', 'a', 'a/', 'a/b', 'a/b/', '/a', '/a//', '/a/b//c///',
    '//server/share', 'C:/a', 'C:\\a\\b', '\\\\server\\share\\x', 'C:', 'C:a/b',
    'a\nb/c', '/\u00e9/\u{1f600}/x' //
  ]) {
    print('$path: ${File(path).parent.path} ${FileSystemEntity.parentOf(path)}'
        ' ${Directory(path).isAbsolute}');
  }
  var hash = 0, count = 0;
  every('/\\aC:', 6, (path) {
    count++;
    for (final unit in FileSystemEntity.parentOf(path).codeUnits) {
      hash = (hash * 31 + unit) & 0x3fffffff;
    }
    hash = hash * 2 + (File(path).isAbsolute ? 1 : 0) & 0x3fffffff;
  });
  print('$count paths, $hash');

  for (var unit = 0x20; unit < 0x100; unit++) {
    final name = String.fromCharCode(unit);
    for (final path in ['C:\\a\\x$name\\b', '\\\\s\\t\\x$name']) {
      try {
        Uri.file(path, windows: true);
      } on ArgumentError catch (e) {
        print('$path: ${e.message}');
      }
    }
  }
  try {
    print(Uri(scheme: 'file', path: '/C:/a%3Fb').toFilePath(windows: true));
  } on UnsupportedError catch (e) {
    print(e.message);
  }

  stdout.lineTerminator = '\r\n';
  every('\r\nx', 4, (s) {
    stdout.write(s);
    stdout.write('|');
  });
  every('\r\nx', 3, stdout.write);
  stdout.writeln('end\n');
}
