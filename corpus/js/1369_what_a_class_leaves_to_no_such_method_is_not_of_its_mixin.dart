// A `mixin class` with `noSuchMethod` does not implement the members that it passes on to
// it: a class that applies it has those of its superclass, whose types may be wider, or
// its own for `noSuchMethod`, which `super` reaches from a class below. FE161.
// ddc-wrong: dartdevc copies the methods for `noSuchMethod` with the mixin (UP239)

class Put {
  String put(int x) => 'Put $x';
  String named({int? x}) => 'Put $x';
  Object get read => 'Put';
  set write(int x) => print('Put $x');
}

mixin class Over implements Put {
  Object? noSuchMethod(Invocation i) {
    if (i.isSetter) {
      print('nothing ${i.positionalArguments}');
      return null;
    }
    return 'nothing ${i.positionalArguments} ${i.namedArguments.length}';
  }
}

class Wide extends Put {
  String put(num x, [int? y]) => 'Wide $x $y';
  String named({num? x, int? y}) => 'Wide $x $y';
  String get read => 'Wide';
  set write(num x) => print('Wide $x');
}

mixin class Silent implements Put {
  Object? noSuchMethod(Invocation i) => 'silent';
}

class W extends Wide with Silent {
  String above() {
    super.write = 1.5;
    return '${super.put(2.5, 3)}, ${super.named(y: 4)}, ${super.read.length}';
  }
}

mixin Calls on Over {
  String above() {
    super.write = 9;
    final f = super.put;
    return '${super.put(1)}, ${super.named(x: 2)}, ${super.read}, ${f(3)}';
  }
}

class J = Object with Over;

class K extends Object with Over {}

class L extends J {
  String put(int x) => 'L ${super.put(x)} ${super.named()}';
}

class M extends J with Calls {}

class N extends K with Calls {}

abstract class O extends Object with Over {}

class P extends O {}

class Q extends P {
  String put(int x) => 'Q ${super.put(x)}';
}

class R extends Over with Calls {}

class Position {
  int get index => 7;
  int at([int step = 5]) => step;
}

mixin class Placed implements Position {
  Object? noSuchMethod(Invocation i) => i.positionalArguments.first;
}

enum E with Placed { a, b }

class S = Object with Placed;

class T extends S {
  int at([int step = 6]) => super.at() + super.at(step);
}

void main() {
  final W w = W();
  print(w.above());
  final Wide wide = w;
  print([wide.put(1.5), wide.named(x: 2.5, y: 1), wide.read.length]);
  wide.write = 3.5;
  final Object f = w.put;
  print([f is String Function(num), f is String Function(int, [int?])]);
  final dynamic any = w;
  print(any.put(4.5));
  print([L().put(5), Q().put(6), P().put(7)]);
  print(M().above());
  print(N().above());
  print(R().above());
  print([E.b.index, E.b.at(3), E.b.at(), T().at(), T().at(1)]);
}
