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
  final d = document.createElement('article'); d.tabIndex = 1; d.tabIndex = d.tabIndex! + 1; d.text = (d.text ?? '') + 'y'; final i = document.createElement('input') as InputElement; i.maxLength = 3; i.maxLength = i.maxLength! - 1; print('${d.tabIndex} ${d.text} ${i.maxLength}'); final c = document.createElement('canvas') as CanvasElement; c.width = 4; c.height = c.width! * 2; print(c.height);
  print('END');
}
