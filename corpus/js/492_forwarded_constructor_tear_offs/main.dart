// A mixin application (`class X = P with M;`) declares no constructor: it
// forwards the generative ones of its superclass, and each can be torn off, be
// a constant, and creates an object of the application, never of a superclass.
import 'dart:collection';

import 'other.dart' as o;
import 'other.dart' show Shape;

class Parent<T> {
  final String text;
  Parent(T s, [int n = 7]) : text = '$s $n' {
    print('Parent $runtimeType $text');
  }
  Parent.n(String s, {int k = 3, String? z}) : text = '$s $k $z' {
    print('Parent.n $runtimeType $text');
  }
  factory Parent.made(T s) => Parent(s, 0);
}

mixin M {
  final List<int> fromM = [1];
  String get m => 'M of $runtimeType $fromM';
}
mixin N {
  final Map<String, int> fromN = {'n': 2};
  String get n => 'N of $runtimeType $fromN';
}

class Mixed = Parent<String> with M;
class Gen<T> = Parent<T> with M;
class Again = Mixed with N;
class Third = Again with M;
class GenAgain<T> = Gen<List<T>> with N;
class GenClosed = Gen<int> with N;
class Two = Parent<bool> with M, N;

typedef A = Mixed;
typedef AgainAlias = Again;
typedef GenInt = Gen<int>;
typedef Same<T> = Gen<T>;
typedef Narrow<T extends num> = Gen<T>;
typedef Lists<T> = GenAgain<List<T>>;

// The parameters and the defaults that `super.x` takes.
class Defaults extends Parent<int> {
  Defaults(super.s, [super.n]);
  Defaults.n(super.s, {super.k, super.z}) : super.n();
}

class DefaultsMixed = Defaults with N;
class DefaultsAgain = DefaultsMixed with M;

class Below extends Again {
  Below(super.s) : super.n(k: 5);
  Below.other(super.s, [super.n]);
}

class BelowGeneric<T> extends GenAgain<T> {
  BelowGeneric(super.s);
}

// Redirecting factories to an application.
abstract class Q {
  factory Q.r(String s, {int k, String? z}) = R.n;
  factory Q.again(String s, [int n]) = RAgain;
}

class R = Parent<String> with M implements Q;
class RAgain = R with N;

abstract class QG<T> {
  factory QG(T s, [int n]) = RG<T>;
}

class RG<T> = Parent<T> with M implements QG<T>;

// Constant constructors.
class Const<T> {
  final T value;
  final int extra;
  const Const(this.value, {this.extra = 9});
  const Const.pair(this.value, [this.extra = 1]);
}

mixin Plain {
  String get plain => 'plain';
}
class ConstMixed<T> = Const<T> with Plain;
class ConstText = Const<String> with Plain;
class ConstAgain = ConstText with Plain;

const Mixed Function(String, [int]) topMixed = Mixed.new;
const tears = [Mixed.new, Mixed.n, Again.new, Again.n, A.new, A.n];
const generic = [Gen.new, Gen<int>.new, GenInt.new, Same.new, Narrow.new];
const byTear = {Mixed.new: 'mixed', Again.new: 'again', Gen<int>.new: 'gen'};

String through([Mixed Function(String, {int k}) make = Mixed.n]) =>
    make('default', k: 11).m;

class Holder {
  final Function make;
  const Holder([this.make = Again.n]);
  static const Function fixed = GenAgain<int>.n;
}

// A superclass without a declared constructor, and one of the SDK.
class Bare {
  final int bare = 4;
}

class BareMixed = Bare with N;
class BareAgain = BareMixed with M;
class Problem = FormatException with N;
class ProblemAgain = Problem with M;
class View<T> = UnmodifiableListView<T> with N;
class ViewInt = UnmodifiableListView<int> with M;

// Not an application: a class with its own implicit constructor.
class Optional {
  final int value;
  Optional([this.value = 6]);
}

class Implicit extends Optional with M {}

/// The type of a function, without the names each platform gives its variables.
String shape(Object f) =>
    '${f.runtimeType}'.replaceAll(RegExp(r'\b[TY]\d+\b'), 'T');

void refused(String what, void Function() f) {
  try {
    f();
    print('$what: accepted');
  } on NoSuchMethodError {
    print('$what: NoSuchMethodError');
  }
}

