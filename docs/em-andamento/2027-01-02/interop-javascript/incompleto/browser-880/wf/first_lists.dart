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
  final l = document.body!.childNodes; print(l.length > 2); print(l.first.nodeType); print(l.sublist(0, 1).length); print(l.reversed.length == l.length); final h = document.getElementsByTagName('div'); print(h.isNotEmpty); print(h is List<Node>); print(h.any((e) => e is DivElement));
  print('END');
}
