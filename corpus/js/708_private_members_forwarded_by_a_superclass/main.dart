// A class of another library cannot forward a private member to its own
// `noSuchMethod`: the member throws, unless a concrete superclass of the
// member's library has the name in its interface and forwards it already. A
// mixin and an abstract class do not. The forwarder calls the `noSuchMethod`
// that the class has.
import 'lib.dart';

class A extends Forward with Missing {}

class B extends AbstractForward {}

class C extends ConcreteForward {}

class D extends ConcreteOnly {}

class E extends Object with MixinClass {}

class F extends Object with MixinForward {}

class G extends Both {}

class H extends AbstractAgain {}

class I with Missing {
  dynamic noSuchMethod(Invocation i) => 21;
}

class J extends ConcreteForward with Missing {}

class K extends ConcreteForward implements Second {}

class L extends C implements Second {
  dynamic noSuchMethod(Invocation i) => 22;
}

class M extends MixinClass {}

class N extends M with Missing {}

void check(String what, Object? Function() f) {
  try {
    print('$what ${f()}');
  } on NoSuchMethodError {
    print('$what NoSuchMethodError');
  }
}

void main() {
  check('A', () => A().m);
  check('B', () => B().m);
  check('C', () => C().m);
  check('D', () => D().m);
  check('E', () => E().m);
  check('F', () => F().m);
  check('G', () => G().m);
  check('H', () => H().m);
  check('I', () => I().m);
  for (final (name, x) in [('A', A()), ('G', G()), ('I', I()), ('J', J()), ('N', N())]) {
    final missing = x as Missing;
    check('$name getter', () => missing.m);
    check('$name setter', () {
      missing.put(1);
      return 'written';
    });
    check('$name method', () => missing.call_());
  }
  for (final Second x in [K(), L()]) {
    check('second', () => readSecond(x));
    check('second, own', () => (x as ConcreteForward).m);
  }
  check('M', () => M().m);
}
