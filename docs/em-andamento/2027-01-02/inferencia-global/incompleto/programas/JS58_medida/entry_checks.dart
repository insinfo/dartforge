// Time of the closures that check their arguments on entry (#309), in a program with interop.
// Each line: name, checksum, microseconds of the median and of the fastest of 15 rounds.
// `-O2` is the level to measure; at `-O3` and `-O4` nothing checks.
import 'dart:js_interop';

@JS('String')
external String jsString(JSAny? o);

@pragma('dart2js:never-inline')
int fold(List<int> l, int Function(int, int) f) {
  var r = 0;
  for (var i = 0; i < l.length; i++) {
    r = f(r, l[i]);
  }
  return r;
}

@pragma('dart2js:never-inline')
int count(List<String> l, bool Function(String) test) {
  var n = 0;
  for (var i = 0; i < l.length; i++) {
    if (test(l[i])) n++;
  }
  return n;
}

class Point {
  Point(this.x, this.y);
  final int x, y;
}

/// The parameter of the closure uses the type parameter of the class.
class Bag<T> {
  Bag(this.items);
  final List<T> items;

  @pragma('dart2js:never-inline')
  int each() {
    var n = 0;
    items.forEach((T x) => n++);
    return n;
  }

  @pragma('dart2js:never-inline')
  int lists() {
    var n = 0;
    final f = (List<T> l) => n += l.length;
    for (var i = 0; i < 100000; i++) {
      f(items);
    }
    return n & 0xffffff;
  }
}

/// A method that the program also reads as a value: every call of it checks.
class Adder {
  int total = 0;

  @pragma('dart2js:never-inline')
  void put(int x) {
    total = (total + x) & 0xffffff;
  }
}

int added(int a, int b) => (a + b) & 0xffffff;

int sink = 0;

void measure(String name, int Function() body) {
  final times = <int>[];
  var sum = 0;
  for (var round = 0; round < 20; round++) {
    final w = Stopwatch()..start();
    sum = body();
    w.stop();
    if (round >= 5) times.add(w.elapsedMicroseconds);
  }
  times.sort();
  sink ^= sum;
  print('$name $sum ${times[times.length ~/ 2]} ${times.first}');
}

void main() {
  print(jsString(null));
  final ints = List.generate(100000, (i) => i * 7 & 1023);
  final strings = List.generate(100000, (i) => 's${i & 31}');
  final points = List.generate(100000, (i) => Point(i & 255, i & 15));
  final adder = Adder();
  final put = adder.put;

  // One argument that is a number, a string, an object of a class.
  measure('closure int', () => fold(ints, (a, b) => (a + b) & 0xffffff));
  measure('closure String', () => count(strings, (s) => s.length == 2));
  measure('closure class', () {
    var n = 0;
    points.forEach((p) => n = (n + p.x * p.y) & 0xffffff);
    return n;
  });
  // A top-level function and a method used as values.
  measure('static torn', () => fold(ints, added));
  measure('method torn', () {
    adder.total = 0;
    ints.forEach(put);
    return adder.total;
  });
  // The same method called directly.
  measure('method direct', () {
    adder.total = 0;
    for (var i = 0; i < ints.length; i++) {
      adder.put(ints[i]);
    }
    return adder.total;
  });
  // The iterables of the SDK, with two closures for each element.
  measure('map where', () {
    var n = 0;
    for (final x in ints.map((x) => x + 1).where((x) => x.isEven)) {
      n = (n + x) & 0xffffff;
    }
    return n;
  });
  measure('sort', () {
    final l = points.sublist(0, 20000)..sort((a, b) => a.x != b.x ? a.x - b.x : a.y - b.y);
    return l[777].x * 1000 + l[9999].y;
  });
  // The type of the parameter depends on the object.
  measure('class parameter', () => Bag<int>(ints).each());
  measure('class parameter, String', () => Bag<String>(strings).each());
  measure('list of class parameter', () => Bag<int>(ints).lists());
  if (sink == 1) print(sink);
}
