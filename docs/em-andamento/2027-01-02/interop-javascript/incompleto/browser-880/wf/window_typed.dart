// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  print(id(window).runtimeType.toString().isNotEmpty); print(window.runtimeType == window.runtimeType);
  print('END');
}
