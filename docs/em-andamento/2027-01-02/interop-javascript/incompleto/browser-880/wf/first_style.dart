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
  final e = document.createElement('div'); e.style.color = 'red'; print(e.style.color); print(e.style.cssText); print(e.getComputedStyle().runtimeType == e.style.runtimeType); print(e.style.getPropertyValue('color'));
  print('END');
}
