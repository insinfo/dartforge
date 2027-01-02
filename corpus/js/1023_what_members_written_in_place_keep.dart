// A getter, a setter or a function written at its call keeps what it does besides an
// implicit cast: the operators of extensions and extension types, the tear-off of a
// `call`, the instantiation of a generic function, and the errors of a call of a
// `Function` or of a `dynamic` value.
extension type Reverse(int n) {
  bool operator <(int other) => n > other;
}

extension Compare on int? {
  bool operator <(int other) {
    swap();
    return other == 0;
  }
}

typedef F = int Function(int);

extension type Increment(F original) {
  int call(int x) => original(x) + 1;
}

class Callable {
  int call(int x) => x * 10;
}

void Function() swap = () {};
int identity(int x) => x;
Type typeOf<S>() => S;
S same<S>(S x) => x;

class Takes {
  bool operator <(F f) => f is! Callable && f(1) == 10;
  bool operator >(F f) => f is! S Function<S>(S) && f(1) == 1;
}

class H {
  final Reverse _v = Reverse(5);
  final Increment _inc = Increment(identity);
  final Callable _object = Callable();
  final Type Function<S>() _type = typeOf;
  final S Function<S>(S) _same = same;
  final Takes _takes = Takes();

  bool get less => _v < 3;
  F get increment => _inc;
  F get object => _object;
  Function get function => _object;
  Type Function() get type => _type;
  F get identical => _same;
  bool get takesObject => _takes < _object;
  bool get takesGeneric => (_takes > _same) == true;
}

class C {
  final int? _n;
  final bool _flag;
  C(this._n, this._flag);
  bool get probe => _n < 1;
  bool get result => probe == _flag;
}

class Functions {
  F _f = identity;
  Type Function() _t = () => String;
  set fromObject(Callable x) => _f = x;
  set fromExtension(Increment x) => _f = x;
  set generic(S Function<S>(S) x) => _f = x;
  set type(Type Function<S>() x) => _t = x;
}

bool one(int x) => x == 1;
bool named({int a = 3}) => a == 3;

@pragma('dart2js:prefer-inline')
bool none(dynamic f) => !f();

@pragma('dart2js:prefer-inline')
bool many(Function f) => !f(1, 2);

@pragma('dart2js:prefer-inline')
bool optional(bool Function(int) f, [bool Function(int)? g]) =>
    f(1) && isNull(g);

@pragma('dart2js:prefer-inline')
bool instantiated(F f) => isPositive(f(1));

@pragma('dart2js:never-inline')
bool isNull(Object? x) => x == null;

@pragma('dart2js:never-inline')
bool isPositive(int x) => x > 0;

void show(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  final h = H();
  print(h.less);
  final F f = h.increment;
  print(f(3));
  final F g = h.object;
  print('${g is Callable} ${g(3)}');
  print(h.function is Callable);
  print('${h.identical is S Function<S>(S)} ${h.identical(4)}');
  print(h.type is Type Function());
  print(h.type());
  print('${h.takesObject} ${h.takesGeneric}');
  var c = C(0, false);
  swap = () {
    c = C(0, true);
  };
  print('${c.result} ${c._flag}');
  final w = Functions();
  w.fromObject = Callable();
  print('${(w._f as Object) is Callable} ${w._f(2)}');
  w.fromExtension = Increment(identity);
  print(w._f(2));
  w.generic = same;
  print('${(w._f as Object) is S Function<S>(S)} ${w._f(5)}');
  w.type = typeOf;
  print(w._t());
  show('none', () => none(one));
  show('none named', () => none(named));
  show('many', () => many(one));
  show('many two', () => many((int a, int b) => a == b));
  show('optional', () => optional(one));
  show('instantiated', () => instantiated(same));
}
