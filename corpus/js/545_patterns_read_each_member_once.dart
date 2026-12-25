// What a pattern read once is not read again by the next cases, by the other side
// of `&&`/`||` or after the guard; a wildcard element of a list is not read.
import 'dart:collection';

final log = <String>[];
String done(Object? r) {
  final s = '$r $log';
  log.clear();
  return s;
}

class L<T> extends ListBase<T> {
  final List<T> i;
  final String n;
  L(this.i, [this.n = 'l']);
  @override
  int get length {
    log.add('$n.length');
    return i.length;
  }

  @override
  set length(int n) {}
  @override
  T operator [](int k) {
    log.add('$n[$k]');
    return i[k];
  }

  @override
  void operator []=(int k, T v) => i[k] = v;
  @override
  List<T> sublist(int a, [int? b]) {
    log.add('$n.sublist($a,$b)');
    return i.sublist(a, b);
  }
}

class P {
  final Object? a;
  final num v;
  P(this.a, [this.v = 0]);
  Object? get x {
    log.add('x');
    return a;
  }

  num get y {
    log.add('y');
    return v;
  }

  double get d {
    log.add('d');
    return v.toDouble();
  }

  String m() => 'm';
}

class Q extends P {
  Q(super.a, [super.v]);
}

extension E on P {
  int get ext {
    log.add('ext');
    return 5;
  }
}

class K {
  final int n;
  const K(this.n);
  @override
  bool operator ==(Object other) {
    log.add('$n==${other is K ? other.n : other}');
    return other is K && other.n == n;
  }

  @override
  int get hashCode => n;
  // dart2js prints the minified class name in `Instance of`.
  @override
  String toString() => 'K($n)';
  bool operator <(int k) {
    log.add('$n<$k');
    return n < k;
  }
}

bool g(Object? o, bool r) {
  log.add('guard $o');
  return r;
}

String lists(Object? o) => switch (o) {
      [] => 'empty',
      [1, _] => '1 any',
      [_, 1] => 'any 1',
      [var a, var b, 9] => '$a $b 9',
      [var a, ..., 7] => '$a ... 7',
      [var a, ...var r] when g(a, false) => '$a $r',
      [var a, ...var r] => '$a rest $r',
      _ => 'other',
    };

String objects(P p) {
  switch (p) {
    case Q(x: 1):
      return 'Q x 1';
    case P(x: 2, y: > 3):
      return 'x 2 y > 3';
    case P(y: > 3):
      return 'y > 3';
    case P(x: int v, d: 0.0) when g(v, v > 5):
      return 'int $v';
    case Q(x: [var a, var b]):
      return '$a $b';
    case P(x: String(length: 3), ext: 5):
      return 'ext';
    case P(:var ext, :var x, :var d):
      return '$ext $x ${d.toStringAsFixed(1)}';
  }
}

String keys(Object? o) => switch (o) {
      const K(1) => 'one',
      [const K(1)] => 'list one',
      [const K(2), ...] => 'list two',
      [const K(1), _] => 'list one any',
      K() && < 3 => 'less',
      K() && < 5 && == const K(4) => 'four',
      K() && == const K(4) || == const K(4) => 'never',
      K() && < 5 => 'less 5',
      _ => 'other',
    };

Future<String> later(L<int> l) async {
  switch (l) {
    case [var a, _] when await Future.value(a > 5):
      return 'first $a';
    case [var a, var b] when await Future.value(b > 5):
      return 'second $a $b';
    case [var a, ...]:
      return 'third $a';
  }
  return 'none';
}

void main() async {
  for (final l in <List<Object?>>[[], [1, 3], [3, 1], [4, 5, 9], [4, 5, 6, 7], [2], [8, 8, 8]]) {
    print(done(lists(L(l))));
  }
  for (final p in [Q(1), P(2, 4), P(1, 4), P(7), P(3), Q([1, 2]), P('abc'), Q(null, 2)]) {
    print(done(objects(p)));
  }
  for (final k in <Object?>[K(1), K(2), K(4), K(9), L([const K(1)]), L([K(2), 0]), L([K(1), 0]), 3]) {
    print(done(keys(k)));
  }
  print(done(await later(L([6, 1]))));
  print(done(await later(L([1, 6]))));
  print(done(await later(L([1, 1, 1]))));
  Object o = L([L([1, 2], 'in'), 3], 'out');
  if (o case [[_, 1], _] || [[var _, 2], 3]) print(done('or'));
  if (o case List(length: 2) && [[int a, int b], ...]) print(done('$a $b'));
  if (o case [List l, _] && [[var a, _], _]) print(done('$a ${l.length}'));
  if (o case List(first: L(:var n)) && [L(n: var k), ...]) print(done('$n $k'));
  if (o case [...]) print(done('any'));
  if (o case [...var r]) print(done(r.length));
  if (o case [..., _]) print(done('last'));
  var [[a, _], b] = o as L;
  print(done('$a $b'));
  [[_, a], _] = o;
  print(done(a));
  var (P(x: q, :m) && P(x: r)) = P(3);
  print(done('$q $r ${m()}'));
  for (var i = 0; i < 2; i++) {
    final l = L([i, i]);
    print(done(switch (l) { [0, 0] => 'zero', [1, 0] => 'one zero', [1, 1] => 'one' , _ => '' }));
  }
  final rec = (L([1], 'r'), z: P(4));
  print(done(switch (rec) { ([2], z: _) => 'two', ([1], z: P(x: 5)) => '5', ([var a], z: P(:var x)) => '$a $x', _ => '' }));
  if (P(3) case P(x: var u as int) && P(x: int w)) print(done('$u $w'));
  if (L([3, null]) case [var u!, null] && [var w?, _]) print(done('$u $w'));
  Map<String, Object?> mm = {'a': L([1], 'm')};
  if (mm case {'a': [2]} || {'a': [1]}) print(done('map'));
}
