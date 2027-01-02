// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  window.performance.mark('m'); final Object e = window.performance.getEntriesByType('mark').first; print(e == e); print(e.hashCode == e.hashCode); print({e}.length);
  print('END');
}
