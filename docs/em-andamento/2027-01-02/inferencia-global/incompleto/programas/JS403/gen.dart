@JS()
library;

import 'package:js/js.dart';

@JS('eval')
external Object? run(String source);

@JS('tools.same')
external T same<T>(T x);

@JS('tools.Box')
class Box {
  external static T echo<T>(T x);
}

Object? seen(Object? v) => v;

void main() {
  run('globalThis.tools = {same(x) { return x; }, Box: class { static echo(x) { return x; } }}');
  final f = same;
  print(f<int>(1));
  print(f('a'));
  final int Function(int) g = same;
  print(g(2));
  final h = Box.echo;
  print(h<int>(3));
  print([4].map<int>(same).first);
  print(same(5));
  print((seen(same) as dynamic)(6));
  print(seen(same) is T Function<T>(T));
  print(seen(same) is int Function(int));
}
