// A class with its own `noSuchMethod` does not receive the private members of
// another library that it leaves out: the call throws. Only a concrete superclass
// of that library, with a `noSuchMethod`, forwards them.
import 'lib.dart';

class A extends Setter with FinalField {
  @override
  dynamic noSuchMethod(Invocation i) => 'A';
}

class B extends Everything {
  @override
  dynamic noSuchMethod(Invocation i) => 1;
}

class C extends Forwards {
  @override
  dynamic noSuchMethod(Invocation i) => 2;
}

class D extends AbstractForwards {}

class E extends AbstractForwards {
  @override
  dynamic noSuchMethod(Invocation i) => 3;
}

class F extends B {}

void main() {
  setter('A', A());
  everything('B', B());
  everything('C', C());
  everything('D', D());
  everything('E', E());
  everything('F', F());
  everything('Forwards', Forwards());
}
