// Private members of another library: `_z`, `_x` and `_p` here are not the
// members of the same names in main.dart.
class LibStore {
  num _z = 0;
  num get lz => _z;
}

class LibA {
  int _x = 1;
  int get ax => _x;
}

class LibSetter {
  num _s = 0;
  num get ls => _s;
  set _p(num v) => _s = v;
}

// Its `_q` is not main.dart's `_q`: applied after main's mixin, it does not
// hide main's field.
mixin LibQ {
  int get _q => 99;
  int get lq => _q;
}

void writeX(dynamic o, Object v) => o._x = v;
