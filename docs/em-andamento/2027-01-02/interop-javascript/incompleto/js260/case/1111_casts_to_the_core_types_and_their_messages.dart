// diverge-ddc: the message of a failed cast of the web has the value and no `in type cast`.
// prod-follows-dart2js: the same message, without the library of a class.
// A cast of a dynamic value to one of the core types, nullable or not: what each value gives, and the
// whole message of the ones that fail.
class Sly {
  @override
  String toString() => 'sly';
  @override
  // ignore: hash_and_equals
  bool operator ==(Object other) => true;
  int call() => 1;
  noSuchMethod(Invocation invocation) => 1;
}

class Text implements Comparable<Text> {
  final String text;
  Text(this.text);
  @override
  int compareTo(Text other) => 0;
  @override
  String toString() => throw StateError('no text');
}

enum Color { red }

extension type Meters(int value) {}

final List<dynamic> values = [
  null, 0, -0.0, 1, -1, 2.5, 4294967295, 4294967296, 9007199254740992, 1e300, double.infinity, //
  double.negativeInfinity, double.nan, '', '1', 'text', true, false, Sly(), Color.red, Meters(3), //
  Object(), #symbol, (1, 2), (a: 1), Text('x'),
];

final Map<String, dynamic Function(dynamic)> casts = {
  'int': (v) => v as int,
  'int?': (v) => v as int?,
  'double': (v) => v as double,
  'double?': (v) => v as double?,
  'num': (v) => v as num,
  'num?': (v) => v as num?,
  'String': (v) => v as String,
  'String?': (v) => v as String?,
  'bool': (v) => v as bool,
  'bool?': (v) => v as bool?,
  'Meters': (v) => v as Meters,
  'Meters?': (v) => v as Meters?,
};

T bounded<T extends int?>(dynamic v) => v as T;
T free<T>(dynamic v) => v as T;

String shown(dynamic v) {
  try {
    return '$v';
  } catch (_) {
    return 'an object without text';
  }
}

String attempt(dynamic Function() body) {
  try {
    final v = body();
    return 'value ${shown(v)}';
  } on TypeError catch (e) {
    return 'TypeError <$e>';
  } catch (e) {
    return 'other ${e is StateError}';
  }
}

void main() {
  for (final MapEntry(key: name, value: cast) in casts.entries) {
    print('== $name');
    for (var i = 0; i < values.length; i++) {
      print('$i ${attempt(() => cast(values[i]))}');
    }
  }
  print('== type variables');
  for (var i = 0; i < values.length; i++) {
    final v = values[i];
    print('$i ${attempt(() => bounded<int>(v))} ${attempt(() => bounded<int?>(v))} '
        '${attempt(() => free<String>(v))} ${attempt(() => free<num?>(v))}');
  }
  print('== order');
  var calls = 0;
  dynamic next() => ++calls;
  print('${next() as int} ${next() as num} ${next() as double?} $calls');
  print(attempt(() => (next() as String) + (next() as String)));
  print(calls);
}
