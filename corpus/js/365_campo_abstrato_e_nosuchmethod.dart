// An abstract field (`abstract Object? x;`) declares only an abstract getter
// and setter: in a concrete class with `noSuchMethod`, both forward to it,
// and reading it gives `noSuchMethod`'s result, not storage. An abstract
// redeclaration of an inherited concrete field is implemented by the
// superclass's storage instead (no forwarder).
// Abstract fields implemented by noSuchMethod forwarders.
abstract class A {
  abstract Object? x;
  abstract final Object? ro;
}

class B extends A {
  @override
  dynamic noSuchMethod(Invocation i) {
    if (i.isGetter) return 'nsm-${i.memberName == #x ? 'x' : 'ro'}';
    return null;
  }
}

// A concrete class with its own abstract field and noSuchMethod.
class S {
  abstract Object? f;
  @override
  dynamic noSuchMethod(Invocation i) => i.isGetter ? 42 : null;
}

void main() {
  more();
  final b = B();
  b.x = 1;
  print('b.x is String: ${b.x is String}');
  print('b.x is int: ${b.x is int}');
  print('b.x: ${b.x}');
  print('b.ro is String: ${b.ro is String}');
  A a = b;
  print('a.x is String: ${a.x is String}');
  final s = S();
  print('s.f is int: ${s.f is int}');
  s.f = 'w';
  print('s.f is String: ${s.f is String}');
  try {
    print('s.f!: ${s.f!}');
  } catch (e) {
    print('threw');
  }
}

// An abstract redeclaration of an inherited concrete field: the storage of the
// superclass implements it, not `noSuchMethod`.
class Store {
  Object value = 'stored';
}

class View extends Store {
  @override
  abstract Object value;
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

void more() {
  final v = View();
  print('view ${v.value}');
  v.value = 3;
  print('view ${v.value}');
}
