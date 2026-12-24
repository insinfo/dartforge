// The context that a pattern gives to a literal, with `dynamic` elements: the
// literal is a `List<dynamic>` and each element is converted to the pattern's type.
T show<T>(T x) {
  print('$T ${x.runtimeType}');
  return x;
}

void t(void Function() f) {
  try {
    f();
  } catch (e) {
    print(e is TypeError ? "TypeError" : e);
  }
}

void main() {
  dynamic dr = (1, 2);
  dynamic dl = <int>[1];
  dynamic ds = 'a';
  t(() {
    var [(int a, _), ...r] = show([dr, dr]);
    print(r.runtimeType);
  });
  t(() {
    var [(String a, _), ...r] = show([dr, dr]);
    print(r.runtimeType);
  });
  t(() {
    for (var (int a, _) in show([dr])) print(a);
  });
  t(() {
    var [(int a, _), ...r] = [dr, (3, 'x')];
    print(r.runtimeType);
  });
  t(() {
    var {'a': (int c, _)} = show({'a': dr});
    print(c);
  });
  t(() {
    for (var (List<int> a, _) in show([(dl, 1)])) print(a);
  });
  t(() {
    for (var (List<String> a, _) in show([(dl, 1)])) print(a);
  });
  t(() {
    for (var (int a, _) in show({dr})) print(a);
  });
  t(() {
    for (var (int a, _) in show([...dl, dr])) print(a);
  });
  t(() {
    for (var (int a, _) in show([if (dl.length > 0) dr])) print(a);
  });
}
