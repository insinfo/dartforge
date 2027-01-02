// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import
import 'dart:async';
import 'dart:html';
import 'dart:js_util';

Future<void> main() async {
  final s = StyleElement(); document.head!.append(s); final dynamic x = s.sheet!; print(x.cssRules.length); print(x.ownerRule == null);
  print('END');
}
