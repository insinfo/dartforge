// ddc-wrong: dartdevc 3.6.2 and 3.14.5 do not check what the method of a mixin takes where the superclass has the parameter `covariant` (UP222), and in 3.6.2 `super.add` of a list jumps over the `add` of a mixin (UP228); the VM and dart2js are right.
// The keyword `covariant` of any supertype counts for the implementation that a class
// inherits, and not only that of the member that the interface keeps. FE142.

import 'dart:collection';

class Taker {
  void take(int x) => print('Taker $x');
  int operator +(int x) => x;
}

abstract class Wide {
  void take(Object? x);
  int operator +(Object? x);
}

abstract class Covariant {
  void take(covariant Object? x);
  int operator +(covariant Object? x);
}

// The interface that has both keeps the member of the first one.
abstract class Both implements Wide, Covariant {}

abstract class Swapped implements Covariant, Wide {}

class ByBoth extends Taker implements Both {}

class BySwapped extends Taker implements Swapped {}

class Listed extends Taker implements Wide, Covariant {}

abstract class Above extends Taker implements Covariant {}

class Under extends Above implements Wide {}

// The keyword is in the superclass of the mixin that has the member.
class Base implements Wide {
  @override
  void take(covariant Object? x) => print('Base $x');
  @override
  int operator +(covariant Object? x) => 0;
}

mixin Takes {
  void take(int x) => print('Takes $x');
  int operator +(int x) => x + 1;
}

mixin OnWide on Wide {}

class Mixed extends Base with Takes, OnWide {}

class Last extends Base with OnWide, Takes {}

// A member of the SDK, whose parameter has the type `E`.
class Numbers extends ListBase<Object?> {
  final List<Object?> all = [];
  @override
  int get length => all.length;
  @override
  set length(int n) => all.length = n;
  @override
  Object? operator [](int i) => all[i];
  @override
  void operator []=(int i, Object? v) => all[i] = v;
  @override
  void add(covariant Object? v) => all.add(v);
}

mixin Ints {
  void add(int v) => print('Ints $v');
}

mixin Lists on ListBase<Object?> {
  void lists(Object? x) {
    attempt('super', () => super.add(x));
    attempt('add', () => add(x));
  }
}

class NumbersOfMixin extends Numbers with Ints, Lists {}

void attempt(String name, void Function() body) {
  try {
    body();
  } on TypeError {
    print('$name rejected');
  }
}

void main() {
  for (final Wide w in <Wide>[
    ByBoth(),
    BySwapped(),
    Listed(),
    Under(),
    Mixed(),
    Last(),
  ]) {
    w.take(1);
    print(w + 2);
    attempt('take', () => w.take('text'));
    attempt('+', () => print(w + 'text'));
  }
  NumbersOfMixin()
    ..lists(1)
    ..lists('text');
}
