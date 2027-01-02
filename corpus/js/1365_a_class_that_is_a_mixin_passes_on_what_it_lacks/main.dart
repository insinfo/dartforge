// A `mixin class` with `noSuchMethod` has methods that pass the calls of its interface on
// to it. They are of the class, and not of the mixin: where the mixin is applied, a member
// that it does not implement is that of the superclass. JS389.
// prod-follows-vm: dart2js copies the methods for `noSuchMethod` to the class that applies
// the mixin where it writes them for the class itself (UP239)
// ddc-wrong: dartdevc copies them always (UP239)
import 'dart:collection';

import 'hidden.dart';

class Put<T> {
  String put(T x) => 'Put $x';
  String named({int? x}) => 'Put $x';
  S pick<S>(S a) => a;
  String get read => 'Put';
  String both = 'field';
  String get half => 'Put.half';
  set half(String x) => print('Put.half=$x');
  set write(int x) => print('Put $x');
  String operator +(int x) => 'Put $x';
}

abstract class Other {
  String other(int x);
}

mixin class Over<T> implements Put<T>, Other {
  String put(T x) => 'Over $x';
  set half(String x) => print('Over.half=$x');
  dynamic noSuchMethod(Invocation i) =>
      i.isGetter || i.isMethod ? 'nothing' : null;
}

mixin class Silent implements Put<int> {
  dynamic noSuchMethod(Invocation i) =>
      i.isGetter || i.isMethod ? 'silent' : null;
}

mixin After on Put<int> {
  String above() => '${super.named(x: 7)}, ${super.read}, ${super.half}';
}

class A extends Put<int> with Over<int> {}

class B = Put<int> with Over<int>;

class C extends Object with Over<int> {}

class D extends Over<int> {}

class E extends A with Silent {}

class F extends Put<int> with Over<int>, After {}

abstract class G extends Object with Over<int> {}

class H extends G {}

class I extends Put<int> with Silent, Over<int> {
  String get above => '${super.named()} ${super.half}';
}

mixin class Fixed implements Put<int> {
  final String both = 'Fixed.both';
  final String half = 'Fixed.half';
  dynamic noSuchMethod(Invocation i) {
    if (i.isSetter) {
      print('Fixed ${i.positionalArguments}');
      return null;
    }
    return 'fixed';
  }
}

mixin Answers {
  dynamic noSuchMethod(Invocation i) =>
      i.isGetter || i.isMethod ? 'answer' : null;
}

mixin class Nested = Object with Answers implements Put<int>;

class W extends Object with Nested {}

class X extends Put<int> with Nested {}

class J = Object with Over<int>;

class L extends J {}

abstract class N = Object with Over<int>;

class O extends N {}

class P extends Put<int> with Fixed {}

class Q extends Object with Fixed {}

class R extends Fixed {
  String get half => 'R.half';
}

class S extends Hidden with Hides {}

class T extends Object with Hides {}

class U = Object with Hides;

class V extends Near with Hides {}

mixin class Items implements ListBase<int> {
  dynamic noSuchMethod(Invocation i) => i.memberName == #length ? 3 : null;
}

class Numbers extends ListBase<int> with Items {
  final List<int> all = [1, 2];
  int get length => all.length;
  set length(int n) => all.length = n;
  int operator [](int i) => all[i];
  void operator []=(int i, int v) => all[i] = v;
  void add(int v) => all.add(v);
}

void attempt(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

void show(String name, Put<int> p) {
  print('-- $name');
  attempt(() => [p.put(1), p.named(x: 2), p.read, p.half, p + 3]);
  p.write = 4;
  p.half = 'x';
  p.both = 'y';
  attempt(() => p.both);
  attempt(() => p.pick<String>('a'));
  attempt(() => (p as dynamic).named(x: 6));
  attempt(() => (p as dynamic).read);
  final Object named = p.named;
  print([named is String Function({int? x}), named is String Function()]);
  if (p is Other) {
    print((p as Other).other(5));
  }
}

void main() {
  show('A', A());
  show('B', B());
  show('C', C());
  show('D', D());
  show('E', E());
  show('F', F());
  print(F().above());
  show('H', H());
  show('I', I());
  print(I().above);
  show('Over', Over<int>());
  show('Silent', Silent());
  show('J', J());
  show('L', L());
  show('O', O());
  show('Nested', Nested());
  show('W', W());
  show('X', X());
  show('Fixed', Fixed());
  show('P', P());
  show('Q', Q());
  show('R', R());
  print('Hides ${ask(Hides())}');
  print('Near ${ask(Near())}');
  print('S ${ask(S())}');
  print('T ${ask(T())}');
  print('U ${ask(U())}');
  print('V ${ask(V())}');
  final List<int> numbers = Numbers();
  numbers.add(3);
  numbers[0] = 5;
  print([numbers.length, numbers.first, numbers.last, numbers.contains(2)]);
  print(numbers.map((n) => n + 1).toList());
  numbers.removeLast();
  print(numbers);
}
