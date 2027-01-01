// Names that come from a constant: of a member of JavaScript, of a definition of the
// compiler, and the default value that a constructor takes from the one above it.
import 'dart:js_interop';

abstract final class Names {
  static const math = 'Math';
  static const pi = '$math.PI';
  static const floor = '$math.floor';
  static const key = bool.hasEnvironment(pi) ? 'set' : 'unset';
}

@JS(Names.pi)
external double get ratio;

@JS(Names.floor)
external int round(double value);

@JSExport()
class Exported {
  @JSExport(Names.key)
  int value() => 7;
}

class Base {
  const Base({this.text = Names.floor, this.size = 1 << 3});
  final String text;
  final int size;
}

class First extends Base {
  const First({super.text, super.size});
  String read() => const String.fromEnvironment(Names.key, defaultValue: 'first');
}

class Second extends Base {
  const Second({super.text, super.size});
  String read() => const String.fromEnvironment(Names.key, defaultValue: 'second');
}

class Third extends First {
  const Third({super.size});
  int number() => const int.fromEnvironment(Names.pi, defaultValue: 3);
}

void main() {
  print(ratio > 3);
  print(round(ratio));
  print((createJSInteropWrapper(Exported()) as Wrapped).unset());
  for (final Base b in [const First(), Second(size: 2), const Third()]) {
    print('${b.text} ${b.size}');
  }
  print('${const First().read()} ${Second().read()} ${const Third().number()}');
}

extension type Wrapped(JSObject _) implements JSObject {
  external int unset();
}
