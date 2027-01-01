// `split` by one character builds its list with one storage of the exact size (N206).
// The list must go on as any growable list of strings, and the pieces are those of the
// VM for empty pieces, codes outside the string's range and two-byte strings.
List<String> pieces(String text, String by) => text.split(by);

void show(String text, String by) {
  final p = pieces(text, by);
  print('${p.length} $p ${p.runtimeType} ${p.join(by) == text}');
}

void main() {
  for (final text in ['', ',', ',,', 'a', 'a,b', ',a,', 'one,two,,four', '\u00e9,\u00fc', '\u20ac,b,\u20ac']) {
    show(text, ',');
    show(text, '\u20ac');
    show(text, 'a');
    show(text, ', ');
  }

  // The list grows, shrinks and is written to like any other.
  final list = pieces('x y z', ' ');
  list.add('w');
  list.insert(0, 'v');
  list[2] = 'Y';
  list.removeLast();
  list.addAll(pieces('1 2 3 4 5 6 7 8 9', ' '));
  list.length = 6;
  print(list);
  try {
    (list as List<Object?>).add(1);
  } on TypeError {
    print('only strings');
  }

  // Many pieces: the storage gets old while the pieces are being made.
  final big = [for (var i = 0; i < 60000; i++) 'line $i'].join('\n');
  final kept = <List<String>>[];
  var sum = 0;
  for (var round = 0; round < 8; round++) {
    final lines = big.split('\n');
    kept.add(lines);
    for (final line in lines) {
      final words = line.split(' ');
      sum += words.length * 10 + words[1].length;
    }
  }
  print([sum, kept.length, kept.first.last, kept[5][59999], kept[7][12345]]);
  print(identical(kept[0][7], kept[1][7]) ? 'shared' : 'separate');
}
