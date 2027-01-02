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
  print(FormData().has('a')); final u = UrlSearchParams('a=1'); print(u.get('a')); final b = Blob(['abc']); print(b.size); final r = FileReader(); r.readAsText(b); await r.onLoad.first; print(r.result);
  print('END');
}
