// Regression coverage: a list field (non-final, only fresh literals / null
// written) of a class that another class implements with a getter returning
// a const list, and that a `noSuchMethod` class implements; reads through
// the declaring class's static type, from another function and from `this`.

class A {
  List<int> items = [];
  List<int>? maybe;
  void addSelf(int x) => items.add(x);
  int lenSelf() => items.length;
}

class B implements A {
  @override
  List<int> get items => const [1, 2];
  @override
  set items(List<int> v) {}
  @override
  List<int>? get maybe => const [3];
  @override
  set maybe(List<int>? v) {}
  @override
  void addSelf(int x) => items.add(x);
  @override
  int lenSelf() => items.length;
}

class N implements A {
  @override
  dynamic noSuchMethod(Invocation i) {
    if (i.isGetter) return const <int>[9];
    return null;
  }
}

String attempt(Object? Function() f) {
  try {
    return 'ok ${f()}';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on Error {
    return 'Error';
  }
}

String addVia(A a, int x) => attempt(() => a.items.add(x));
String lenVia(A a) => attempt(() => a.items.length);
String maybeVia(A a) {
  final m = a.maybe;
  if (m == null) return 'null';
  return attempt(() {
    m.add(1);
    return m.length;
  });
}

void main() {
  final all = <A>[A(), B(), N()];
  for (final a in all) {
    print([addVia(a, 5), lenVia(a), maybeVia(a), attempt(() => a.addSelf(1))]);
  }
  final a = A()..maybe = [];
  print([maybeVia(a), a.lenSelf()]);
}
