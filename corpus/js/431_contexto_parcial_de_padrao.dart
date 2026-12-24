// The context that a pattern gives to a literal with `dynamic` elements is
// only partly known: the literal is a `List<dynamic>`, not an error.
T show<T>(T x) {
  print(T);
  return x;
}

void main() {
  dynamic dr = (1, 2);
  var [(int a, _), ...r] = show([dr, dr]);
  print(a);
  print(r.length);
  for (var (int b, _) in show([dr])) {
    print(b);
  }
  var {'a': (int c, _)} = show({'a': dr});
  print(c);
  for (var (int d, _) in show({dr})) {
    print(d);
  }
}
