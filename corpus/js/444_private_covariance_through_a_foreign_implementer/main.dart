// A class of another library implements the class of a private member: the
// member has no implementation there, and the forwarder that throws
// `NoSuchMethodError` checks a covariant parameter first (JS15).
import 'lib.dart';

class WithNsm<T> implements A<T> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class Plain<T> implements A<T> {}

class Narrow extends WithNsm<int> {}

class Inherits extends A<int> implements WithNsm<int> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

void main() {
  writes('nsm wrong', WithNsm<int>(), 's');
  writes('nsm right', WithNsm<int>(), 1);
  writes('plain wrong', Plain<int>(), 's');
  writes('narrow wrong', Narrow(), 's');
  writes('inherits', Inherits(), 1);
  dynamicWrites(WithNsm<int>());
  dynamicWrites(Plain<int>());
  lateFinal(WithNsm<int>());
}
