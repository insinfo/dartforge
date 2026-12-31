X top<X>(X x) => x;

class Box<T> {
  final T value;
  Box(this.value);
}

class Two<T> {
  final T value;
  Two(this.value);
}

typedef Boxes<T> = Box<T>;
typedef TwoOfH = Two<H>;

class Holder<T> {
  final T Function(T) function;
  const Holder(this.function);
}

class Shapes {
  static X inside<X>(X x) => x;
  static const keep = inside;
}

const kept = Shapes.inside;

class A {}

class B {}

class C {}

class D {}

class E {}

class F {}

class G {}

class H {}

class I {}

class J {}

class K {}

class L {}

class M {}

class N {}
