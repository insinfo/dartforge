// N245: in `case int v && > 5` over an `Object?` the value of `> 5` is an `int`,
// and it is compared without its box. Only what the left side proved counts: a
// `||`, a constant or a wildcard without a type promotes nothing.
import 'dart:typed_data';

String asInt(Object? o) => switch (o) {
      int v && > 5 && < 100 => 'between $v',
      int _ && >= 9223372036854775807 => 'largest',
      int _ && <= -9223372036854775807 => 'smallest',
      int() && == 3 => 'three',
      int v && (4 || 5) => 'four or five $v',
      int v && != 0 => 'other $v',
      int _ => 'zero',
      _ => 'no int',
    };

String asDouble(Object? o) => switch (o) {
      double v && > 5.5 => 'above $v',
      double _ && < -1 => 'below',
      double v && 0.0 => 'zero $v',
      double v && == 2 => 'two $v',
      double v && != 3.5 => 'not 3.5: $v',
      double _ => '3.5',
      _ => 'no double',
    };

String mixed(Object? o) => switch (o) {
      int _ && > 9007199254740992.0 => 'int above 2^53',
      int _ && == 9007199254740992.0 => 'int 2^53',
      double _ && > 9007199254740993 => 'double above 2^53',
      double _ && == 9007199254740992 => 'double 2^53',
      int _ && < double.infinity && > double.nan => 'never',
      int _ && > double.negativeInfinity => 'some int',
      double _ && > double.negativeInfinity => 'some double',
      _ => 'other',
    };

String eitherSide(num? n) => switch (n) {
      (int _ || double _) && == 6 => 'six',
      num _ && > 5 => 'big',
      _? && < 0 => 'negative',
      final v? && == 0 => 'zero ${1 / v}',
      null => 'null',
      _ => 'small',
    };

String generic<T>(T value) => switch (value) {
      int v && > 5 => 'int $v',
      double v && > 5 => 'double $v',
      String v && 'x' => 'text $v',
      _ => 'other',
    };

String later(Object? o) {
  if (o is int) {
    switch (o) {
      case > 5:
        return 'int > 5';
      case 5 when o.isOdd:
        return 'five';
    }
  }
  if (o case double _? && final v && (> 1.0 || < -1.0)) return 'double $v';
  return 'rest';
}

class Weird implements Comparable<Object> {
  final List<String> log;
  Weird(this.log);
  bool operator >(Object other) { log.add('> $other'); return true; }
  bool operator <(Object other) { log.add('< $other'); return false; }
  @override
  bool operator ==(Object other) { log.add('== $other'); return other is int; }
  @override
  int get hashCode => 1;
  @override
  int compareTo(Object other) => 0;
  @override
  String toString() => 'Weird';
}

// The operators of the class still run, once for each pattern.
String ofClass(Object? o) => switch (o) {
      Weird _ && < 3 => 'less',
      Weird _ && == 'a' => 'equal',
      Weird _ && > 4 => 'greater',
      _ => 'other',
    };

String ofDynamic(dynamic d) => switch (d) {
      int _ && > 5 => 'int',
      < 3 => 'less',
      _ => 'other',
    };

extension type Meters(int value) {
  bool operator >(int other) => value > other * 1000;
}
String ofMeters(Object? o) => switch (o) { Meters _ && > 5 => 'far', int _ && > 5 => 'near', _ => 'here' };

// Loops whose body only compares, over lists of objects.
int count(List<Object?> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case int v && > 5 && < 90:
        s += v;
      case double _ && > 5.5:
        s += 1000;
      case null || 3 || 'x':
        s += 1;
    }
  }
  return s;
}

void main() {
  final values = <Object?>[
    null, 0, 3, 4, 5, 6, 99, 100, -1, 9223372036854775807, -9223372036854775807, -9223372036854775807 - 1,
    9007199254740991, 9007199254740992, 4611686018427387904, //
    0.0, -0.0, 2.0, 3.5, 5.5, 5.6, -1.5, 9007199254740992.0, 9007199254740994.0, 1e300,
    double.infinity, double.negativeInfinity, double.nan, 'x', 'text', true, [1],
  ];
  for (final v in values) {
    print('$v: ${asInt(v)}; ${asDouble(v)}; ${mixed(v)}; ${generic<Object?>(v)}; ${later(v)}; ${ofMeters(v)}');
    if (v is num?) print('  ${eitherSide(v)}; ${generic(v)}');
    if (v is num) print('  ${ofDynamic(v)}');
  }
  print([generic<int>(6), generic<num>(6.5), generic<Comparable<Object>>('x')]);
  final log = <String>[];
  print([ofClass(Weird(log)), ofDynamic(Weird(log)), asInt(Weird(log)), eitherSide(7), log]);
  try {
    print(ofDynamic('text'));
  } on NoSuchMethodError {
    print('no operator');
  }
  print(count(values));
  print(count([for (var i = 0; i < 1000; i++) i % 3 == 0 ? i % 100 : (i % 3 == 1 ? i / 10 : 'x')]));
  print(count(Int64List.fromList([1, 6, 7, 95])));
}
