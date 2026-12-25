// Compare regular expression text in interpolation and errors, including flag order,
// literal Unicode, a match and an unrelated user class.
class _RegExp {}

void main() {
  for (final x in <Object>[
    RegExp('a'), RegExp('Ä😀', caseSensitive: false), RegExp('^', multiLine: true),
    RegExp('.', dotAll: true, unicode: true),
    RegExp('x', multiLine: true, caseSensitive: false, dotAll: true, unicode: true),
    RegExp('a').firstMatch('a')!, _RegExp(),
  ]) {
    print('$x | ${Error.safeToString(x)}');
  }
  print(ArgumentError.value(RegExp('x')));
}
