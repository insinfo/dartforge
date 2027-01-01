// The time of `==`, sets, maps, `is`, `as` and interpolation over values whose type is not known. Least time of the batches, in ns.
import 'dart:js_interop';
import 'dart:typed_data';

@JS('eval')
external JSAny? evaluate(String source);
@JS('performance.now')
external double now();

int sink = 0;

class Plain {
  Plain(this.n);
  final int n;
}

class Equal {
  Equal(this.n);
  final int n;
  @override
  bool operator ==(Object other) => other is Equal && other.n == n;
  @override
  int get hashCode => n;
}

class Sub extends Equal {
  Sub(super.n);
  @override
  String toString() => 's$n';
}

enum Kind { a, b, c }

void measure(String name, List<Object?> values, void Function(List<Object?>) f) {
  var best = double.infinity;
  for (var round = 0; round < 60; round++) {
    final start = now();
    for (var i = 0; i < 20; i++) {
      f(values);
    }
    final time = (now() - start) * 1e6 / (20 * values.length);
    if (round >= 10 && time < best) best = time;
  }
  print('$name(RunTime): ${best.toStringAsFixed(1)} ns.');
}

void equals(List<Object?> v) {
  var n = 0;
  Object? last = v.last;
  for (final x in v) {
    if (x == last) n++;
    last = x;
  }
  sink += n;
}

void equalsDynamic(List<Object?> v) {
  var n = 0;
  dynamic last = v.last;
  for (final dynamic x in v) {
    if (x == last) n++;
    last = x;
  }
  sink += n;
}

void isList(List<Object?> v) {
  var n = 0;
  for (final x in v) {
    if (x is List) n++;
  }
  sink += n;
}

void isInts(List<Object?> v) {
  var n = 0;
  for (final x in v) {
    if (x is List<int>) n++;
  }
  sink += n;
}

void isComparable(List<Object?> v) {
  var n = 0;
  for (final x in v) {
    if (x is Comparable<Object>) n++;
  }
  sink += n;
}

void asObjects(List<Object?> v) {
  for (final x in v) {
    sink += (x as Iterable<Object?>).length;
  }
}

void text(List<Object?> v) {
  for (final x in v) {
    sink += '$x'.length;
  }
}

void type(List<Object?> v) {
  for (final x in v) {
    if (x.runtimeType == int) sink++;
  }
}

void set(List<Object?> v) {
  final s = <Object?>{};
  v.forEach(s.add);
  for (final x in v) {
    if (s.contains(x)) sink++;
  }
}

void map(List<Object?> v) {
  final s = <Object?, int>{};
  for (final x in v) {
    s[x] = (s[x] ?? 0) + 1;
  }
  sink += s.length;
}

void indexOf(List<Object?> v) {
  for (var i = 0; i < 20; i++) {
    sink += v.indexOf(v[v.length - 1 - i]);
  }
}

void main() {
  const n = 200;
  final plain = <Object?>[for (var i = 0; i < n; i++) Plain(i)];
  final equal = <Object?>[for (var i = 0; i < n; i++) i.isEven ? Equal(i ~/ 2) : Sub(i ~/ 2)];
  final numbers = <Object?>[for (var i = 0; i < n; i++) i.isEven ? i : i / 2];
  final texts = <Object?>[for (var i = 0; i < n; i++) 'text $i'];
  final lists = <Object?>[
    for (var i = 0; i < n; i++)
      switch (i % 4) { 0 => <int>[i], 1 => <String>['$i'], 2 => Uint8List(1), _ => <Object?>[i] }
  ];
  final foreign = <Object?>[for (var i = 0; i < n; i++) evaluate(i.isEven ? '({a: $i})' : '(new Date($i))')];
  final mixed = <Object?>[
    for (var i = 0; i < n; i++)
      switch (i % 8) {
        0 => i, 1 => 't$i', 2 => Plain(i), 3 => Equal(i), 4 => Kind.values[i % 3], 5 => null, 6 => <int>[i], _ => (i, 'r')
      }
  ];
  final kinds = {
    'plain': plain, 'equal': equal, 'numbers': numbers, 'texts': texts, 'lists': lists, 'foreign': foreign, 'mixed': mixed
  };
  final tests = {
    'equals': equals, 'dynamic': equalsDynamic, 'is_list': isList, 'is_ints': isInts, 'is_comparable': isComparable, 'type': type,
    'text': text, 'set': set, 'map': map, 'index_of': indexOf
  };
  for (final MapEntry(key: name, value: f) in tests.entries) {
    for (final MapEntry(:key, :value) in kinds.entries) {
      measure('${name}_$key', value, f);
    }
  }
  measure('as_lists', lists, asObjects);
  print('@@DONE ${sink > 0}');
}
