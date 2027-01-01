// sdk-wrong: UP77, language specification, "The Method noSuchMethod" (forced by privacy) and "Fully Implementing an Interface", which asks only for the members accessible to the library of the class: a class that inherits, for a private member of another library, an implementation without the type of its interface is valid, and the member throws NoSuchMethodError. The front end of 3.6.2 refuses the class ("The implementation of '_m' in the non-abstract class 'F' does not conform to its interface"); 3.14.5 is right.
// sdk-3.14: vm-right
import 'lib.dart';

class G extends Getter implements IntGetter {}

class M extends Getter with ViaMixin {}

class Below extends G {}

class F extends Field implements IntGetter {}

class C extends Method implements IntMethod {}

class S extends Setter implements NumSetter {}

class Ok extends Fits implements IntGetter, IntMethod {}

abstract class NotYet extends Getter implements IntGetter {}

class Late extends NotYet {
  dynamic noSuchMethod(Invocation i) => 5;
}

void check(String what, Object? Function() f) {
  try {
    print('$what: ${f()}');
  } on NoSuchMethodError {
    print('$what: NoSuchMethodError');
  }
}

void main() {
  for (final Object g in [G(), M(), Below(), Late()]) {
    check('seen', () => (g as Getter).seen);
    check('interface', () => readGetter(g as IntGetter) + 1);
  }
  check('the class itself', () => Getter().seen);
  final f = F();
  check('field, own', () => f.seen);
  check('field, interface', () => readField(f) + 1);
  check('field, write', () {
    f.put(2.5);
    return 'written';
  });
  check('the field class itself', () => (Field()..put(3.5)).seen);
  check('method, own', () => C().call_());
  check('method, interface', () => callMethod(C()) + 1);
  check('method, tear-off', () => tearMethod(C())(1));
  check('the method class itself', () => Method().call_());
  final s = S();
  check('setter, own', () {
    s.put(4);
    return s.last;
  });
  check('setter, interface', () {
    writeSetter(s, 4.5);
    return s.last;
  });
  check('setter, getter beside it', () => s.seen);
  check('the setter class itself', () => (Setter()..put(6)).seen);
  check('fits, getter', () => readGetter(Ok()) + 1);
  check('fits, method', () => callMethod(Ok()) + 1);
}
