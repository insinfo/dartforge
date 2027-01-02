// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unused_import
import 'dart:html';
import 'dart:js_interop';

@JS('native.button')
external JSAny? get nativeButton;

Future<void> main() async {
  final Object? x = nativeButton;
  print(x.runtimeType);
  print((x as ButtonElement).disabled);
  print('END');
}
