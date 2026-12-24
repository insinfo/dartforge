import 'main.dart';

class B extends A {
  B(super.x) : _x = 'b';
  String _x;
  String get _g => 'g$_x';
  set _g(String v) => _x = 'set$v';
  String _m(String s) => '$_x$s';
  String _onlyOther() => 'only';
}

mixin OtherLoud on B {
  @override
  String _m(String s) => '${super._m(s)}!';
  @override
  String get _g => '${super._g}!';
}

/// Applied in the other library, to a class with a `_f` of its own.
mixin OtherField {
  String _f = 'of';
  String get _h => 'h$_f';
  String grow() {
    _f += '!';
    final f = () => '$_f $_h';
    return f();
  }
}

extension type OtherI(int _z) {
  String _twice() => 'twice$_z';
  String get _p => 'p$_z';
}

/// It hides nothing of `I`, which is of the other library.
extension type K(int _q) implements I {
  String _twice() => 'K$_q';
  String get _p => 'Kp$_q';
  set _p(String v) => print('K set $v');
  String get _c => 'Kc$_q';
  set _c(String v) => print('K only compound $v');
  void bump() => _c += 'i';
}

String otherK(K k) {
  k._p = 'v';
  k._p += 'w';
  k._c += 'x';
  k.bump();
  return '${k._twice()} ${k._p}';
}

String otherJ(OtherI i) => '${i._twice()} ${i._p}';

class OtherDerived extends Base {
  String _p = 'other';
  OtherDerived(int n) {
    v = n;
    _p += '$v';
    final f = () => _p;
    print([_p, f(), super.v]);
  }
}

@pragma('vm:never-inline')
String otherAll(Object a) {
  if (a is! B) return '-';
  a._x += 'y';
  a._g += 'z';
  final B(_x: x, :_g) = a;
  return '${a._x} ${a._g} ${a._m('q')} $x $_g';
}

@pragma('vm:never-inline')
String otherDynamic(dynamic d) => [
      tried(() => d._m('w')),
      tried(() => d._m(1)),
      tried(() => d._g),
      tried(() => d._x),
      tried(() => d._onlyOther()),
    ].join(' ');

Object? otherTearOff(Object a) => a is B ? a._m : null;
