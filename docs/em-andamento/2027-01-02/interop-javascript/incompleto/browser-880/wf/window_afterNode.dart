// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  print(document.body!.children.length > 0); final Object o = id(window); print(o is EventTarget); print('$o'); print(document.body is EventTarget);
  print('END');
}
