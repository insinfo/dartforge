// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  final p = window.parent!; print(p is WindowBase); print(p is Window); print(window.top == null); p.postMessage('x', '*'); print('posted');
  print('END');
}
