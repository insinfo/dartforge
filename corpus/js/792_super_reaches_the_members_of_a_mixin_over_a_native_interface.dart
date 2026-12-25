// `super` in a class with mixins starts at the last mixin. A member that the
// mixin gives covers that of the superclass, also when the superclass has it
// from an interface that JavaScript objects implement (`Iterable`, `List`).
import 'dart:collection';

mixin Plain {
  int length = 10;
  int get first => 7;
  bool contains(Object? x) => x == 'x';
  int elementAt(int i) => i + 100;
}

class C extends IterableBase<int> with Plain {
  Iterator<int> get iterator => [1, 2].iterator;
  int get below => super.length;
  int get belowFirst => super.first;
  int get belowLast => super.last;
  bool has(Object? x) => super.contains(x);
  bool Function(Object?) get tearOff => super.contains;
  void write(int n) => super.length = n;
  void grow() => super.length += 2;
  Future<int> later() async => super.length + super.elementAt(1);
}

mixin Last {
  int get first => 8;
}

class D extends C with Last {
  int get belowFirst => super.first;
}

mixin Indexed {
  int operator [](int i) => i * 2;
  void operator []=(int i, int v) => print('$i = $v');
}

abstract class Fixed extends ListBase<int> {
  int length = 3;
  int operator [](int i) => -1;
  void operator []=(int i, int v) => print('covered');
}

class L extends Fixed with Indexed {
  int read(int i) => super[i];
  void put(int i, int v) => super[i] = v;
  void grow(int i) => super[i] += 1;
}

void main() async {
  final c = C();
  print([c.below, c.belowFirst, c.belowLast, c.has('x'), c.has(1), c.tearOff('x')]);
  c.write(3);
  c.grow();
  print([c.length, c.below, await c.later()]);
  print(D().belowFirst);
  final l = L();
  print([l.read(4), l[5], l.first]);
  l
    ..put(1, 2)
    ..grow(3);
}
