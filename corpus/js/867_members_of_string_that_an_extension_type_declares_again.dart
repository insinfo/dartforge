// An extension type that implements `String` and declares its members again.

extension type const Word(String v) implements String {
  Word operator +(Object o) => Word('$v-$o');
  List<String> operator *(int n) => [for (var i = 0; i < n; i++) v];
  int operator [](int i) => v.codeUnitAt(i);
  int get length => v.length * 10;
  bool get isEmpty => true;
  Word substring(int start, [int? end]) => Word('sub $start $end');
  bool contains(Pattern p, [int start = 0]) => p == 'never';
  List<Word> split(Pattern p) => [this];
  Word toUpperCase() => Word('up');
  int codeUnitAt(int i) => -i;
  int compareTo(String o) => 99;
  Word trim() => this;
}

/// Only `length`; `+` is that of `String`.
extension type Name(String v) implements String {
  String get length => 'len ${v.length}';
}

Word joined(Word a, List<Object> parts) {
  for (final p in parts) {
    a += p;
  }
  return a;
}

void main() {
  final w = Word('ab');
  Word plus = w + 1;
  List<String> times = w * 2;
  int at = w[1];
  print([plus, times, at, w.length, w.isEmpty, w.isNotEmpty]);
  Word sub = w.substring(1);
  Word up = w.toUpperCase();
  print([sub, w.substring(0, 1), w.contains('a'), w.split('b'), up]);
  print([w.codeUnitAt(1), w.compareTo('ab'), w.trim(), w == 'ab', w.v.length]);
  var s = Word('x');
  s += 'y';
  s += 2;
  print(s);
  print(joined(s, [1, 'z', 2.5]));
  final l = [Word('l')];
  l[0] += true;
  print(l);
  final n = Name('abc');
  String both = n + 'd';
  print([both, n.length, n * 2, n[0], both.length]);
  String plain = w;
  print([plain + '!', plain * 2, plain[0], plain.length, '$w$n']);
  print('a' + w);
  print(w + 'b' + 'c');
}
