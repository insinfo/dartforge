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
  final m = <Node, int>{document.createElement('i'): 1, Text('a'): 2, Comment('c'): 3}; print(m.values.toList()); print(m.keys.map((k) => k.nodeType).toList()); print(m.containsKey(document.createElement('i')));
  print('END');
}
