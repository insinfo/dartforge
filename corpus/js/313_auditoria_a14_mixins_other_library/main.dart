// Attacks `single_target` with members that reach a subtype of C from
// ANOTHER library through: a mixin class used as a superclass (not mixed in
// anywhere), a mixin applied to a class that implements C, an unrelated
// superclass (the hole of a01, across libraries), a noSuchMethod inherited
// from a superclass, and a mixin `on C` reading C's accessors.

import 'a14_lib.dart';

final List<String> log = <String>[];

mixin class MC {
  int get x => 11;
  int get flags => 12;
  set flags(int f) => log.add('MC.flags=$f');
  void hook() => log.add('MC.hook');
  int get v => 13;
  Data get d => Data();
}

class ViaMixinClass extends MC implements C {}

mixin M {
  int get x => 21;
  int get flags => 22;
  set flags(int f) => log.add('M.flags=$f');
  void hook() => log.add('M.hook');
  int get v => 23;
  Data get d => Data();
}

class ViaMixin with M implements C {}

class Unrelated {
  int get x => 31;
  int get flags => 32;
  set flags(int f) => log.add('Unrelated.flags=$f');
  void hook() => log.add('Unrelated.hook');
  int get v => 33;
  Data get d => Data();
}

class ViaSuper extends Unrelated implements C {}

class NsmBase {
  @override
  dynamic noSuchMethod(Invocation i) {
    log.add('nsm ${i.isGetter ? 'get' : i.isSetter ? 'set' : 'call'}');
    return 41;
  }
}

class ViaNsm extends NsmBase implements C {}

class WithOn extends C with OnC {
  WithOn() : super(5);
}

void main() {
  final cs = <C>[C(1), ViaMixinClass(), ViaMixin(), ViaSuper(), ViaNsm(), WithOn()];
  for (final c in cs) {
    print(use(c));
  }
  print(WithOn().fromMixin());
  print(MC().x); // keep MC instantiable as a class too
  print(log.join(','));
}
