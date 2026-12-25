int calls = 0;
int down(int a, int b) {
  calls++;
  return b.compareTo(a);
}

void main(List<String> args) {
  final n = args.isEmpty ? 2000 : int.parse(args[0]);
  var x = 12345, sum = 0;
  for (var round = 0; round < 20; round++) {
    final ints = <int>[], words = <String>[], doubles = <double>[];
    for (var i = 0; i < n; i++) {
      x = (x * 1103515245 + 12345) & 0x7fffffff;
      ints.add(x);
      doubles.add(x / 7);
      if (i % 8 == 0) words.add('w$x');
    }
    ints.sort(down);
    sum += ints.first - ints.last;
    ints.sort((a, b) => a - b);
    sum += ints[n ~/ 2];
    ints.sort();
    doubles.sort((a, b) => a.compareTo(b));
    words.sort((a, b) => a.length - b.length);
    sum += doubles[n ~/ 3].toInt() + words.first.length;
  }
  print('$sum $calls');
}
