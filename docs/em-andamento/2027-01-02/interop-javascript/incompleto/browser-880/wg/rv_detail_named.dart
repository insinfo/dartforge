// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unused_import
import 'dart:html';
import 'dart:js_interop';

@JS('native.button')
external JSAny? get nativeButton;

Future<void> main() async {
  final Event e = await document.querySelector('#d')!.on['own'].first; final dynamic v = e;
  print('${v.detail.size}');
  print(Blob(['a']).size);
  print('END');
}
