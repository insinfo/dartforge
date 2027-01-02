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
  Element? q(String s) => document.querySelector(s); q('canvas')?.title = 'c'; print(q('canvas')?.title); print(q('nothing')?.title); final s = q('select') as SelectElement?; print(s?.options.length); print(s!.selectedIndex);
  print('END');
}
