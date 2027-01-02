@JS()
library;

import 'package:js/js.dart';

@JS('eval')
external Object? run(String source);

@JS('tools.Box')
class Box {
  external Box();
  external T echo<T>(T x);
  external int twice(int x);
  external int get held;
}

@JS('tools.held')
external T Function<T>(T) get held;

Object? seen(Object? v) => v;
void show(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : 'another error'}');
  }
}

void main() {
  run('globalThis.tools = {held(x) { return x; }, Box: class { echo(x) { return x; } twice(x) { return 2 * x; } }}');
  final b = Box();
  show('direct', () => [b.echo(1), b.echo<int>(2)]);
  show('torn with a type', () {
    final f = b.echo;
    return f<int>(1);
  });
  show('torn with an inferred type', () {
    final f = b.echo;
    return f('a');
  });
  show('instantiated', () {
    final int Function(int) f = b.echo;
    return f(3);
  });
  show('dynamic', () => (seen(b.echo) as dynamic)(4));
  show('dynamic with a type', () => (seen(b.echo) as dynamic)<int>(4));
  show('plain', () => [1, 2].map(b.twice).toList());
  show('getter', () => held<int>(5));
  show('getter read', () {
    final f = held;
    return f<int>(6);
  });
}
