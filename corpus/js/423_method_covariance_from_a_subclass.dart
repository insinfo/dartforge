// The same for methods and operators: a subclass that brings a covariant
// parameter to a method it inherits checks the argument.
abstract class Sink<T> {
  void put(T v);
  void many(T v, [T? w]);
  void named({required T v});
  void operator []=(int i, T v);
  bool operator <(T v);
  R visit<R>(T v, R Function(T) f);
}

abstract class Narrows {
  void put(covariant num v);
}

class Impl {
  final List<num> held = [0, 0];
  void put(num v) => held[0] = v;
  void many(num v, [num? w]) => held[0] = v + (w ?? 0);
  void named({required num v}) => held[1] = v;
  void operator []=(int i, num v) => held[i] = v;
  bool operator <(num v) => held[0] < v;
  R visit<R>(num v, R Function(num) f) => f(v);
}

class Sub extends Impl implements Sink<num> {}

class Below extends Sub {}

class BelowWithSuper extends Sub {
  @override
  void put(num v) {
    print('  below');
    super.put(v);
  }
}

mixin MImpl {
  final List<num> held = [0, 0];
  void put(num v) => held[0] = v;
  void many(num v, [num? w]) => held[0] = v + (w ?? 0);
  void named({required num v}) => held[1] = v;
  void operator []=(int i, num v) => held[i] = v;
  bool operator <(num v) => held[0] < v;
  R visit<R>(num v, R Function(num) f) => f(v);
}

class FromMixin with MImpl implements Sink<num> {}

mixin Brings on Impl implements Sink<num> {}

class WithMixin extends Impl with Brings {}

class IntImpl {
  int held = 0;
  void put(int v) => held = v;
}

class Written extends IntImpl implements Narrows {}

enum E with MEnum implements Puts<num> { a }

abstract class Puts<T> {
  String put(T v);
}

mixin MEnum {
  String put(num v) => 'put $v';
}

void attempt(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

void use(String label, Sink<Object> s, List<num> held) {
  attempt('$label put', () {
    s.put('str');
    return held;
  });
  attempt('$label many', () {
    s.many(1, 'str');
    return held;
  });
  attempt('$label named', () {
    s.named(v: 'str');
    return held;
  });
  attempt('$label []=', () {
    s[1] = 'str';
    return held;
  });
  attempt('$label <', () => s < 'str');
  attempt('$label visit', () => s.visit<String>('str', (v) => 'visited $v'));
  attempt('$label ok', () {
    s.put(1);
    s.many(1, 2);
    s.named(v: 4);
    s[0] = 5;
    return '$held ${s < 6} ${s.visit<String>(1, (v) => 'visited $v')}';
  });
  attempt('$label dynamic', () {
    (s as dynamic).put('str');
    return held;
  });
  attempt('$label tear-off', () {
    final void Function(Object) f = s.put;
    f('str');
    return held;
  });
}

void main() {
  final sub = Sub();
  use('sub', sub, sub.held);
  final below = Below();
  use('below', below, below.held);
  final withSuper = BelowWithSuper();
  use('below with super', withSuper, withSuper.held);
  final fromMixin = FromMixin();
  use('from mixin', fromMixin, fromMixin.held);
  final withMixin = WithMixin();
  use('with mixin', withMixin, withMixin.held);
  attempt('written', () {
    final Narrows n = Written();
    n.put(1.5);
    return (n as Written).held;
  });
  attempt('enum', () {
    final Puts<Object> p = E.a;
    return p.put('str');
  });
  attempt('enum ok', () {
    final Puts<Object> p = E.a;
    return p.put(1);
  });
  print((Impl()..put(3)).held);
}
