@JS()
library;

import 'package:js/js.dart';

@JS('eval')
external Object? run(String source);

@JS('Math.abs')
external int jsAbs(int x);

@JS('tools.count')
external int count([Object? a, Object? b]);

@JS('tools.list')
external Object list(int a, [Object? b]);

@JS('tools.nothing')
external int nothing(int x);

@JS('tools.any')
external Object? any(int x);

@JS('tools.same')
external T same<T extends num>(T x);

@JS('tools.pair')
external Object pair<K, V>(K k, [V? v]);

@JS('tools.calls')
external Object? calls(Function f, int n);

@JS('tools.callsText')
external Object? callsText(Function f);

@JS('tools.Box')
class Box {
  external Box(int x);
  external factory Box.made(int x);
  external int get x;
  external int twice(int y);
  external static Box of(int x);
  external static T echo<T>(T x);
  static int own(int x) => x + 1;
}

@JS()
@anonymous
class Options {
  external factory Options({int? a, String? b});
  external int? get a;
}

Object? seen(Object? v) => v;
int own(int x) => x < 0 ? -x : x;
int ownCount([Object? a, Object? b]) => a == null ? 0 : b == null ? 1 : 2;

void show(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : 'another error'}');
  }
}

void main() {
  run('globalThis.tools = {count() { return arguments.length; }, nothing(x) {}, any(x) { return {a: x}; }, '
      'list(a, b) { return String([a, b, arguments.length]); }, pair() { return String([...arguments]); }, '
      'same(x) { return x; }, calls(f, n) { try { return String(f(-1, -2, -3).valueOf()); } catch (e) { return "threw"; } }, '
      'callsText(f) { try { return String(f("-7")); } catch (e) { return "threw"; } }, '
      'Box: class { constructor(x) { this.x = x; } twice(y) { return this.x * y; } static of(x) { return new this(x); } '
      'static echo(x) { return x; } static made(x) { return new this(x + 1); } }}');
  show('a null result', () => [(nothing(1) as Object?) == null, (([1].map(nothing).first) as Object?) == null]);
  show('any object', () => [any(1) == null, (seen(any) as dynamic)(1) == null, any is Object? Function(int)]);
  show('any object by its name', () => any(1).toString() == [1].map(any).first.toString());
  show('a given null', () => [list(1), list(1, null), (seen(list) as dynamic)(1), (seen(list) as dynamic)(1, null)]);
  show('pair', () {
    final f = pair;
    return [f(1), f<int, int>(1), f(1, 2), pair(1, 2), (seen(pair) as dynamic)(1, null)];
  });
  show('bounds', () {
    final f = same;
    return [f(1), seen(f).runtimeType, (seen(f) as dynamic)(2)];
  });
  show('bound refused', () => (seen(same) as dynamic)<String>('a'));
  show('bound by default', () => (seen(same) as dynamic)('a'));
  show('instantiated', () {
    final int Function(int) f = same;
    final int Function(int) g = same;
    return [f(1), f == g, identical(f, g), f.runtimeType, [3].map<int>(same).first];
  });
  show('constant instantiated', () {
    const int Function(int) f = same;
    return [f(4), f.runtimeType];
  });
  show('allowInterop', () => [calls(allowInterop(jsAbs), 1), calls(allowInterop(own), 1)]);
  show('allowInterop of optional', () => [calls(allowInterop(count), 1), calls(allowInterop(ownCount), 1)]);
  show('allowInterop with a text', () => [callsText(allowInterop(jsAbs)), callsText(allowInterop(own))]);
  show('constructor', () {
    final f = Box.new;
    final Box b = f(3);
    return [b.x, b.twice(2), seen(f) is Box Function(int), seen(f) is Box Function(), seen(f).runtimeType];
  });
  show('factory', () {
    final f = Box.made;
    return [seen(f) is Box Function(int), seen(f) is Box Function()];
  });
  show('a static that gives an object', () {
    final f = Box.of;
    return [f(5).x, [6].map(Box.of).first.x, seen(f) is Box Function(int), seen(f) is int Function(int)];
  });
  show('a generic static', () {
    final f = Box.echo;
    return [f<int>(5), f('a'), seen(f).runtimeType];
  });
  show('a static of Dart', () => [Box.own(1), [1].map(Box.own).first, seen(Box.own) is int Function()]);
  show('an instance member', () {
    final f = Box(7).twice;
    return [seen(f) is int Function(int), seen(f) is int Function()];
  });
  show('the text', () => [seen(jsAbs).toString(), seen(own).toString()]);
  show('a field that holds it', () {
    final h = Holder(jsAbs);
    return [h.f(-8), h.run(-9)];
  });
  show('a switch', () => switch (seen(jsAbs)) { int Function() _ => 'none', int Function(int) f => f(-10), _ => 'another' });
}

class Holder {
  final int Function(int) f;
  Holder(this.f);
  int run(int x) => f(x);
}
