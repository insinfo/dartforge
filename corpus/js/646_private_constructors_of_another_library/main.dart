// A private constructor is of the library that declares it, also through the
// mixin application that forwards it.
import 'lib.dart';

class M2 = D with M;

class E extends M2 {
  E._(int v) : super.open(v);
  E(int v) : this._(v);
}

class F extends Own {
  F._() : super(5);
}

void main() {
  print([A.made(1).v, torn(2).v, Own(3).v, E(4).v, E._(5).v, F._().v]);
  print([E._ == E._, F._.runtimeType]);
}
