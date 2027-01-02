// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  final Object o = id(window); print(o is Window); print(o is EventTarget); print(o is WindowBase); print(o is Node); print(o is GlobalEventHandlers); print(o is List);
  print('END');
}
