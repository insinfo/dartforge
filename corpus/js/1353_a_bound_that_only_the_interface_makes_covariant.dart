// vm-wrong: the method that the class has over the inherited one checks the type arguments against the bounds, which the interface makes covariant ("Covariant Parameters", and `isCovariantByClass` of a type parameter in the front end). The VM 3.6.2 does not check them, and `bound<String>` runs with a type argument that is no `num`; the VM 3.14.5 and dart2js throw.
// ddc-wrong: a method of a mixin does not check its type arguments against the bound that the interface makes covariant (UP267).
// sdk-3.14: vm-right
// sdk-3.14: ddc-wrong: a method of a mixin does not check its type arguments against the bound that the interface makes covariant (UP267).
// A class inherits a generic method, and the bound of its type parameter uses the type
// parameter of an interface of the class: a call through the interface may give a type
// argument that the method does not take. JS384.

class Simple {
  String bound<S extends num>(S a) => 'bound $S $a';
  String free<S extends num>(Object? a) => 'free $S $a';
  String two<R, S extends List<num>>([R? a, S? b]) => 'two $R $S $a $b';
}

abstract class Bounds<T> {
  String bound<S extends T>(S a);
  String free<S extends T>(Object? a);
  String two<R, S extends List<T>>([R? a, S? b]);
}

class Inherits extends Simple implements Bounds<num> {}

class Below extends Inherits {}

class Generic<T extends num> extends Simple implements Bounds<num> {}

mixin Mixed {
  String bound<S extends num>(S a) => 'mixed $S $a';
  String free<S extends num>(Object? a) => 'mixed free $S $a';
  String two<R, S extends List<num>>([R? a, S? b]) => 'mixed two $R $S $a $b';
}

class Applied = Object with Mixed implements Bounds<num>;

class AppliedOver extends Inherits with Mixed {}

// A bound that a wider interface makes narrower is safe, and gives no other method.
class Takes {
  String takes<S extends void Function(num)>() => 'takes';
  String gives<S extends num>() => 'gives';
}

abstract class Functions<T> {
  String takes<S extends void Function(T)>();
  String gives<S extends T>();
}

class InheritsTakes extends Takes implements Functions<num> {
  bool get sameTakes => super.takes == takes;
  bool get sameGives => super.gives == gives;
}

void attempt(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final Bounds<Object?> b in [
    Inherits(),
    Below(),
    Generic<int>(),
    Applied(),
    AppliedOver(),
  ]) {
    attempt(() => b.bound<String>('x'));
    attempt(() => b.bound<int>(1));
    attempt(() => b.free<String>('x'));
    attempt(() => b.free<int>('x'));
    attempt(() => b.free('x'));
    attempt(() => b.two<String, List<String>>());
    attempt(() => b.two<String, List<int>>('x', [1]));
    attempt(() => (b as dynamic).free<String>('x'));
    attempt(() => (b as dynamic).free<int>('x'));
  }
  final functions = InheritsTakes();
  print([functions.sameTakes, functions.sameGives]);
  attempt(() => (functions as dynamic).takes<void Function(Object?)>());
  attempt(() => (functions as dynamic).takes<void Function(int)>());
}
