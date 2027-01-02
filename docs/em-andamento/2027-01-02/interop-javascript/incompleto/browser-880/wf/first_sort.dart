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
  final l = [document.createElement('b'), document.createElement('a')]..sort((a, b) => a.tagName.compareTo(b.tagName)); print(l.map((e) => e.localName).join()); print(l.indexOf(l[1])); print(l.contains(document.createElement('b')));
  print('END');
}
