// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  window.on['own'].listen((e) => print(e.type)); window.dispatchEvent(Event('own')); window.onResize.listen((_) {}); print('listened');
  print('END');
}
