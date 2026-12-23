// ddc-wrong: dartdevc 3.6.2 ignores a getter written over the inherited field when the same class brings the covariant setter of an interface (`getter below ok` prints 4, the value of the field); the VM and dart2js -O2 call the getter and print 8.
// A subclass that brings a covariant setter of an interface to a field or a
// setter it inherits checks the value (the forwarding stub of the CFE,
// `ForwardingNode.finalize`), against the type of the implementation.
abstract class G<T> {
  T get g;
  set g(T v);
}

abstract class W {
  set g(covariant num v);
}

class LateField {
  late num g;
}

class LateFieldSub extends LateField implements G<num> {}

class PlainField {
  num g = 0;
}

class PlainFieldSub extends PlainField implements G<num> {}

class LateFinalField {
  late final num g;
}

class LateFinalFieldSub extends LateFinalField implements G<num> {}

class Accessors {
  num held = 0;
  num get g => held;
  set g(num v) {
    print('  set $v');
    held = v;
  }
}

class AccessorsSub extends Accessors implements G<num> {}

class GetterBelow extends PlainField implements G<num> {
  @override
  num get g => super.g * 2;
}

// The class that brings the covariance is above the one that is created.
class Below extends PlainFieldSub {}

class BelowWithOverride extends PlainFieldSub {
  @override
  num g = 5;
}

class BelowWithSuper extends PlainFieldSub {
  @override
  set g(num v) {
    print('  below');
    super.g = v;
  }
}

mixin M on PlainField implements G<num> {}

class WithMixin extends PlainField with M {}

mixin Holds {
  num g = 1;
}

class FromMixin with Holds implements G<num> {}

class FromMixinBelow extends FromMixin {}

class Alias = PlainField with M;

class AliasOfHolds = Object with Holds implements G<num>;

// The class declares a final field over the setter that it inherits.
class FinalBelow extends PlainField implements G<num> {
  @override
  final num g = 7;
  num get above => super.g;
}

class LateFinalBelow extends PlainField implements G<num> {
  @override
  late final num g = 8;
  num get above => super.g;
}

abstract class Interface implements G<num> {}

class Abstract extends PlainField implements Interface {}

class Generic<E> {
  Generic(this.g);
  E g;
}

class GenericSub<E> extends Generic<List<E>> implements G<List<E>> {
  GenericSub() : super([]);
}

// The covariance is of a written `covariant`.
class Written extends PlainField implements W {}

enum E with Holder implements G<num> { a, b }

mixin Holder {
  static final Map<Object, num> values = {};
  num get g => values[this] ?? 0;
  set g(num v) => values[this] = v;
}

// A setter that the class itself declares checks the value too.
class Own implements G<num> {
  num held = 0;
  @override
  num get g => held;
  @override
  set g(num v) {
    print('  own');
    held = v;
  }
}

class GenericField<T> {
  GenericField(this.g);
  T g;
}

class OwnOverField extends GenericField<num> {
  OwnOverField() : super(0);
  @override
  set g(num v) {
    print('  over field');
    super.g = v;
  }
}

class OwnNarrow implements W {
  int held = 0;
  @override
  set g(int v) {
    print('  narrow');
    held = v;
  }
}

void attempt(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

void write(String label, G<Object> g) {
  attempt('$label wrong', () {
    g.g = 'str';
    return g.g;
  });
  attempt('$label ok', () {
    g.g = 4;
    return g.g;
  });
  attempt('$label dynamic', () {
    (g as dynamic).g = 'str';
    return g.g;
  });
}

void main() {
  write('late', LateFieldSub());
  write('plain', PlainFieldSub());
  attempt('late final wrong', () {
    final G<Object> g = LateFinalFieldSub();
    g.g = 'str';
    return g.g;
  });
  attempt('late final ok', () {
    final G<Object> g = LateFinalFieldSub();
    g.g = 3;
    return g.g;
  });
  write('accessors', AccessorsSub());
  write('getter below', GetterBelow());
  write('below', Below());
  write('below with override', BelowWithOverride());
  write('below with super', BelowWithSuper());
  write('mixin', WithMixin());
  write('from mixin', FromMixin());
  write('from mixin below', FromMixinBelow());
  write('alias', Alias());
  write('alias of holds', AliasOfHolds());
  final last = FinalBelow();
  write('final below', last);
  print(last.above);
  final lazy = LateFinalBelow();
  write('late final below', lazy);
  print(lazy.above);
  write('abstract', Abstract());
  write('enum', E.a);
  print(E.b.g);

  attempt('generic wrong', () {
    final G<List<Object>> g = GenericSub<int>();
    g.g = <Object>['a'];
    return g.g;
  });
  attempt('generic ok', () {
    final G<List<Object>> g = GenericSub<int>();
    g.g = <int>[1];
    return g.g;
  });

  attempt('written wrong', () {
    final W w = Written();
    (w as dynamic).g = 'str';
    return (w as Written).g;
  });
  attempt('written ok', () {
    final W w = Written();
    w.g = 2.5;
    return (w as Written).g;
  });

  write('own', Own());
  attempt('own over a field', () {
    final GenericField<Object> f = OwnOverField();
    f.g = 'str';
    return f.g;
  });
  attempt('own narrow', () {
    final W w = OwnNarrow();
    w.g = 1.5;
    return (w as OwnNarrow).held;
  });

  // The class above the one that brings the covariance is as before.
  final plain = PlainField()..g = 3;
  plain.g += 2;
  print(plain.g);
  final PlainField seen = PlainFieldSub()..g = 3;
  seen.g += 2;
  seen.g++;
  print(seen.g);
}
