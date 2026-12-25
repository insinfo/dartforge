import 'twice.dart';

class Note {
  final String text;
  const Note(this.text);
}

// The macro generates a function from each of these, whose loops have annotations.
@Twice()
int total(int n) {
  var sum = 0;
  for (@Note('index') var i = 0; i <= n; i++) {
    sum += i;
  }
  for (@Note('pattern') var (a, b) = (0, n); a < b; a++) {
    sum += b;
  }
  return sum;
}

@Twice()
List<int> evens(List<int> values) => [
      for (@Note('value') final v in values)
        if (v.isEven) v,
      for (@Note('index') var i = 0; i < 1; i++) i,
    ];

void show() {
  print(total(4));
  print(totalTwice(4));
  print(evens([1, 2, 3, 4]));
  print(evensTwice([1, 2, 3, 4]));
}
