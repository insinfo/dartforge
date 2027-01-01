// The DOM of the page itself: a request, a canvas with bytes and a timer.
import 'dart:async';
import 'dart:convert';
import 'dart:html';

Future<void> main() async {
  final canvas = CanvasElement(width: 64, height: 64);
  document.body!.append(canvas);
  final image = canvas.context2D.createImageData(64, 64);
  for (var i = 0; i < image.data.length; i++) image.data[i] = i & 255;
  canvas.context2D.putImageData(image, 0, 0);
  try {
    final rows = jsonDecode(await HttpRequest.getString('rows.json')) as List;
    for (final row in rows) document.body!.append(DivElement()..text = '$row');
  } catch (e) {
    window.console.error('$e');
  }
  Timer.periodic(const Duration(seconds: 1), (t) => document.title = '${t.tick}');
}
