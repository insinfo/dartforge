// vm-wrong: the VM writes these texts with `%s` and loses what follows a NUL (UP93)
// The text of a `RegExp` and the one of a record in an error keep the whole
// string that is inside them.
void main() {
  const text = 'a\x00b';
  print('${RegExp(text)}'.contains(text));
  print('${RegExp(text, multiLine: true)}'.endsWith('m'));
  print(Error.safeToString((1, text)).contains('b'));
  print('${ArgumentError.value((text, a: 2), 'n', 'm')}'.contains('a: 2'));
}
