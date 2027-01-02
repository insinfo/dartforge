// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  window.performance.mark('m'); for (final e in window.performance.getEntriesByName('m', 'mark')) { print(e.name); print(e.startTime > 0); }
  print('END');
}
