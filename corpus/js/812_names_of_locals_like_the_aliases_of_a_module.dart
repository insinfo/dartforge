// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// A local, a parameter, a function, a type parameter or a variable of a pattern
// may have a name with `$`, or one that the generated JavaScript gives to a
// member of the SDK (`$length` is its alias of `length`) or to its runtime.
typedef IntFunction = int Function(int);

int plain<T>(T value) => 1;
int typed<T>(T value) => T == int ? 2 : -2;

int $length(Iterable<int> all) => all.length;

class Shapes {
  int $length = 3;
  final int _x = 30;
  static int $first(Iterable<int> all) => all.first;
  int sum(Iterable<int> all) => all.length + $length;
  int private() {
    final _x = 4;
    return this._x + _x;
  }
}

class $Iterable<$T> {
  final $T $value;
  const $Iterable(this.$value);
  int count(Iterable<$T> all) => all.length;
}

IntFunction one() {
  const $length = plain;
  return $length;
}

IntFunction two() {
  const $length = typed;
  return $length;
}

List<int> listOne() {
  const $length = 1;
  return const [$length];
}

List<int> listTwo() {
  const $length = 2;
  return const [$length];
}

$Iterable<int> objectOne() {
  const $first = 1;
  return const $Iterable($first);
}

$Iterable<int> objectTwo() {
  const $first = 2;
  return const $Iterable($first);
}

List<int> unsafeOne() {
  const js_interop_unsafe = 1, _js_annotations = 2;
  return const [js_interop_unsafe, _js_annotations];
}

List<int> unsafeTwo() {
  const js_interop_unsafe = 3, _js_annotations = 4;
  return const [js_interop_unsafe, _js_annotations];
}

int over<$isEmpty>(Iterable<$isEmpty> all) => all.isEmpty ? 0 : 1;
int named(Iterable<int> all, {int $last = 3}) => all.last + $last;
int optional(Iterable<int> all, [int $last = 4]) => all.last + $last;

int local(Iterable<int> all) {
  int $single(Iterable<int> some) => some.single;
  return $single(all.take(1));
}

List<int> closure(Iterable<int> all) =>
    [5].map(($contains) => all.contains(1) ? $contains : 0).toList();

int pattern(Iterable<int> all) =>
    switch (all.length) { var $length => all.length + $length };

int loop(Iterable<int> all) {
  var sum = 0;
  for (final $elementAt in all) {
    sum += all.elementAt(0) + $elementAt;
  }
  for (var $isNotEmpty = 0; $isNotEmpty < 2; $isNotEmpty++) {
    if (all.isNotEmpty) sum += $isNotEmpty;
  }
  return sum;
}

int caught(Iterable<int> all) {
  try {
    throw 4;
  } on int catch ($length, $trace) {
    return all.length + $length + ($trace is StackTrace ? 0 : 1);
  }
}

int twice(Iterable<int> all) {
  final $length = 10, length = 20, length$ = 30, $length$ = 40, l$$length = 50;
  return all.length + $length + length + length$ + $length$ + l$$length;
}

int slots() {
  const K1$ = 1, K1$0123456789ab = 2, L$main = 3, t$1 = 4;
  final all = const [K1$, K1$0123456789ab, L$main, t$1];
  return all.reduce((a, b) => a * 10 + b);
}

class Tests<T> {
  bool test(Object? value) {
    final _is = 1;
    return value is T && _is == 1;
  }

  T cast(Object? value) {
    final _as = 2;
    return _as == 2 ? value as T : throw 'no';
  }

  List<T> list(T value) {
    final _eval = 1, _bind = 2;
    return <T>[if (_eval < _bind) value];
  }
}

T first<T>(Object? value) {
  final _is = 1, _as = 5, _eval = 3;
  if (value is List<T> && _is + _as + _eval == 9) return value.first;
  return value as T;
}

Iterable<int> syncStar(Iterable<int> _yieldStar) sync* {
  final _current = 1, _datum = 2;
  yield _current;
  yield* _yieldStar;
  yield _datum;
}

Future<int> asynchronous(Stream<int> values) async {
  var _current = 0;
  await for (final _datum in values) {
    _current += _datum;
  }
  return _current;
}

Stream<int> asyncStar(Stream<int> _yieldStar) async* {
  final _current = 7;
  yield _current;
  yield* _yieldStar;
}

bool _is(int _as) => _as == 1;

void main() async {
  final Iterable<int> all = [1, 2].map((e) => e);
  print('${$length(all)} ${Shapes.$first(all)} ${Shapes().sum(all)} ${Shapes().private()}');
  print('${one()(0)} ${two()(0)} ${identical(one(), two())}');
  print('${listOne()} ${listTwo()} ${unsafeOne()} ${unsafeTwo()}');
  print('${objectOne().$value} ${objectTwo().$value} ${objectOne().count(all)}');
  print('${objectOne().runtimeType} ${objectOne()} ${<$Iterable<String>>[].runtimeType}');
  print('${over(all)} ${over(<int>[])} ${named(all)} ${named(all, $last: 1)} ${optional(all)}');
  print('${local(all)} ${closure(all)} ${pattern(all)} ${loop(all)} ${caught(all)}');
  print('${twice(all)} ${slots()}');
  final tests = Tests<int>();
  print('${tests.test(1)} ${tests.test('x')} ${tests.cast(3)} ${tests.list(8)}');
  try {
    tests.cast('x');
    print('no error');
  } on TypeError {
    print('TypeError');
  }
  print('${first<int>([4])} ${first<int>(6)} ${_is(1)}');
  print(syncStar([5]).toList());
  print(await asynchronous(Stream.fromIterable([1, 2])));
  print(await asyncStar(Stream.fromIterable([1])).toList());
}
