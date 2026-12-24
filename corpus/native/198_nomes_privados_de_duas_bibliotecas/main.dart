// The same private names in two libraries, in every form that looks a member
// up: patterns, compound writes, mixins, extension types, closures, dynamic
// calls, tear-offs, initializing formals.
import 'other.dart';

String tried(Object? Function() f) {
  try {
    return '${f()}';
  } on NoSuchMethodError {
    return 'none';
  } on TypeError {
    return 'TypeError';
  }
}

class A {
  A(this._x);
  int _x;
  int get _g => _x + 100;
  set _g(int v) => _x = v;
  int _m(int n) => _x * n;
  int operator [](int i) => _x + i;
  void operator []=(int i, int v) => _x = i + v;
}

mixin Loud on A {
  @override
  int _m(int n) => super._m(n) + 1;
  @override
  int get _g => super._g + 1;
  @override
  set _g(int v) => super._g = v * 10;
}

/// The mixin of this library over a class of the other one.
class LoudB extends B with Loud {
  LoudB(super.x);
}

/// And the mixin of the other one in between.
class Both extends B with OtherLoud, Loud {
  Both(super.x);
}

class Quiet extends B with Loud, OtherLoud {
  Quiet(super.x);
}

extension type I(int _v) {
  int _twice() => _v * 2;
  int get _p => _v;
  set _p(int v) => print('set $v');
  int get _c => _v + 1;
  set _c(int v) => print('only compound $v');
}

extension type J(int _w) implements I, OtherI {
  int all() => _twice() + _p;
}

class Fields with OtherField {
  int _f = 1;
  int get _h => _f * 2;
  String both() => '${_f += 1} $_h ${grow()} $_f $_h';
}

class Base {
  int v = 1;
  int _p = 2;
}

class Derived extends Base {
  int v;
  int _p;
  Derived(this.v, this._p) {
    print([v, _p, super.v, super._p]);
    final f = () => [v, _p];
    print(f());
  }
}

class Wild extends B {
  Wild() : super(3);
  @override
  dynamic noSuchMethod(Invocation i) => 'wild ${i.memberName}';
}

@pragma('vm:never-inline')
List<Object?> writes(A a) {
  final out = <Object?>[];
  a._x += 1;
  out.add(a._x);
  a._x++;
  out.add(a._g);
  a._g += 5;
  out.add(a._x);
  a._g -= 1;
  out.add(a._g);
  a[1] += 2;
  out.add(a._x);
  return out;
}

@pragma('vm:never-inline')
List<Object?> writesB(B b) {
  final out = <Object?>[];
  b._x += 1;
  out.add(b._x);
  b?._x++;
  out.add(b._g);
  b._g += 5;
  out.add(b._x);
  b
    .._g = 7
    .._x += 1;
  out.add(b._g);
  return out;
}

String matched(Object? o) => switch (o) {
      B(_x: final x, _g: > 150 && final g) => 'B $x $g',
      LoudB(_m: final m) => 'LoudB ${m(2)}',
      A(:final _x) => 'A $_x',
      _ => 'other',
    };

void main() {
  for (final a in [A(1), B(2), LoudB(3), Both(4), Quiet(5)]) {
    print(writes(a));
    print([a._m(3), a._g, matched(a), otherAll(a)]);
    final dynamic d = a;
    print([
      tried(() => d._m(2)),
      tried(() => d._g),
      tried(() => d._x = 9),
      tried(() => d._x = 'text'),
      tried(() => d._only),
      tried(() => d._onlyOther()),
      otherDynamic(a),
    ]);
    final f = a._m, g = a._m;
    print([f(4), f == g, f.hashCode == g.hashCode, f == otherTearOff(a)]);
  }
  print(writesB(B(6)));
  print(writesB(LoudB(7)));
  print([J(4).all(), otherJ(J(5) as OtherI)]);
  final k = K(6);
  k._p = 8;
  k._p += 2;
  k._p++;
  k._c += 3;
  print([k._twice(), k._p, otherK(k)]);
  print(Fields().both());
  Derived(5, 6);
  OtherDerived(7);
  final dynamic w = Wild();
  print([
    tried(() => w._x),
    tried(() => w._none),
    tried(() => w._m(2)),
    tried(() => w.gone)
  ]);
  final Map<A, int> byA = {B(1): 1};
  for (final MapEntry(key: A(_x: v)) in byA.entries) {
    print(v);
  }
}
