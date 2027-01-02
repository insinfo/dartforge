import 'dart:async';

abstract class Root {
  int get x;
}

class A implements Root {
  int x = 7;
  Object name = 'a';
  int f([int n = 1]) => n;
  int get twice => x * 2;
  set half(int v) => x = v ~/ 2;
  String size() => 'three';
}

class Stops {}

abstract class Lonely {
  int lone() => 1;
  String get text;
}

class Box<T> {
  T value;
  Box(this.value);
  List<T> wrap() => [value];
  T operator [](int i) => value;
  T get made => value;
  set made(T v) {}
}

final List<A> kept = [];
final A single = A();
final List<Lonely> lonely = [];
final Box<int> box = Box(1);
final Box<Object> wide = Box(1);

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

int root(Root r) => r.x;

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

String use(A a) => '${a.size().length}';

String one(A a) =>
    '${t(() => a.name)} ${t(() => read(a))} ${t(() => write(a, 20))} ${t(() => use(a))} ${t(() => root(a))}';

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
  print('v3 ${[for (var i = 0; i < kept.length; i++) one(kept[i])]} $others');
}
