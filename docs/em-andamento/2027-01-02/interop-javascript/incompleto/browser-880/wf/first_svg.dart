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
  final s = document.querySelector('svg')!; print(s.tagName); print(s.children.length); print(s.classes.length); s.setAttribute('k', 'v'); print(s.attributes['k']);
  print('END');
}
