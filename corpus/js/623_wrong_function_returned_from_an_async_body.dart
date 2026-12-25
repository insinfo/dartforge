// erro-de-compilacao
// A generic function returned from an `async` body is converted to the future
// value type only when some instantiation of it has that type: `X Function(X)`
// has none that is a `String Function(int)`.
X top<X>(X x) => x;

Future<String Function(int)> wrong() async => top;

void main() async {
  print((await wrong())(1));
}
