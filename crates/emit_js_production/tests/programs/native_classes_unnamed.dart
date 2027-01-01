// Dynamic uses of native objects whose class the program does not name: the
// members are Dart code or have another name in JavaScript.
// ignore_for_file: deprecated_member_use, avoid_dynamic_calls
import 'dart:html';
import 'dart:js_interop';
import 'dart:js_util' show getProperty;

@JS()
external JSAny? make(String kind);

Future<void> main() async {
  // Any object may come from here: dart2js keeps every native class.
  print(getProperty<Object?>(window, 'nothing'));
  final dynamic response = await (make('Window') as Window).fetch('here');
  print(response.bodyUsed);
  final dynamic text = await response.text();
  print('$text ${text.length}');
  final dynamic event = make('MouseEvent');
  print('${event.type} ${event.client}');
  final dynamic context = make('CanvasRenderingContext2D');
  context.drawImageScaled(make('HTMLCanvasElement'), 0, 0, 2, 2);
  print(context.lineWidth);
}
