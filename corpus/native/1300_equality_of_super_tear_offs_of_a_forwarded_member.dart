// `super.m` and `m` of a member that the superclass passes to `noSuchMethod`: the same
// function while no class has another one. N340.

class Base {
  String none([String? x]);
  String bounded<T extends num>([T? x]);

  @override
  dynamic noSuchMethod(Invocation i) => '${i.typeArguments} ${i.positionalArguments}';
}

class Same extends Base {
  void test() {
    print(super.none == none);
    print(super.none == super.none);
    print(super.none == super.bounded);
    final inherited = super.none;
    final own = none;
    print(inherited == own);
    print(inherited.hashCode == own.hashCode);
    print(super.bounded<int> == bounded<int>);
    print([inherited('a'), own(), super.bounded<int>(1)]);
  }
}

class Another {
  String none([String? x]);

  @override
  dynamic noSuchMethod(Invocation i) => 'another ${i.positionalArguments}';
}

/// Its subclass declares the member with a body.
class Changed extends Another {
  @override
  String none([String? x = 'own']) => 'changed $x';

  void test() {
    print(super.none == none);
    print(super.none == super.none);
    print([super.none(), none()]);
  }
}

void main() {
  Same().test();
  Changed().test();
}
