// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  document.body!.addEventListener('own', (e) { final dynamic t = e.composedPath().first; print(t.tagName); print(t.children.length > 0); }); document.body!.dispatchEvent(Event('own'));
  print('END');
}
