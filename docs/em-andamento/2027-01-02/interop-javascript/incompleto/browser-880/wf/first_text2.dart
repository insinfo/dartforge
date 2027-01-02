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
  print('${document.createElement('button')}'); print(document.createElement('a').toString()); print('${Text('a')}'.isNotEmpty); print(Event('x').toString().isNotEmpty); print('${document.body!.getBoundingClientRect() is Rectangle}');
  print('END');
}
