// diverge-ddc: `dart:js_interop` only exists on the web; the VM does not even compile the program.
// The `external operator []` of an interop type may run a getter: it is read once, and
// before what comes after it.
import 'dart:js_interop';

extension type Counter._(JSObject _) implements JSObject {
  external int operator [](int i);
}

extension type Plain._(JSObject _) implements JSObject {
  external int? operator [](int i);
}

// The element of the list is a getter too, and the index the `this` of an extension.
extension on int {
  void element(Counter c) {
    final list = <JSNumber?>[null];
    _setter().callAsFunction(null, list.toJS);
    print(list[c[this]] == null);
  }
}

JSFunction _setter() => _eval(
    '(a => { let n = 0; Object.defineProperty(a, 0, { get() { return n++ ? 42 : null; } }); })') as JSFunction;

@JS('eval')
external JSObject _eval(String code);

Counter counter() => Counter._(_eval(
    '(() => { let n = 0; return { get 0() { return n++; }, get 1() { throw new Error("read"); } }; })()'));

void tried(Object? Function() body) {
  try {
    print(body());
  } catch (e) {
    print('$e'.contains('read') ? 'read' : 'other');
  }
}

void writes(Counter c) {
  const list = <int>[1];
  try {
    list[0] = c[1];
  } catch (e) {
    print('$e'.contains('read') ? 'read' : 'other');
  }
}

void main() {
  final c = counter();
  final values = <int?>[null, 42, null, 43];
  print(values[c[0]]);
  print(c[0]);
  final list = [10, 20, 30, 40, 50, 60];
  list[c[0]] = 7;
  list[c[0]] += 1;
  list[4] = c[0];
  print([list, c[0]]);
  const fixed = <int>[1];
  tried(() {
    fixed[0] = c[1];
    return 'written';
  });
  writes(c);
  tried(() => values[c[1]]);
  tried(() => [values[9 - 9 + c[0] - c[0] + 1], c[0]]);
  final p = Plain._(_eval('({0: 5})'));
  print([p[0], p[1], values[p[1] ?? 1]]);
  0.element(counter());
}
