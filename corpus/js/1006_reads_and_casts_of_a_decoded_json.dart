// What a `fromJson` does with values whose type is not known: index and key of
// a `dynamic`, tests and casts.
import 'dart:collection';
import 'dart:convert';

class ByInt {
  String operator [](int i) => 'int $i';
}

class ByText {
  String operator [](covariant String key) => 'text $key';
}

class ByAny {
  Object? operator [](Object? key) => 'any $key';
}

class ByType<T> {
  Object? operator [](T key) => '$T $key';
}

class ByOptional {
  Object? operator [](dynamic key) => 'dynamic $key';
}

class Narrow extends ByType<dynamic> {
  @override
  Object? operator [](covariant int key) => 'narrow $key';
}

class Own extends MapBase<String, Object?> {
  final Map<String, Object?> inner = {'a': 1, 'id': 'own'};
  @override
  Object? operator [](Object? key) => inner[key];
  @override
  void operator []=(String key, Object? value) => inner[key] = value;
  @override
  Iterable<String> get keys => inner.keys;
  @override
  Object? remove(Object? key) => inner.remove(key);
  @override
  void clear() => inner.clear();
}

class Missing {
  @override
  dynamic noSuchMethod(Invocation i) => 'missing ${i.positionalArguments}';
}

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  } on RangeError {
    return 'RangeError';
  } on UnsupportedError {
    return 'UnsupportedError';
  }
}

Object? read(dynamic value, dynamic key) => value[key];

String kinds(Object? v) => [
      v is String,
      v is int,
      v is num,
      v is bool,
      v is Map,
      v is Map<String, dynamic>,
      v is Map<String, int>,
      v is List,
      v is List<String>,
      v is Iterable,
      v is Comparable,
      v is Comparable<String>,
      v is Comparable<num>,
      v is Pattern,
      v is Function,
      v is Record,
      v is ByAny,
      v is ByType<int>,
      v is ByType,
      v is Map?,
      v is Comparable?,
      v is Pattern?,
      v is Object,
    ].map((b) => b ? '1' : '0').join();

String casts(Object? v) => [
      attempt(() => v as String),
      attempt(() => v as String?),
      attempt(() => v as int),
      attempt(() => v as int?),
      attempt(() => v as num),
      attempt(() => v as num?),
      attempt(() => v as bool),
      attempt(() => v as bool?),
      attempt(() => (v as double).isNaN),
      attempt(() => (v as double?)?.isNaN),
      attempt(() => (v as Map).length),
      attempt(() => (v as List?)?.length),
      attempt(() => (v as Map<String, dynamic>).length),
      attempt(() => (v as Comparable).runtimeType == v.runtimeType),
    ].join(', ');

T generic<T>(Object? v) => v as T;

void main() {
  final json = jsonDecode('{"id": 1, "name": "n", "price": 1.5, "ok": true, '
      '"none": null, "tags": ["a", "b"], "inner": {"x": [1, {"y": 2}]}}');
  print(json['id'] + json['tags'].length);
  print('${json['name'][0]} ${json['tags'][1]} ${json['inner']['x'][1]['y']}');
  print('${json['absent']} ${json['none']} ${json[1]} ${json[null]}');
  print(attempt(() => json['id']['x']));
  print(attempt(() => json['ok'][0]));
  print(attempt(() => json['tags'][2]));
  print(attempt(() => json['tags'][-1]));
  print(attempt(() => json['name'][5]));

  // Each receiver with keys that its `[]` takes. Twice: what the first read of
  // a type learns is used by the second.
  final receivers = <(Object?, List<Object?>)>[
    (ByInt(), [1, 2]),
    (ByText(), ['a', 'b']),
    (ByAny(), [1, 'a', null]),
    (ByType<dynamic>(), [1, 'a', null]),
    (ByType<int>(), [1]),
    (ByType<String>(), ['a']),
    (ByType<Object?>(), [1, 'a', null]),
    (ByType<int>(), [2]),
    (ByOptional(), [1, 'a']),
    (Narrow(), [1]),
    (Own(), ['a', 'id', 1, null]),
    (Missing(), [1, 'a']),
    (<int, String>{1: 'one'}, [1, 'a', null]),
    (<String, int>{'a': 7}, [1, 'a', null]),
    (<Object?, Object?>{null: 'null', 1: 'n'}, [1, 'a', null]),
    (const {'a': 'constant'}, [1, 'a']),
    (HashMap<String, int>.of({'a': 3}), [1, 'a']),
    (SplayTreeMap<String, int>.of({'a': 4}), ['a', 'b']),
    (UnmodifiableMapView({'a': 5}), [1, 'a']),
    ([10, 20], [0, 1]),
    (const ['x', 'y'], [0, 1]),
    ('text', [0, 3]),
    (List<int>.unmodifiable([5, 6]), [0, 1]),
    (json, ['id', 'name', 1]),
    (LinkedHashMap<String, int>.identity()..['a'] = 9, ['a', 'b']),
  ];
  for (var round = 0; round < 2; round++) {
    for (final (r, keys) in receivers) {
      print([for (final key in keys) attempt(() => read(r, key))].join(', '));
    }
  }

  final values = <Object?>[
    1,
    1.5,
    'text',
    true,
    null,
    [1],
    ['a'],
    <String>['b'],
    {'a': 1},
    <String, int>{'a': 1},
    <int, int>{},
    json,
    json['tags'],
    main,
    (1, 2),
    ByAny(),
    ByType<int>(),
    ByType<String>(),
    #symbol,
    DateTime(2020),
    2,
    'z',
    false,
    -0.5,
    BigInt.one,
    const Duration(seconds: 1),
  ];
  for (var round = 0; round < 2; round++) {
    for (final v in values) {
      print('${kinds(v)} ${v is double || v is int ? '' : casts(v)}');
    }
  }
  print(casts(1).split(', ').take(8).join(', '));
  print(casts(1.5).split(', ').take(10).join(', '));
  print([
    attempt(() => generic<int>('a')),
    attempt(() => generic<int?>(null)),
    attempt(() => generic<String>('b')),
    attempt(() => generic<Map<String, dynamic>>(json).length),
    attempt(() => generic<List<int>>(json['tags'])),
  ].join(', '));
}
