// Every form of constant that a default value may have, in the library whose
// private names it uses.
const bool _yes = true;
const int _three = 3;
const List<int> _some = [1, 2];
const List<int>? _none = null;
const Object _wide = _some;

T _same<T>(T x) => x;
int _twice(int x) => x * 2;

enum Level {
  low(1),
  high(2);

  final int weight;
  const Level(this.weight);
  static int _half(int x) => x ~/ 2;
}

class Pair<A, B> {
  final A a;
  final B b;
  const Pair(this.a, this.b);
  const Pair.of({required this.a, required this.b});
  @override
  String toString() => 'Pair<$A, $B>($a, $b)';
}

class Values {
  final List<Object?> all;
  Values([
    Object? list = const [
      0,
      if (_yes) 'yes' else 'no',
      if (_three > 5) 'large',
      ..._some,
      ...?_none,
    ],
    Object? set = const {
      if (!_yes) 0,
      ..._some,
      ...{7},
    },
    Object? map = const {
      'a': 1,
      if (_yes) 'b': [_three],
      ...{'c': _wide},
    },
    Object? record = const (1, name: 'n', [_three]),
    int Function(int) instantiated = _same<int>,
    int Function(int) implicit = _same,
    int Function(int) static = Level._half,
    int Function(int) function = _twice,
    String text = 'v$_three ${_yes ? 'on' : 'off'} ${_three * 2}',
    Symbol symbol = #_hidden,
    Symbol public = #a.b,
    Type type = List<int>,
    Level level = Level.high,
    Object pair = const Pair<int, List<String>>(1, ['x']),
    Object named = const Pair.of(b: 2, a: (1, 2)),
    num sum = _three + 0.5,
    Object? chosen = _yes ? _wide as List<int> : null,
    bool same = identical(_wide, _some),
    int length = 'four'.length,
    double tiny = 0.25,
    Object? or = _none ?? _some,
  ]) : all = [
          list,
          set,
          map,
          record,
          instantiated(4),
          implicit(5),
          static(6),
          function(7),
          text,
          symbol,
          public,
          type,
          level,
          pair,
          named,
          sum,
          chosen,
          same,
          length,
          tiny,
          or,
        ];
}

class ValuesNamed {
  final List<Object?> all;
  ValuesNamed({
    Object? list = const [if (_yes) ..._some else 'no', ...?_none],
    Object? record = const (_three, name: {_three: _yes}),
    int Function(int) instantiated = _same<int>,
    String text = '$_three' '$_yes',
    Symbol symbol = #_hidden,
    Object? choice = _yes ? 'first' : 'second',
  }) : all = [list, record, instantiated(1), text, symbol, choice];
}

// The same forms in functions that are generators or asynchronous.
Iterable<Object?> lazily([
  Object? list = const [if (_yes) 'lazy', ..._some],
]) sync* {
  yield list;
}

Future<Object?> later({
  Object? list = const [if (_yes) 'later', ..._some],
  Object? record = const (_three, [_three]),
}) async =>
    [list, record];
