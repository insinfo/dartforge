import 'dart:collection';
import 'dart:typed_data';

// Sorts of typed lists and of a list class of the program.
class Mine extends ListBase<int> {
  final List<int> l;
  Mine(this.l);
  int get length => l.length;
  set length(int n) => l.length = n;
  int operator [](int i) => l[i];
  void operator []=(int i, int v) { l[i] = v; }
}

void main() {
  var seed = 12345;
  int next() => seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  final ints = [for (var i = 0; i < 20000; i++) next()];
  final doubles = [for (var i = 0; i < 20000; i++) next() / 7];
  final nums = <num>[for (var i = 0; i < 20000; i++) i.isEven ? next() : next() / 7];
  var sum = 0.0;
  void time(String name, num Function() body) {
    body();
    var best = 1 << 60;
    for (var i = 0; i < 9; i++) {
      final w = Stopwatch()..start();
      sum += body();
      if (w.elapsedMicroseconds < best) best = w.elapsedMicroseconds;
    }
    print('$name $best us');
  }

  time('Int64List', () => (Int64List.fromList(ints)..sort())[7]);
  time('Int64List with', () => (Int64List.fromList(ints)..sort((a, b) => b - a))[7]);
  time('Float64List', () => (Float64List.fromList(doubles)..sort())[7]);
  time('Float64List with', () => (Float64List.fromList(doubles)..sort((a, b) => b.compareTo(a)))[7]);
  time('num', () => (List.of(nums)..sort())[7]);
  time('mine', () => (Mine(List.of(ints))..sort())[7]);
  time('mine with', () => (Mine(List.of(ints))..sort((a, b) => b - a))[7]);
  print(sum);
}
