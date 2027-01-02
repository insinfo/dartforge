// The superclass of a class that applies mixins is the application, which has the reasons
// to check a parameter of the classes and the mixins under it: a class below has a method of
// its own only where its interface adds another one, and `super.m == m` where not. N436.
class Base<T> {
  String byClass(T a) => 'base $a';
  String byWord(covariant num a) => 'base $a';
  String bound<S extends T>(S a) => 'base $S $a';
  set put(T a) => print('base put $a');
  T field;
  Base(this.field);
}

abstract class ByClass<T> {
  String byClass(T a);
  String byWord(T a);
}

abstract class Bounds<T> {
  String bound<S extends T>(S a);
}

abstract class Words {
  String byClass(covariant num a);
  String byWord(covariant num a);
}

mixin Mixed {
  String byClass(num a) => 'mixed $a';
  String byWord(num a) => 'mixed $a';
  String bound<S extends num>(S a) => 'mixed $S $a';
  set put(num a) => print('mixed put $a');
}

mixin Empty {}

class Nothing extends Base<num> with Mixed {
  Nothing() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class SameReasons extends Base<num> with Mixed implements Bounds<num>, Base<num> {
  SameReasons() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class OtherReasons extends Base<num> with Mixed implements Words, ByClass<num> {
  OtherReasons() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class After extends Base<num> with Mixed, Empty implements Bounds<num>, Words {
  After() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class Before extends Base<num> with Empty, Mixed implements Bounds<num> {
  Before() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

/// The mixin over a class without a reason.
class Plain {
  String byClass(num a) => 'plain $a';
  String bound<S extends num>(S a) => 'plain $S $a';
}

class OverPlain extends Plain with Mixed implements Bounds<num>, ByClass<num> {
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

/// The reason is two classes up, and in a mixin before the one that has the method.
class Middle extends Base<num> {
  Middle() : super(1);
}

class Deep extends Middle with Mixed implements Bounds<num> {
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

mixin Reason<T> {
  String byClass(T a) => 'reason $a';
  String byWord(covariant num a) => 'reason $a';
  String bound<S extends T>(S a) => 'reason $S $a';
}

class MixinBelow with Reason<num>, Mixed implements Bounds<num>, ByClass<num> {
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

/// A mixin over the one that has the method, without the method.
mixin Wordy implements Words {}

abstract class MixinAbove extends Plain with Mixed, Wordy implements Words {
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class OfAbove extends MixinAbove {
  List<bool> get below => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class Named = Base<num> with Mixed implements Words;

class OfNamed extends Named {
  OfNamed() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class Below extends SameReasons {
  List<bool> get below => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

/// `super` of a mixin, whose superclass is each application.
mixin Asks on Base<num> {
  List<bool> get asked => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class Asked extends Base<num> with Mixed, Asks implements Bounds<num> {
  Asked() : super(1);
  List<bool> get same => [super.byClass == byClass, super.byWord == byWord, super.bound == bound];
}

class AskedWords extends Base<num> with Mixed, Asks implements Words {
  AskedWords() : super(1);
}

/// One mixin with `super` over two superclasses that have the same method for other reasons.
abstract class Shown {
  String byClass(num a);
  String bound<S extends num>(S a);
}

class WithReasons extends Base<num> implements Shown {
  WithReasons() : super(1);
}

class WithoutReasons extends Plain implements Shown {}

mixin AsksBoth on Shown {
  List<bool> get asked => [super.byClass == byClass, super.bound == bound];
}

class First extends WithReasons with Mixed, AsksBoth {}

class Second extends WithoutReasons with Mixed, AsksBoth {}

class Third extends WithoutReasons with Mixed, AsksBoth implements Bounds<num> {}

/// A class below has another method.
class Overrides extends Nothing {
  String byClass(num a) => 'overrides $a';
}

/// An interface with more parameters adds nothing to the application, which keeps the
/// reasons of what is under it.
abstract class Wide<T> {
  String byClass(T a, [int b]);
  String byWord(covariant num a, [int b]);
  String bound<S extends T>(S a, [int b]);
}

mixin Asking {
  List<bool> ask(Function byClass, Function byWord, Function bound) => [
    byClass is String Function(Object?),
    byWord is String Function(Object?),
    bound is String Function<S extends num>(S),
  ];
}

abstract class WideOverBase extends Base<num> with Mixed, Asking implements Wide<num> {
  WideOverBase() : super(1);
  List<bool> get open => ask(super.byClass, super.byWord, super.bound);
}

class OfWideOverBase extends WideOverBase {
  String byClass(num a, [int b = 0]) => 'of';
  String byWord(num a, [int b = 0]) => 'of';
  String bound<S extends num>(S a, [int b = 0]) => 'of';
}

abstract class WideOverPlain extends Plain with Mixed, Asking implements Wide<num> {
  List<bool> get open => ask(super.byClass, super.byWord, super.bound);
}

class OfWideOverPlain extends WideOverPlain {
  String byClass(num a, [int b = 0]) => 'of';
  String byWord(num a, [int b = 0]) => 'of';
  String bound<S extends num>(S a, [int b = 0]) => 'of';
}

/// The class between, whose own declaration is abstract.
abstract class Again extends Plain with Mixed, Asking {
  String byClass(covariant num a, [int b]);
  String byWord(covariant num a, [int b]);
}

class OfAgain extends Again {
  String byClass(num a, [int b = 0]) => 'of';
  String byWord(num a, [int b = 0]) => 'of';
  List<bool> get open => ask(super.byClass, super.byWord, super.bound);
}

class Calls extends Base<num> with Mixed implements Bounds<num>, Words {
  Calls() : super(1);
  void run(dynamic x) {
    attempt(() => super.byClass(x));
    attempt(() => super.byWord(x));
    attempt(() => super.bound<num>(x));
    attempt(() => super.bound<int>(x));
    attempt(() => super.put = x);
    attempt(() => (super.byClass as dynamic)(x));
    attempt(() => (super.bound as dynamic)(x));
    attempt(() => (super.bound as dynamic)<String>('x'));
    attempt(() => (bound as dynamic)<String>('x'));
  }
}

void attempt(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  print(Nothing().same);
  print(SameReasons().same);
  print(OtherReasons().same);
  print(After().same);
  print(Before().same);
  print(OverPlain().same);
  print(Deep().same);
  print(MixinBelow().same);
  print([OfAbove().same, OfAbove().below]);
  print(OfNamed().same);
  print([Below().same, Below().below]);
  print([Asked().same, Asked().asked, AskedWords().asked]);
  print([First().asked, Second().asked, Third().asked]);
  print([Overrides().same, Nothing().same]);
  print([OfWideOverBase().open, OfWideOverPlain().open, OfAgain().open]);
  Calls().run(2);
  Calls().run('a');
  final Base<Object?> wide = SameReasons();
  attempt(() => wide.byClass('x'));
  attempt(() => wide.bound<Object>('x'));
  attempt(() => wide.bound<int>(1));
  attempt(() => wide.put = 'x');
  attempt(() => wide.field = 'x');
}
