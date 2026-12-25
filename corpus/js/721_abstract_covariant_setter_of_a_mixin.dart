// sdk-3.14: vm-wrong: the setter found by the lookup is the concrete `set sx(num)`, and the argument is checked against its actual parameter type; the VM of 3.14.5 checks the `int` of the abstract signature, only when a mixin declares it.
// An abstract `set sx(covariant int v)` narrows the interface, not the
// inherited implementation: a write reaches the concrete setter, whose
// parameter is a `num`. The same holds for a method.

class Base {
  num raw = 0;
  int get sx => raw.toInt();
  set sx(num v) => raw = v;
  String take(num v) => 'take $v';
}

mixin Narrow on Base {
  @override
  set sx(covariant int v);
  @override
  String take(covariant int v);
}

class ByMixin extends Base with Narrow {}

abstract class NarrowClass extends Base {
  @override
  set sx(covariant int v);
  @override
  String take(covariant int v);
}

class ByClass extends NarrowClass {}

void t(String label, Object? Function() f) {
  try {
    print('$label ${f()}');
  } on TypeError {
    print('$label TypeError');
  }
}

void main() {
  for (final Base b in [Base(), ByMixin(), ByClass()]) {
    final name = b is ByMixin ? 'mixin' : b is ByClass ? 'class' : 'base';
    final dynamic d = b;
    t('$name static', () => b.sx = 1.5);
    print(b.raw);
    t('$name dynamic', () => d.sx = 2.5);
    print(b.raw);
    t('$name method static', () => b.take(3.5));
    t('$name method dynamic', () => d.take(4.5));
    t('$name wrong type', () => d.sx = 'x');
  }
}
