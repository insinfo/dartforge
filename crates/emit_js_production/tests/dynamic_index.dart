// Index and key of a `dynamic` that do not fit the receiver (`dynamic_index.rs`).
import 'dart:collection';
import 'dart:convert';
import 'dart:js_interop';
import 'dart:typed_data';

@JS('eval')
external JSAny? evaluate(String source);

class ByInt {
  String operator [](int i) => 'int $i';
}

class ByText {
  String operator [](covariant String key) => 'text $key';
}

class ByType<T> {
  Object? operator [](T key) => '$T $key';
}

class Narrow extends ByType<dynamic> {
  @override
  Object? operator [](covariant int key) => 'narrow $key';
}

class Missing {
  @override
  dynamic noSuchMethod(Invocation i) =>
      'missing ${i.memberName == #[]} ${i.positionalArguments}';
}

enum Kind { a, b }

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  } on RangeError {
    return 'RangeError';
  }
}

Object? read(dynamic value, dynamic key) => value[key];

void main() {
  final receivers = <Object?>[
    ByInt(),
    ByText(),
    ByType<dynamic>(),
    ByType<int>(),
    ByType<String>(),
    ByType<dynamic>(),
    ByType<int>(),
    Narrow(),
    Missing(),
    Kind.a,
    <int, String>{1: 'one'},
    <String, int>{'a': 7},
    [10, 20],
    const ['x'],
    'text',
    '',
    List<int>.unmodifiable([5, 6]),
    UnmodifiableListView([7, 8]),
    Uint8List.fromList([1, 2]),
    Float64List(2),
    12,
    1.5,
    true,
    main,
    (1, 'a'),
    #symbol,
    jsonDecode('[1, {"a": 2}]'),
    jsonDecode('{"a": 2}'),
    evaluate('[3, 4]'),
    evaluate('({a: 1})'),
    evaluate('new Map([[1, 2]])'),
  ];
  final keys = <Object?>[0, 1, -1, 2, 1.5, 4294967296, 'a', null, true];
  for (var round = 0; round < 2; round++) {
    for (final r in receivers) {
      print('${receivers.indexOf(r)}: ${[
        for (final k in keys) attempt(() => read(r, k))
      ].join(', ')}');
    }
  }
}
