// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  final dynamic w = id(window); print(w.innerWidth > 0); w.name = 'own'; print(w.name); print(w.toString()); print(w == window);
  try { w.nothing(); } on NoSuchMethodError { print('NoSuchMethodError'); }
  print('END');
}
