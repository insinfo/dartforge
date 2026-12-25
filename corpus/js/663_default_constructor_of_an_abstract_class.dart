// The default constructor of an abstract class runs its initializers in order,
// through subclasses, chains of mixin applications and other abstract classes.
int count = 0;
int next(String what) {
  print('$what ${++count}');
  return count;
}

abstract class Top {
  final a = next('Top.a');
  static int unused = next('never');
  late int lazy = next('Top.lazy');
}

abstract class Middle extends Top {
  int? nothing;
  final b = next('Middle.b');
}

mixin M {
  final m = next('M.m');
}

mixin N on Top {
  late final n = next('N.n ${a > 0}');
  final o = next('N.o');
}

class Application = Middle with M, N;
abstract class AbstractApplication = Middle with M;
class OverAbstract = AbstractApplication with N;

class Implicit extends Middle {}

class Written extends Middle {
  final c = next('Written.c');
  final int d;
  Written() : d = next('Written.d'), super() {
    next('Written body');
  }
  Written.later() : d = next('Written.later');
}

class OfApplication extends AbstractApplication {
  OfApplication() {
    next('OfApplication body');
  }
}

class WithMixins extends Middle with M, N {}

sealed class Shape {
  final sides = next('Shape.sides');
}

class Square extends Shape {}

abstract class Empty {}

abstract class EmptyToo extends Empty {
  int? field;
}

class Full extends EmptyToo {
  final int value;
  Full(this.value);
}

abstract class Throws {
  final int v = next('Throws.v') > 0 ? throw 'thrown' : 0;
}

class Fails extends Throws {}

abstract class Generic<T> {
  final list = <T>[];
  final map = <String, T>{};
  bool holds(Object? o) => o is T;
}

class Swapped<A, B> extends Generic<B> {
  A? first;
}

abstract mixin class Both {
  int both = next('Both.both');
}

class AsMixin with Both {}

class AsClass extends Both {}

class Applied = Object with Both;

void main() {
  final application = Application();
  print([application.a, application.b, application.m, application.o]);
  print([application.n, application.lazy, application.nothing]);
  print([OverAbstract().m, Implicit().b]);
  print([Written().d, Written.later().c]);
  OfApplication();
  print(WithMixins().o);
  print(Square().sides);
  print([Full(3).value, Full(4).field]);
  try {
    Fails();
  } on String catch (e) {
    print(e);
  }
  final swapped = Swapped<int, String>();
  print([swapped.list is List<String>, swapped.map is Map<String, String>]);
  print([swapped.holds('a'), swapped.holds(1), swapped.first]);
  print([AsMixin().both, AsClass().both, Applied().both]);
}
