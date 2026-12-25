class LS {
  num _p = 0;
  num get lp => _p;
}

mixin LM on LS {
  final int _p = 3;
  int get mp => _p;
}
mixin LN on LS {
  num _p = 4;
  num get np => _p;
}
mixin LO {
  final int _q = 5;
  int get oq => _q;
}

class LQ {
  set _q(num v) => print('LQ._q= $v');
}

abstract class LA {
  set _q(num v);
}

class LG<T> {
  T? _g;
  T? get lg => _g;
}

mixin LH<T> on LG<T> {
  late final T? _g = null;
  T? get hg => _g;
}

mixin class LD {
  late final int _d;
  int get dd => _d;
}

mixin LE on LD {
  final int _d = 6;
  int get de => _d;
}
void writeP(dynamic o, Object v) => o._p = v;
void writeQ(dynamic o, Object v) => o._q = v;
void writeG(dynamic o, Object v) => o._g = v;
void writeD(dynamic o, Object v) => o._d = v;
Object? readP(dynamic o) => o._p;
