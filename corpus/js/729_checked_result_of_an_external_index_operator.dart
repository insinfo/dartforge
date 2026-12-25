// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// What an external `operator []` reads is checked against its type; -O3 and -O4
// drop the check, as dart2js does.
import 'dart:js_interop';

extension type Cells<T extends JSAny?>._(JSObject _) implements JSObject {
  external T operator [](int i);
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on TypeError {
    return 'TypeError';
  }
}

void main() {
  final cells = [1.toJS].toJS as Cells<JSNumber>;
  print(attempt(() => cells[0].toDartInt));
  print(attempt(() => cells[99]));
  print(attempt(() => (cells as Cells<JSNumber?>)[99]));
}
