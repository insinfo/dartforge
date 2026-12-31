// Who forwards a private member that is missing: a concrete class of this library.
class Forward {
  dynamic noSuchMethod(Invocation i) => 11;
}

mixin Missing {
  int get _m;
  set _m(int v);
  int _f(int a);
  int get m => _m;
  void put(int v) {
    _m = v;
  }

  int call_() => _f(1);
}

abstract class Interface {
  int get _m;
  int get m;
}

abstract class AbstractForward {
  int get _m;
  int get m => _m;
  dynamic noSuchMethod(Invocation i) => 12;
}

class ConcreteForward extends AbstractForward {}

class ConcreteOnly implements Interface {
  int get m => _m;
  dynamic noSuchMethod(Invocation i) => 13;
}

mixin class MixinClass implements Interface {
  int get m => _m;
  dynamic noSuchMethod(Invocation i) => 14;
}

mixin MixinForward implements Interface {
  int get m => _m;
  dynamic noSuchMethod(Invocation i) => 15;
}

class Both extends Forward with Missing {}

abstract class AbstractAgain extends ConcreteForward {
  int get _m;
}

abstract class Second {
  int get _m;
}

int readSecond(Second i) => i._m;
