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
  final Object o = id(document.createElement('button')); if (o case ButtonElement(:final disabled, :final text)) print('$disabled ${text!.isEmpty}'); final Object p = id(document.createElement('input')); switch (p) { case InputElement(:final type?): print(type); case _: print('no'); }
  final AnchorElement(:href, :text) = document.createElement('a') as AnchorElement; print('${href!.isEmpty} ${text!.isEmpty}');
  print('END');
}
