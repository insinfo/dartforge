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
  T first<T extends Element>(List<Element> l) => l.whereType<T>().first; print(first<TableElement>(document.body!.querySelectorAll('*').toList()).rows.length); print([document.createElement('hr')].map((e) => e.tagName).toList());
  print('END');
}
