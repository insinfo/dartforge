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
  final d = document.createElement('div')..append(SpanElement())..append(ParagraphElement()); for (final c in d.children) print(c.tagName); for (final n in d.childNodes) print(n.nodeType); for (final c in d.querySelectorAll('span')) print(c.localName);
  print('END');
}
