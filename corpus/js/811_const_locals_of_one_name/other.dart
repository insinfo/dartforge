import 'shapes.dart';

int _hidden<T>(T value) => 100;

IntFunction pick() {
  const c = _hidden;
  IntFunction f = c;
  return f;
}

IntFunction pickSame() {
  const c = plain;
  return c;
}

Maker<int> maker() {
  const c = Box.second;
  return c;
}
