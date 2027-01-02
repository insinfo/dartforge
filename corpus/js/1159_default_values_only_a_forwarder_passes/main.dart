// prod-follows-vm: from -O1 on, dart2js runs a function that only a default value names as if its parameter were always null (UP173).
// The default values that a member answered by noSuchMethod passes on, when nothing else in the program uses them.
import 'one.dart' deferred as one;
import 'shared.dart';
import 'two.dart' deferred as two;

int top(int? x) => x == null ? 0 : 42;
int held(int? x) => x == null ? 0 : 44;
int far(int? x) => x == null ? 0 : 45;
int mixed(int? x) => x == null ? 0 : 46;
int own(int? x) => x == null ? 0 : 47;
int concrete(int? x) => x == null ? 0 : 48;
int alone() => 49;
int less(int? x) => x == null ? 0 : 51;
int more(int? x) => x == null ? 0 : 52;

class S {
  static int still(int? x) => x == null ? 0 : 43;
}

class K {
  final int Function(int?) f;
  const K(this.f);
  int go() => f(7);
}

class Only {
  const Only();
}

class Sub implements Only {
  const Sub();
}

enum Kind { first, second }

abstract class Base {
  int named({int Function(int?) call = far});
}

abstract class Api implements Base {
  int first([int Function(int?) call = top]);
  int second([int Function(int?) call = S.still]);
  int third([K k = const K(held)]);
  int fourth([int Function() call = alone]);
  Object fifth({Kind kind = Kind.second, Only? extra = const Sub()});
  List<Object> sixth([List<Only> many = const [Only(), Sub()], Map<String, Kind> m = const {'k': Kind.first}]);
}

mixin M {
  int seventh([int Function(int?) call = mixed]);
}

abstract class Less {
  num both([int Function(int?) call = less]);
}

abstract class More {
  int both([int Function(int?) call = more]);
}

/// The forwarder is made from the most specific declaration.
class Two implements Less, More {
  @override
  dynamic noSuchMethod(Invocation i) => answer(i);
}

class WithBody {
  int eighth([int Function(int?) call = concrete]) => call(null);
}

Object? answer(Invocation i) {
  // By name: dart2js gives the named arguments in alphabetical order.
  final named = i.namedArguments;
  final all = [...i.positionalArguments, for (final s in [#call, #kind, #extra]) if (named.containsKey(s)) named[s]];
  final v = all.first;
  return switch (v) {
    K k => k.go(),
    int Function(int?) f => f(7),
    int Function() f => f(),
    _ when i.memberName == #sixth => <Object>[...v as List, ...(all[1] as Map).values],
    _ => '${(v as Kind).index} ${all[1] is Sub}',
  };
}

class A implements Api {
  @override
  dynamic noSuchMethod(Invocation i) => answer(i);
}

class B extends A with M implements WithBody {
  int ninth([int Function(int?) call = own]);
}

enum E implements Api {
  e;

  @override
  dynamic noSuchMethod(Invocation i) => answer(i);
}

void main() async {
  print([top(null), S.still(null), held(null), far(null), mixed(null), own(null), less(null), more(null), WithBody().eighth()]);
  for (final Api a in [A(), B(), E.e]) {
    print([a.first(), a.second(), a.third(), a.fourth(), a.named(), a.fifth()]);
    print([for (final x in a.sixth()) x is Kind ? x.name : x is Sub ? 'Sub' : x is Only]);
  }
  final b = B();
  print([b.seventh(), b.eighth(), b.ninth()]);
  final dynamic d = b;
  print([d.first(), d.named(), d.seventh(), d.ninth(), d.first(held)]);
  print([Two().both(), (Two() as Less).both(), (Two() as dynamic).both()]);
  print(Mock.warm());
  await two.loadLibrary();
  print(two.ask());
  await one.loadLibrary();
  print(one.ask());
}
