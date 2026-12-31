// The arguments of a dynamic call are checked against the types of the
// parameters with the type arguments of the call and of the receiver: a generic
// function is no `T Function(E)`.
class Box<T> {
  final T value;
  Box(this.value);
  R mapped<R>(R Function(T) f) => f(value);
  T from<S>(T Function(S) f, S s) => f(s);
  R both<R, S>(R Function(T, S) f, S s) => f(value, s);
  void named<S>({Map<S, T>? map, S Function(T)? f}) {}
}

T generic<T>(x) => x as T;
T same<T>(T x) => x;
Object? apply(Object? f(Object a), Object a) => f(a);
S applied<S>(S f(S s), S s) => f(s);

void check(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on TypeError {
    print('$name: TypeError');
  }
}

void main() {
  T local<T>(a) => a as T;
  final dynamic list = <Object>[1, 2, 3], ints = <int>[1, 2, 3];
  final dynamic box = Box<int>(4);
  check('map generic', () => list.map(generic));
  check('map plain', () => list.map((x) => '$x').toList());
  check('map int', () => ints.map((int x) => x + 1).toList());
  check('map String', () => ints.map((String x) => x));
  check('map Object', () => list.map((int x) => x));
  check('map<int>', () => ints.map<int>((int x) => x * 2).toList());
  check('map<String>', () => ints.map<String>((int x) => x * 2));
  check('fold', () => ints.fold(0, (a, b) => (a as int) + (b as int)));
  check('fold int', () => ints.fold(0, (int a, int b) => a + b));
  check('fold<int>', () => ints.fold<int>(0, (int a, int b) => a + b));
  check('fold generic', () => ints.fold(0, same));
  check('mapped', () => box.mapped((int x) => x + 1));
  check('mapped<String>', () => box.mapped<String>((int x) => '$x'));
  check('mapped wrong', () => box.mapped((String x) => x));
  check('mapped generic', () => box.mapped(same));
  check('from<String>', () => box.from<String>((String s) => s.length, 'ab'));
  check('from', () => box.from((String s) => s.length, 'ab'));
  check('from result', () => box.from<String>((String s) => s, 'ab'));
  check('both', () => box.both<int, String>((int a, String b) => a, 'b'));
  check('both wrong', () => box.both<int, int>((int a, String b) => a, 1));
  check('named', () => box.named<String>(map: {'a': 1}, f: (int x) => 'x'));
  check('named map', () => box.named<int>(map: {'a': 1}));
  check('named f', () => box.named<int>(f: (int x) => 'x'));
  check('downcast', () => apply(local as dynamic, 42));
  check('dynamic apply', () => (apply as dynamic)(local, 42));
  check('dynamic applied', () => (applied as dynamic)(same, 42));
  check('applied<int>', () => (applied as dynamic)<int>((int x) => -x, 42));
  final dynamic d = local;
  check('assigned', () {
    final Object? Function(Object) f = d;
    return f(1);
  });
  check('instantiated', () {
    final int Function(Object?) f = local;
    return list.map(f).toList();
  });
}
