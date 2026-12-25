// Records with named fields in the program and in the library that it uses: the
// headers of `dart:io` come out of a record `(value: …, parameters: …)` in the
// newer SDKs. Each shape has one class, whoever creates the record.
import 'dart:io';

typedef Header = ({String value, Map<String, String?> parameters});

Header headerOf(String text) {
  final parsed = HeaderValue.parse(text);
  return (value: parsed.value, parameters: parsed.parameters);
}

String describe(Object? record) => switch (record) {
  (a: final a) => 'a $a',
  (x: final x, y: final y) => 'xy $x $y',
  (value: final v, parameters: Map(length: final n)) => 'header $v $n',
  (value: final v, parameters: final p) => 'other $v $p',
  (final first, value: final v) => 'first $first $v',
  (final first, final second) => 'pair $first $second',
  _ => 'none',
};

void main() {
  // The library makes its records before the program makes the first one.
  final type = ContentType.parse('text/html; charset=UTF-8; level="1"');
  print('$type ${type.primaryType} ${type.subType} ${type.charset}');
  final header = HeaderValue.parse('form-data; name="field"; filename="a.txt"');
  print('${header.value} ${header.parameters}');

  final records = <Object?>[
    (a: 1),
    (x: 1.5, y: 'two'),
    (value: 'v', parameters: 3),
    headerOf('attachment; filename=b; size=10'),
    (0, value: 1),
    (0, 1),
    (z: 0),
  ];
  for (final record in records) {
    print('$record: ${describe(record)}');
  }
  print(records);

  // Equality and hash codes between equal and different shapes.
  final set = {
    (a: 1),
    (a: 1),
    (value: 1, parameters: 2),
    (parameters: 2, value: 1),
    (x: 1, y: 2),
    (y: 2, x: 1),
    (1, value: 2),
    (1, 2),
  };
  print(set.length);
  print(set.contains((parameters: 2, value: 1)));
  print(set.contains((parameters: 1, value: 2)));
  final Object one = (value: 1, parameters: 2), other = (x: 1, y: 2);
  print('${one == other} ${one == (value: 1, parameters: 2)}');
  print(one.hashCode == (value: 1, parameters: 2).hashCode);
  print(one.runtimeType);

  // An untyped access.
  final dynamic untyped = headerOf('inline; size=2');
  print('${untyped.value} ${untyped.parameters}');
  try {
    untyped.a;
  } on NoSuchMethodError {
    print('no field a');
  }
}
