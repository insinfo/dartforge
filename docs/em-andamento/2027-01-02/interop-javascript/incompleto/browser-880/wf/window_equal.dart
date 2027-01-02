// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  print(window == window); print(window.hashCode == window.hashCode); final s = {window}; print(s.contains(window));
  print('END');
}
