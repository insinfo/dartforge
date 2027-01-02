@JS()
library;

import 'package:js/js.dart';

@JS('eval')
external Object? run(String source);

@JS('Math.abs')
external int jsAbs(int x);

@JS('Math.abs')
external int otherAbs(int x);

@JS('Math.max')
external num most([num? a, num? b, num? c]);

@JS('tools.count')
external int count([Object? a, Object? b]);

@JS('tools.word')
external int word(int x);

@JS('tools.nothing')
external int nothing(int x);

@JS('tools.same')
external T same<T>(T x);

@JS('tools.owner')
external bool owner(int x);

@JS('tools')
class Tools {
  external static int word(int x);
  external static int count([Object? a, Object? b]);
  external static bool owner(int x);
}

Object? seen(Object? v) => v;

void show(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : 'another error'}');
  }
}

String shape(Object? v) => [
      v is Function,
      v is int Function(int),
      v is int Function(),
      v is int Function([int]),
      v is String Function(int),
      v is num Function(int),
      v is Object? Function(Never),
      v is num Function([num?, num?]),
      v is T Function<T>(T),
      v is void Function(String),
      v is bool Function(int),
    ].map((b) => b ? 1 : 0).join();

int twice(int Function(int) f, int x) => f(f(x));

void main() {
  run('globalThis.tools = {count() { return arguments.length; }, word(x) { return "w" + x; }, nothing(x) {}, '
      'same(x) { return x; }, owner(x) { return this === globalThis.tools; }}');
  show('abs', () => shape(seen(jsAbs)));
  show('most', () => shape(seen(most)));
  show('count', () => shape(seen(count)));
  show('same', () => shape(seen(same)));
  show('static word', () => shape(seen(Tools.word)));
  show('static count', () => shape(seen(Tools.count)));
  show('static owner', () => shape(seen(Tools.owner)));
  show('cast', () => (seen(jsAbs) as int Function(int))(-2));
  show('wrong cast', () => (seen(jsAbs) as int Function())());
  show('wrong cast of the result', () => seen(jsAbs) as String Function(int) == null);
  show('wrong cast of a static', () => seen(Tools.word) as int Function() == null);
  show('runtimeType', () => seen(jsAbs).runtimeType);
  show('runtimeType of optional', () => seen(most).runtimeType);
  show('runtimeType of generic', () => seen(same).runtimeType);
  show('runtimeType of static', () => seen(Tools.word).runtimeType);
  show('identical', () => [
        identical(seen(jsAbs), seen(jsAbs)),
        seen(jsAbs) == seen(jsAbs),
        seen(jsAbs) == seen(otherAbs),
        seen(jsAbs).hashCode == seen(jsAbs).hashCode,
        {seen(jsAbs), seen(jsAbs)}.length,
        seen(Tools.word) == seen(word),
      ]);
  show('dynamic call', () => (seen(jsAbs) as dynamic)(-3));
  show('dynamic call with a text', () => (seen(jsAbs) as dynamic)('-3'));
  show('dynamic call without argument', () => (seen(jsAbs) as dynamic)());
  show('dynamic call with two', () => (seen(jsAbs) as dynamic)(1, 2));
  show('dynamic call of count', () => [
        (seen(count) as dynamic)(),
        (seen(count) as dynamic)(1),
        (seen(count) as dynamic)(1, 2),
      ]);
  show('dynamic call of count with three', () => (seen(count) as dynamic)(1, 2, 3));
  show('apply', () => Function.apply(seen(jsAbs) as Function, [-4]));
  show('apply with none', () => Function.apply(seen(jsAbs) as Function, []));
  show('apply of count', () => Function.apply(seen(count) as Function, [1]));
  show('count by its type', () {
    final f = count;
    return [f(), f(1), f(1, 2)];
  });
  show('count of a static by its type', () {
    final f = Tools.count;
    return [f(), f(1), f(1, 2)];
  });
  show('most', () {
    final f = most;
    return [f(1), f(1, 5), f(1, 5, 9)];
  });
  show('word', () {
    final f = word;
    final Object? v = f(1);
    return v;
  });
  show('word as a number', () {
    final f = word;
    return f(1) + 1;
  });
  show('nothing', () {
    final f = nothing;
    final Object? v = f(1);
    return v == null;
  });
  show('owner', () => [seen(owner) is bool Function(int) && owner(1), (seen(owner) as dynamic)(1), (seen(Tools.owner) as dynamic)(1)]);
  show('same', () {
    final f = same;
    return [f<int>(1), f('a')];
  });
  show('same of int', () {
    final int Function(int) f = same;
    return [f(3), shape(seen(f))];
  });
  show('same called as dynamic', () => (seen(same) as dynamic)(3));
  show('same called with a type', () => (seen(same) as dynamic)<int>(3));
  show('same called with a wrong type', () => (seen(same) as dynamic)<int>('3'));
  show('twice', () => twice(jsAbs, -5));
  show('map', () => [-1, -2].map(jsAbs).toList());
  show('a list of functions', () {
    final List<Object?> up = <int Function(int)>[];
    up.add(seen(jsAbs));
    return up.length;
  });
  show('a list of other functions', () {
    final List<Object?> up = <int Function()>[];
    up.add(seen(jsAbs));
    return up.length;
  });
  show('a constant', () {
    const f = jsAbs;
    const all = [jsAbs, Tools.word];
    return [identical(f, seen(jsAbs)), shape(seen(all[0])), shape(seen(all[1]))];
  });
  show('text', () => seen(jsAbs).toString().startsWith('Closure'));
}
