// Deferred library of a13: overrides of Base's accessors.

import 'a13_base.dart';

class Late extends Base {
  Late() : super(1);
  @override
  int get x => 1000;
  @override
  set w(int a) => log.add('Late.w=$a');
  @override
  void hook() => log.add('Late.hook');
  @override
  int get lazy => -1;
}

class Impl implements Base {
  @override
  int get v => 2;
  @override
  int get x => 2000;
  @override
  int get w => 5;
  @override
  set w(int a) => log.add('Impl.w=$a');
  @override
  void hook() => log.add('Impl.hook');
  @override
  int get lazy => -2;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

Base makeLate() => Late();
Base makeImpl() => Impl();
