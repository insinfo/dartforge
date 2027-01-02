// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  void show<T>(T x) => print('$T ${x.runtimeType}'); show(document.body!.firstChild!); show<Object>(document.createElement('p')); show<Object>(window.location); show<Object>(window.navigator);
  print('END');
}
