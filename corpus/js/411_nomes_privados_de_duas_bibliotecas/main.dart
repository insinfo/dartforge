// The same private names in two libraries: each is a member of its own. Here a
// class of the other library is the static type of the receiver, so that a
// search by the name alone finds the member of the other one.
import 'other.dart';

class A {
  A(this._x, this._list);
  A._named(int n) : this(n * 2, [n]);
  int _x;
  final List<int> _list;
  int _count = 0;

  // What `B` calls the same is small enough to be written in place.
  int get _kept => _x + 1000;
  set _kept(int v) => _x = v + 1;
  List<int> get _all => _list;
  void _reset() => _x = 0;
  late int _lazy = _x + 5;

  int get _twice => _x * 2;
  set _twice(int v) => _x = v ~/ 2;
  int _add(int n) => _x + n;
  int _none() => _x;
  bool get _isBig => _x > 10;
  bool get _wide => _x > 2;
  int operator +(int n) => _add(n);

  @pragma('dart2js:never-inline')
  String own(int n) {
    _count++;
    _x += n;
    _list.add(n);
    return '$_x $_twice ${_add(n)} ${_none()} $_isBig ${_list.length} $_count';
  }
}

/// It implements the interface of [A], and forwards the private names of this
/// library to `noSuchMethod` in a class of the other one.
abstract class Shape {
  int get _side;
  int _area(int n);
  String get label;
}

@pragma('dart2js:never-inline')
String ofB(B b, int n) {
  b._twice = n;
  b._x += 1;
  b._list.add(b._x);
  b._count = b._list.length;
  return '${b._x} ${b._twice} ${b._add(n)} ${b._none()} ${b._isBig} ${b._list} ${b._count}';
}

/// Only the static type of the receiver names `B`.
@pragma('dart2js:never-inline')
String kept(B b, int n) {
  b._kept = n;
  b._kept += 2;
  b._all.add(b._kept);
  final before = '${b._kept} ${b._all} ${b._all.length} ${b._all.isEmpty} ${b._lazy}';
  b._reset();
  b._lazy = 1;
  return '$before ${b._kept} ${b._x} ${b._lazy} ${b.keptOther(n)}';
}

@pragma('dart2js:never-inline')
String ofC(C c, int n) {
  c._x = n;
  var total = 0;
  for (var i = 0; i < 3; i++) {
    c._x += i;
    total += c._x + c._add(i);
  }
  for (final x in c._list) {
    total += x;
  }
  return '$total ${c._x} ${c._twice} ${c + n}';
}

@pragma('dart2js:never-inline')
String ofGeneric<T extends B>(T t, Object? o) {
  t._x = 3;
  if (o is B) return '${t._x} ${o._x} ${o._none()} ${o._isBig}';
  return '${t._x} ${t._none()}';
}

@pragma('dart2js:never-inline')
String ofShape(Shape s) {
  var out = s.label;
  try {
    out += ' ${s._side}';
  } on NoSuchMethodError {
    out += ' no side';
  }
  try {
    out += ' ${s._area(2)}';
  } on NoSuchMethodError {
    out += ' no area';
  }
  return out;
}

class Square implements Shape {
  Square(this._side);
  @override
  final int _side;
  @override
  int _area(int n) => _side * _side * n;
  @override
  String get label => 'square';
}

/// `super` goes past a class of the other library, where the name is a field.
class E extends B {
  E(super.y);
  @override
  bool get _wide => !super._wide;
  @override
  int _add(int n) => super._add(n) * 2;
  @override
  int get _twice => super._twice + 1;
  @override
  set _twice(int v) => super._twice = v * 2;
}

void main() {
  final a = A(1, []), named = A._named(4);
  print([a.own(2), a.own(3), named.own(1)]);
  final b = B(5), c = C(7);
  print([ofB(b, 8), ofB(b, 40), ofB(c, 8), b.own(1), c.own(1)]);
  print([kept(B(1), 4), kept(C(2), 5)]);
  print([ofC(c, 2), ofC(c, 9)]);
  print([ofGeneric(b, c), ofGeneric(c, b), ofGeneric(b, 1), ofGeneric(c, null)]);
  print([readOther(b), readOther(c), b.other(3), c.other(4), readOther(b)]);
  final e = E(3);
  e._twice = 5;
  print([e._wide, e._add(1), e._twice, e._x, E(2)._wide]);
  print([ofShape(Square(3)), ofShape(Round())]);
  print([ofB(b, 2), readOther(b), b.own(0), sum(b), sum(c)]);
}
