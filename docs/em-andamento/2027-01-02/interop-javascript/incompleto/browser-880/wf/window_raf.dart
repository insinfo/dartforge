// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  await window.animationFrame; print('frame');
  final i = window.requestAnimationFrame((t) {}); print(i > 0); window.cancelAnimationFrame(i);
  print('END');
}
