// `is List` in a program with interop: arrays of Dart, of JavaScript, and what is no list. Least time of the batches, in ns.
import 'dart:js_interop';

@JS('performance.now')
external double now();
@JS('eval')
external JSAny? evaluate(String source);

int sink = 0;

class Plain {}

@pragma('dart2js:noInline')
int lists(List<Object?> all) {
  var n = 0;
  for (var i = 0; i < all.length; i++) {
    if (all[i] is List) n++;
  }
  return n;
}

@pragma('dart2js:noInline')
int listsOfInt(List<Object?> all) {
  var n = 0;
  for (var i = 0; i < all.length; i++) {
    if (all[i] is List<int>) n++;
  }
  return n;
}

@pragma('dart2js:noInline')
int iterables(List<Object?> all) {
  var n = 0;
  for (var i = 0; i < all.length; i++) {
    if (all[i] is Iterable) n++;
  }
  return n;
}

@pragma('dart2js:noInline')
int casts(List<Object?> all) {
  var n = 0;
  for (var i = 0; i < all.length; i++) {
    n += (all[i] as List).length;
  }
  return n;
}

// The walk of a decoded JSON value.
@pragma('dart2js:noInline')
int walk(Object? value) {
  if (value is Map) {
    var n = 1;
    value.forEach((_, v) => n += walk(v));
    return n;
  }
  if (value is List) {
    var n = 1;
    for (final v in value) {
      n += walk(v);
    }
    return n;
  }
  return 1;
}

final rows = <(String, int, int Function())>[];

void add(String name, int n, int Function() f) => rows.add((name, n, f));

void main() {
  final own = List<Object?>.generate(1000, (i) => <int>[i]);
  final growable = List<Object?>.generate(1000, (i) => i.isEven ? <int>[i] : <String>['$i']);
  final outside = List<Object?>.generate(1000, (i) => (evaluate('[$i]') as JSArray).toDart);
  final plain = List<Object?>.generate(1000, (i) => Plain());
  final mixed = List<Object?>.generate(1000, (i) => switch (i % 4) { 0 => i, 1 => '$i', 2 => <int>[i], _ => Plain() });
  Object? tree(int depth) => depth == 0 ? depth : List<Object?>.generate(6, (i) => i.isEven ? tree(depth - 1) : '$i');
  final json = tree(6);
  final size = walk(json);
  add('is_list_own', 1000, () => lists(own));
  add('is_list_two_types', 1000, () => lists(growable));
  add('is_list_of_javascript', 1000, () => lists(outside));
  add('is_list_no_list', 1000, () => lists(plain));
  add('is_list_mixed', 1000, () => lists(mixed));
  add('is_list_of_int_own', 1000, () => listsOfInt(own));
  add('is_list_of_int_mixed', 1000, () => listsOfInt(mixed));
  add('is_iterable_own', 1000, () => iterables(own));
  add('is_iterable_mixed', 1000, () => iterables(mixed));
  add('as_list_own', 1000, () => casts(own));
  add('walk_json', size, () => walk(json));
  final best = <String, double>{};
  for (var round = 0; round < 60; round++) {
    if (round == 20) best.clear();
    for (final (name, n, f) in rows) {
      final times = n > 1000 ? 5 : 50;
      final start = now();
      for (var i = 0; i < times; i++) {
        sink += f();
      }
      final time = (now() - start) * 1e6 / (n * times);
      if (time < (best[name] ?? double.infinity)) best[name] = time;
    }
  }
  best.forEach((name, time) => print('$name(RunTime): ${time.toStringAsFixed(2)} ns.'));
  print(sink > 0 ? '@@DONE' : '@@BAD');
}
