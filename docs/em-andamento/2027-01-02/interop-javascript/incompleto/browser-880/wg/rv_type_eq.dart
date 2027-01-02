// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  final Object a = document.createElement('p'), b = document.createElement('a'); print(a.runtimeType == b.runtimeType); print(a.runtimeType == ParagraphElement); print(b.runtimeType == AnchorElement);
  print('END');
}
