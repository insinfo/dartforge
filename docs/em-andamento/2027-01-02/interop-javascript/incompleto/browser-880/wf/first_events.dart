// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, avoid_print
import 'dart:async';
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

class Holder {
  Holder(this.e);
  final Element e;
}

extension on Element {
  String get own => 'own $tagName';
}

Future<void> main() async {
  final b = document.createElement('button'); b.onClick.listen((e) { print(e.type); print(e.client.x); print(identical(e.target, b)); }); b.dispatchEvent(MouseEvent('click')); final k = KeyboardEvent('keydown'); print(k.keyCode); print(k is UIEvent); final w = WheelEvent('wheel'); print(w.deltaY);
  print('END');
}
