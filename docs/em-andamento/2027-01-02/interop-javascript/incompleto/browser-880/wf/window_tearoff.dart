// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  final Object o = id(window); final f = o.toString; print(f()); final dynamic d = o; final g = d.scrollTo; print(g is Function); print(d.hashCode is int);
  print('END');
}
