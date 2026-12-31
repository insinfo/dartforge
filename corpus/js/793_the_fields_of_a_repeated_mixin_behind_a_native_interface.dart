// ddc-wrong: dartdevc 3.6.2 and dart2js 3.6.2 keep one storage for the fields of a mixin that is twice in the chain of superclasses (UP69); the VM has one for each application.
// A mixin applied twice has its own fields in each application. An access
// through a native interface reaches those of the last one, like any other.
import 'dart:collection';

mixin Sized on Iterable<int> {
  int length = 0;
  int grow() => ++length;
}

mixin Plain {
  int length = 10;
}

class A extends IterableBase<int> with Sized {
  Iterator<int> get iterator => [1, 2, 3].iterator;
  int get below => super.length;
}

class B extends A with Sized {
  int get own => super.length;
}

class C extends IterableBase<int> with Plain {
  Iterator<int> get iterator => [1].iterator;
  int get below => super.length;
}

class D extends C with Plain {}

void show(Iterable<int> values, dynamic object) {
  print([values.length, object.length]);
}

void main() {
  final b = B()
    ..grow()
    ..length += 4;
  show(b, b);
  print([b.length, b.below, b.own]);
  show(A()..grow(), A());
  final d = D()..length = 20;
  show(d, d);
  print([d.length, d.below]);
  final List<Iterable<int>> all = [b, d, [1, 2]];
  print([for (final x in all) x.length]);
}