void main() {
  print('-- unnamed and named');
  final a = Mixed.new;
  print(a('a').m);
  a('a', 1);
  final b = Mixed.n;
  b('b');
  b('b', k: 1, z: 'z');
  print(a.runtimeType);
  print(b.runtimeType);
  print(a is Mixed Function(String));
  print(a is Mixed Function(String, [int]));
  print(a is Again Function(String));

  print('-- chain of applications');
  final Again c = Again.n('called');
  print('${c.m} ${c.n}');
  final d = Again.n;
  final e = d('d', z: 'y');
  print('${e.m} ${e.n}');
  print(Again.new('x').n);
  final Third t = Third.n('t', k: 0);
  print('${t.m} ${t.n}');
  print((Third.new)('u', 2).n);
  final two = (Two.new)(true);
  print('${two.m} ${two.n}');
  print(d.runtimeType);
  print(Below('below').n);
  print((Below.new)('below').n);
  print((Below.other)('below').m);

  print('-- generic superclasses');
  (Gen<int>.new)(4, 5);
  final Gen<int> Function(int) context = Gen.new;
  context(6);
  final raw = Gen.new;
  raw<double>(1.5, 9);
  raw('inferred');
  print(shape(raw));
  final ga = GenAgain<int>.new;
  print(ga([1]).n);
  print(ga.runtimeType);
  final GenAgain<String> named = (GenAgain.n)('named');
  print(named.m);
  print((GenClosed.new)(3).n);
  print((GenClosed.n)('closed').m);
  print(GenClosed.new.runtimeType);
  print(BelowGeneric<int>([2]).n);
  print((BelowGeneric<int>.new)([2]).n);

  print('-- aliases');
  (A.new)('c', 2);
  (A.n)('c');
  print((AgainAlias.n)('c').n);
  (GenInt.new)(8);
  (GenInt.n)('int');
  print(GenInt.new.runtimeType);
  (Same.new)<bool>(true);
  (Same<bool>.n)('same');
  final narrow = Narrow.new;
  narrow<int>(1);
  narrow(2.5);
  print(shape(narrow));
  (Narrow<num>.n)('num');
  print((Lists<int>.new)([
    [1]
  ]).n);
  final lists = Lists.new;
  lists<int>([
    [2]
  ]);
  print(shape(lists));

  print('-- redirecting factories');
  final h = Q.r;
  h('h', z: 'x');
  h('h', k: 8);
  (Q.again)('again');
  Q.again('again', 1);
  (QG<int>.new)(1);
  QG<String>('s', 2);
  (QG.new)<double>(0.5);

  print('-- defaults of super parameters');
  (Defaults.new)(1);
  (DefaultsMixed.new)(1);
  (DefaultsMixed.n)('one');
  (DefaultsMixed.n)('one', z: 'z');
  print((DefaultsAgain.n)('two').m);
  print(DefaultsAgain.new(3).n);
  print(DefaultsAgain.n.runtimeType);

  print('-- constants');
  const i = Mixed.new;
  i('i', 4);
  const Mixed Function(String, {String? z}) j = Mixed.n;
  j('j', z: 'j');
  topMixed('top');
  for (final Function f in tears) {
    f('tear');
  }
  print(generic.map(shape).join('\n'));
  (generic[1] as Function)(5);
  print(byTear[Mixed.new]);
  print(byTear[Again.new]);
  print(byTear[Gen<int>.new]);
  print(byTear[A.new]);
  print(through());
  print((const Holder().make('holder') as Again).n);
  print((Holder.fixed('fixed') as GenAgain<int>).n);
  const text = ConstText.new;
  print('${text('v').value} ${text('v', extra: 2).extra} ${text('v').plain}');
  const pair = ConstMixed<int>.pair;
  print('${pair(3).extra} ${pair(3).runtimeType} ${pair.runtimeType}');
  const again = ConstAgain.pair('p');
  print(
      '${again.extra} $again ${identical(again, const ConstAgain.pair('p'))}');
  print(identical(const ConstAgain('p'), const ConstText('p')));
  print((ConstAgain.pair)('q').runtimeType);

  print('-- equality');
  print(a == Mixed.new);
  print(identical(i, Mixed.new));
  print(identical(Mixed.n, Mixed.n));
  print(identical(A.new, Mixed.new));
  print(Mixed.new == Mixed.n);
  // ignore: unrelated_type_equality_checks
  print(Mixed.new == Again.new);
  // ignore: unrelated_type_equality_checks
  print(Mixed.new == Parent<String>.new);
  print(identical(Gen<int>.new, Gen<int>.new));
  print(Gen<int>.new == Gen<int>.new);
  // ignore: unrelated_type_equality_checks
  print(Gen<int>.new == Gen<num>.new);
  print(GenInt.new == Gen<int>.new);
  print(identical(Same.new, Gen.new));
  // ignore: unrelated_type_equality_checks
  print(Narrow.new == Gen.new);
  print(context == Gen<int>.new);
  print(Mixed.new.hashCode == a.hashCode);

  print('-- dynamic calls');
  Function.apply(Mixed.n, ['q'], {#k: 12});
  Function.apply(Again.new, ['q', 13]);
  Function.apply(Gen<int>.new, [1]);
  final dynamic loose = Again.n;
  loose('loose', k: 1);
  refused('no argument', () => loose());
  refused('unknown name', () => loose('l', w: 1));

  print('-- superclasses without a constructor and of the SDK');
  print((BareMixed.new)().n);
  print((BareAgain.new)().m);
  print(BareAgain().bare);
  print(BareAgain.new.runtimeType);
  print((Problem.new)('message', 'source', 2).message);
  final problem = (ProblemAgain.new)('again');
  print('${problem.message} ${problem.m} ${problem.n}');
  print((View<int>.new)([1, 2]).n);
  print((ViewInt.new)([1, 2]).m);
  print((View.new)(['a']).runtimeType);
  print(Implicit.new.runtimeType);
  print((Implicit.new)().value);

  print('-- another library');
  final far = o.Far<int>.new;
  print(far(1).mark);
  print((o.FarText.named)('far', more: ['m']).more);
  const farConst = o.FarText.new;
  print(farConst('c', 1).mark);
  (o.Far.new)<bool>(false);
  final Shape<String> hidden = o.hidden() as Shape<String>;
  print('${hidden.count} ${hidden.runtimeType} ${(hidden as o.Marked).mark}');
  print('${o.hiddenGeneric().runtimeType} ${o.sameHidden()}');
  print(o.created);
}
