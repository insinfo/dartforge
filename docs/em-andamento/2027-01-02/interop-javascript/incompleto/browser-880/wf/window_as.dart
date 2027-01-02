// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  final w = id(window) as Window; print(w.innerWidth! > 0);
  try { print(identical(id(window) as Element, null)); } on TypeError { print('TypeError'); }
  print('END');
}
