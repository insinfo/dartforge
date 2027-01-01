// `document.fonts` is a `FontFaceSet`, and no other `EventTarget` is one.
// ignore_for_file: deprecated_member_use
import 'dart:html';
import 'dart:js_interop';

@JS()
external JSAny? make(String kind);

void main() {
  for (final kind in ['fonts', 'target', 'speech']) {
    final Object? object = make(kind);
    print('$kind ${object is FontFaceSet} ${object is SpeechSynthesis} ${object is EventTarget}');
  }
  print((make('fonts') as FontFaceSet).status);
  // The signatures of the class are found from the object too.
  final dynamic fonts = make('fonts');
  print(fonts.status);
  final dynamic speech = make('speech');
  print('voices ${speech.getVoices().length}');
}
