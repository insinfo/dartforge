// The member that answers through an interface of the SDK is the one that wins in
// the chain of superclasses and mixins, whoever brings the interface.
import 'dart:collection';

Iterator<String> one(String s) => [s].iterator;

class Root {
  Iterator<String> get iterator => one('Root');
}

mixin Plain {
  Iterator<String> get iterator => one('Plain');
}
mixin Later {
  Iterator<String> get iterator => one('Later');
}
mixin Exposed on Object implements Iterable<String> {
  @override
  Iterator<String> get iterator => one('Exposed');
}
mixin AbstractOne {
  Iterator<String> get iterator;
}
mixin OnRoot on Root {
  Iterator<String> get iterator => one('OnRoot over ${text(super.iterator)}');
}
mixin class WithPlain = Object with Plain;

String text(Iterator<String> i) => i.moveNext() ? i.current : '';

class A extends Root with Plain, IterableMixin<String> {}
class B extends Root with Plain, Later, IterableMixin<String> {}
class C extends Root with IterableMixin<String>, Exposed, Later {}
class D extends Root with IterableMixin<String>, Later, Exposed {}
class E extends A with AbstractOne {}
class F extends Root with AbstractOne, IterableMixin<String> {}
class G extends Root with OnRoot, IterableMixin<String> {}
class H extends Object with WithPlain, IterableMixin<String> {}
class I extends A {
  @override
  Iterator<String> get iterator => one('I over ${text(super.iterator)}');
}
class J extends I with Later {}

abstract class K extends Root implements Iterable<String> {}
class L extends K with IterableMixin<String> {}

abstract class Fields<T> {
  abstract T length;
  T get first;
}
class Stored<T> {
  Stored(this.length, this.first);
  T length;
  final T first;
}
class M extends Stored<int> with ListMixin<int> implements Fields<int> {
  M() : super(2, 7);
  int operator [](int i) => 10 + i;
  void operator []=(int i, int v) {}
}

class Number<T extends num> {
  Number(this.value);
  final T value;
  int compareTo(Number<T> other) => value.compareTo(other.value);
}
class Ordered<S extends num> extends Number<S> implements Comparable<Number<S>> {
  Ordered(super.value);
}
enum Size with Sized implements Comparable<Size> { small, large }
mixin Sized {
  int get index;
  int compareTo(Size other) => index - other.index;
}

void main() {
  final all = <Iterable<String>>[A(), B(), C(), D(), E(), F(), G(), H(), I(), J(), L()];
  for (final i in all) {
    print([i.first, i.map((e) => e.length).single, [...i], (i as dynamic).toList()]);
  }
  final List<int> m = M();
  m.length = 1;
  print([m.length, m.first, m, m.indexOf(10)]);
  final list = [Ordered(2.5), Ordered(1.5)]..sort((a, b) => Comparable.compare(a, b));
  print([for (final o in list) o.value]);
  dynamic c = Ordered<int>(1);
  print(c.compareTo(Ordered<int>(3)));
  try {
    print(c.compareTo('x'));
  } on TypeError {
    print('TypeError');
  }
  print(([Size.large, Size.small]..sort()).map((s) => s.name).toList());
}
