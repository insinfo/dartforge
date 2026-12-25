// `Error.safeToString` of records nested thousands of levels deep (the VM has
// no limit), of a map inside a record (one level only) and of a string with
// quotes, line ends and a NUL, alone and in the messages of the errors.
int sum(String s) => s.codeUnits.fold(0, (n, c) => (n * 31 + c) & 0xffffff);

void main() {
  for (final n in [10, 100, 1000, 5000]) {
    Object? x = 0;
    for (var i = 0; i < n; i++) {
      x = i.isEven ? (x,) : (1, a: x);
    }
    final s = Error.safeToString(x);
    print('$n ${s.length} ${s.substring(0, 40)} ${sum(s)}');
  }
  final m = {'k': (1, {2: 3})};
  print(Error.safeToString((m, [m], {m})));
  print(Error.safeToString(({1: (1, 2)}, b: ([1], 'q"\n'))));
  const text = 'q"\n\r\t\\\x01\x7f\u0085é😀\$';
  print(Error.safeToString('$text\x00$text').codeUnits);
  for (final Object value in [text, {1: text}, (1, a: text), RegExp(text)]) {
    for (final Object error in [
      ArgumentError.value(value, 'n', 'm'),
      AssertionError(value),
      ConcurrentModificationError(value),
    ]) {
      print('$error'.codeUnits);
    }
  }
}
