// The type arguments inferred for a mixin: from the superclass, in a chain, and those that
// no constraint mentions.
class A<T> {}
class P<T, U> {}
mixin M<T> on A<T> { Type get t => T; }
mixin ME<T extends Object?> on A<T> { Type get t => T; }
mixin MO<T extends Object> on A<T> { Type get t => T; }
mixin MU<T, U> on A<T> { Type get t => T; Type get u => U; }
mixin MB<T, U extends List<T>> on A<T> { Type get t => T; Type get u => U; }
mixin ML<T> on A<List<T>> { Type get t => T; }
mixin MP<T, U> on P<T, U> { Type get t => T; Type get u => U; }
class A1 extends A<Object?> with M {}
class A3 extends A<Object?> with ME {}
class A4 extends A<Object> with ME {}
class A5 extends A<Object> with MO {}
class A6 extends A<Object?> with MU {}
class A7 extends A<int> with MB {}
class A8 extends A<Object?> with MB {}
class A9 extends A<List<Object?>> with ML {}
class A11<K> extends P<K, Object?> with MP {}
class A12<K, V> extends P<V, K> with MP {}
class A13 extends A<FutureOrInt> with M {}
class A15 extends A<Object?> with M<Object?> {}
class A16 extends A<List<Object?>> with M {}
class A17<K extends List<K>> extends P<K, List<K>> with MP {}
typedef FutureOrInt = (Object?, {Object a});
void main() {
  print([A1().t, A3().t, A4().t, A5().t]);
  print([A6().t, A6().u, A7().t, A7().u, A8().t, A8().u]);
  print([A9().t, A11<int>().t, A11<int>().u, A12<int, String>().t, A12<int, String>().u]);
  print([A13().t, A15().t, A16().t]);
  print([A11<Object?>().t, A12<Object?, dynamic>().u, A17<Never>().u]);
}
