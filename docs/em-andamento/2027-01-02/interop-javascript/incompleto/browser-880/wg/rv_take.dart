// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  final o = MutationObserver((rs, o) {}); o.observe(document.body!, childList: true); document.body!.append(SpanElement()); final dynamic r = o.takeRecords().first; print(r.type); print(r.runtimeType);
  print('END');
}
