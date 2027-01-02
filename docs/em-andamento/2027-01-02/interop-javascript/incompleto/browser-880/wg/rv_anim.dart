// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  document.body!.animate([{'opacity': 0}, {'opacity': 1}], 1000); final List l = document.body!.getAnimations(); final dynamic a = l.first; print(a.playState); print(a.runtimeType); print(a.effect.runtimeType);
  print('END');
}
