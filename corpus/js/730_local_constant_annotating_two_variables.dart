// sdk-wrong: UP67, language specification, "Metadata" and "Variables": a declaration of several variables with metadata is an abbreviation of one declaration for each, and a local constant is a valid annotation. The front end crashes when it copies the annotation for the second variable: VM, dart2js and dartdevc, 3.6.2 and 3.14.5.
class Note {
  final String text;
  const Note(this.text);
}

void main() {
  const note = Note('x');
  const text = 'y';
  @note
  var a = 1, b = 2;
  @Note(text)
  final int c = 3, d = 4;
  print(a + b + c + d);
  for (@note var i = 0, j = 2; i < j; i++) {
    print('$i of $j');
  }
  print([for (@Note(text) var i = 0, j = 3; i < j; i++) i * j]);
  // The variables are still separate ones.
  a = 10;
  print('$a $b');
}
