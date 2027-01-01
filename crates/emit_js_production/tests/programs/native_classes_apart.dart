// Objects of classes that the program does not name, whose interface is not
// below the one of their Dart superclass: only their own class answers.
// ignore_for_file: deprecated_member_use
import 'dart:html';
import 'dart:js_interop';
import 'dart:js_util' show getProperty;

@JS()
external JSAny? make(String kind);

Future<void> main() async {
  // Any object may come from here: dart2js keeps every native class.
  print(getProperty<Object?>(window, 'nothing'));
  for (final kind in ['Response', 'Request', 'MouseEvent']) {
    final Object? object = make(kind);
    print('$kind ${object is Body}');
  }
  final body = make('Response') as Body;
  print('${body.bodyUsed} ${await body.text() == ''} ${body.bodyUsed}');
  final effect = (make('Animation') as Animation).effect;
  print('${effect is AnimationEffectReadOnly} ${effect!.getComputedTiming()}');
}
