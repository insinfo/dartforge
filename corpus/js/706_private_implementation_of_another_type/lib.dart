// The private interfaces, and implementations of another type.
class Getter {
  num get _m => 1.5;
  num get seen => _m;
}

abstract class IntGetter {
  int get _m;
}

int readGetter(IntGetter i) => i._m;

class Field {
  num _m = 1.5;
  num get seen => _m;
  void put(num v) {
    _m = v;
  }
}

int readField(IntGetter i) => i._m;

class Method {
  num _f(num n) => n + 0.5;
  num call_() => _f(1);
}

abstract class IntMethod {
  int _f(num n, {int more = 3});
}

int callMethod(IntMethod i) => i._f(1, more: 2);
Function tearMethod(IntMethod i) => i._f;

class Setter {
  int last = 0;
  int get _m => last;
  set _m(int v) {
    last = v;
  }

  void put(int v) {
    _m = v;
  }

  int get seen => _m;
}

abstract class NumSetter {
  set _m(num v);
}

void writeSetter(NumSetter s, num v) {
  s._m = v;
}

mixin ViaMixin implements IntGetter {}

// An implementation that fits stays.
class Fits {
  int get _m => 7;
  int _f(num n, {int more = 4, int rest = 5}) => more + rest;
}
