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
  final r = document.body!.getBoundingClientRect(); print(r.width > 0); print(r == r); print(r.containsRectangle(r)); print(r.left + r.bottom > 0); print(r.hashCode == r.hashCode);
  print('END');
}
