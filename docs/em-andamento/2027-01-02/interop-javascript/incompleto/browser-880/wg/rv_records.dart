// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  final c = Completer<void>(); MutationObserver((rs, o) { final dynamic r = rs.first; print(r.type); print(r.addedNodes.length); print(rs.first.runtimeType); c.complete(); }).observe(document.body!, childList: true); document.body!.append(SpanElement()); await c.future;
  print('END');
}
