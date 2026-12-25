// Static variables that the program writes and never reads, and objects that
// nobody looks at: the writes may go away, what computes the values may not.
import 'dart:typed_data';

int calls = 0;
int called(int n) {
  calls++;
  return n;
}

Object? attempt(void Function() run) {
  try {
    run();
    return 'no error';
  } catch (e) {
    // The VM says `IndexError` in the JIT and `RangeError` in the AOT.
    return e is RangeError ? 'RangeError' : e.runtimeType;
  }
}

// Never read.
Object? sink;
int number = called(1000);
String text = '';
List<int>? list;
late int lateNumber;
late final int once;
late final Object? lazyOnce = called(2000);
@pragma('vm:entry-point')
Object? entry;

class Holder {
  static Object? last;
  static List<num>? items;
  static late final String name;
  Object? field;
  num covered = 0;
  Holder(this.field);
}

class Numbers<T extends num> {
  static Object? any;
  T value;
  Numbers(this.value);
  void put(covariant T other) => value = other;
}

// Read only in ways that are easy to miss.
int counted = 0;
int? defaulted;
Object? later;
int _behind = 0;
int get behind => _behind;
set behind(int v) {
  calls += 100;
  _behind = v;
}

Object? captured;
Object? Function() reader() => () => captured;

/// The value, the exceptions and the checks stay.
void effects(dynamic d, List<num> numbers) {
  sink = called(1);
  number = called(2);
  text = 'a${called(3)}';
  Holder.last = [called(4), Holder(called(5))];
  print(calls);
  print(attempt(() => number = d));
  print(attempt(() => list = d));
  print(attempt(() => sink = d.missing));
  print(attempt(() => sink = d as int));
  print(attempt(() => sink = [d as int]));
  print(attempt(() => sink = <int>[1, 2][called(6)]));
  print(attempt(() => sink = numbers..add(1.5)));
  print(attempt(() => Holder.items = numbers..[0] = 2.5));
  print(attempt(() => sink = List<int>.filled(2, 0)..add(1)));
  print(attempt(() => sink = (List<int>.unmodifiable([1]))..[0] = 1));
  print(attempt(() => sink = const [1]..add(2)));
  print(attempt(() => sink = Uint8List(-called(1))));
  print(attempt(() => sink = Uint8List(2)..[2] = 1));
  print(attempt(() {
    final Numbers<num> n = Numbers<int>(1);
    Numbers.any = n..value = 1.5;
  }));
  print(attempt(() {
    final Numbers<num> n = Numbers<int>(1);
    Numbers.any = n..put(1.5);
  }));
  print(attempt(() => sink = 1 ~/ (called(1) - 1)));
  print(attempt(() => sink = {called(1): called(2)}));
  print(calls);
}

void lates() {
  lateNumber = called(1);
  lateNumber = called(2);
  once = 1;
  print(attempt(() => once = called(2)));
  Holder.name = 'a';
  print(attempt(() => Holder.name = 'b${called(3)}'));
  print(calls);
}

void reads() {
  for (var i = 0; i < 3; i++) {
    counted += i;
    defaulted ??= called(i + 7);
    later = [i];
    behind = i;
    captured = [i, 'c'];
    entry = [i];
  }
  print([calls, behind, defaulted, reader()()]);
  // The value of the assignment, not of the variable.
  print([sink = called(3), text = 'b', (number = 4) + 1]);
  print(later);
}

/// Objects only filled in, and others that something looks at.
int objects(int n) {
  var s = 0;
  Object? previous;
  for (var i = 0; i < n; i++) {
    sink = [i];
    Holder.last = Holder([i])..covered = i;
    final a = [i], b = [i];
    if (identical(a, b) || a == b || identical(a, previous)) s += 1000;
    if (a.hashCode == a.hashCode) s++;
    previous = a;
    final h = Holder(a);
    h.field = h;
    if (identical(h.field, h)) s++;
    final inner = [0], outer = [inner];
    inner[0] = i;
    s += outer[0][0];
    var c = 0;
    void add() => c += i;
    sink = add;
    add();
    s += c;
    if (i == n - 1) print('$previous $a');
  }
  return s;
}

void main() {
  effects('text', <int>[1]);
  lates();
  reads();
  print(objects(200));
  print(counted);
  print(calls);
}
