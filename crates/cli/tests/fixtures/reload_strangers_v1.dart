import 'dart:async';

class A {
  int x = 7;
  Object name = 'a';
  int f([int n = 1]) => n;
  int get twice => x * 2;
  set half(int v) => x = v ~/ 2;
  int size() => 3;
}

class Implements implements A {
  String pad = 's';
  Object name = 'i';
  int x = 9;
  int f([int n = 2]) => n + 10;
  int get twice => 90;
  set half(int v) {}
  int size() => 5;
}

class Extends extends A {
  Object name = 'e';
  int f([int n = 3]) => super.f(n) + 100;
  int get twice => 91;
  int size() => 6;
}

class Stops extends A {}

abstract class Lonely {
  int lone() => 1;
  String get text;
}

class Only extends Lonely {
  int lone() => 2;
  String get text => 'only';
}

class Box<T> {
  T value;
  Box(this.value);
  List<T> wrap() => [value];
  T operator [](int i) => value;
  dynamic get made => value;
  set made(dynamic v) {}
}

class IntBox implements Box<int> {
  Object? pad;
  int value = 40;
  List<int> wrap() => [41, 42];
  int operator [](int i) => 50;
  dynamic get made => 'made';
  set made(dynamic v) {}
}

final List<A> kept = [Implements(), Extends(), Stops(), A()];
final A single = Stops();
final List<Lonely> lonely = [Only()];
final Box<int> box = IntBox();
final Box<Object> wide = IntBox();

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is Error ? 'error' : 'other';
  }
}

int write(A a, int v) {
  a.x = v;
  a.x += 1;
  a.half = 6;
  return a.x;
}

int read(A a) {
  final f = a.f;
  return a.x + f() + f(1000) + a.twice;
}

String use(A a) => '${a.size().isOdd}';

String one(A a) =>
    '${t(() => a.name)} ${t(() => read(a))} ${t(() => write(a, 20))} ${t(() => use(a))}';

String generic<T>(Box<T> b) =>
    '${t(() => b.value)} ${t(() => b.wrap())} ${t(() {
      b.value = b.wrap().first;
      return b.value;
    })}';

/// The same through an index, a pattern and a compound assignment, which read
/// the member in other ways.
String ways(Box<int> b) =>
    '${t(() => b[0] + 1)} ${t(() => b.made.isOdd)} ${t(() => switch (b) { Box<int>(:var made) => made + 1 })} ${t(() => b.value += 1)} ${t(() => b.made += 1)}';

void tick() {
  final others = [
    t(() => single.name),
    t(() => lonely.first.lone()),
    t(() => lonely.first.text),
    t(() => box.value + 1),
    t(() => wide.value),
    generic(box),
    ways(box),
  ];
  print('v1 ${[for (var i = 0; i < kept.length; i++) one(kept[i])]} $others');
}
