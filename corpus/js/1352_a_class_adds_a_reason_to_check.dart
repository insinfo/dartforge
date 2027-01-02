// ddc-wrong: dartdevc 3.6.2 says that `super.m == m` where an interface makes the parameter of the inherited method covariant (UP266); the VM and dart2js are right.
// sdk-3.14: vm-right
// A parameter is covariant for the keyword or for a type parameter of the class. A class
// has a method of its own over an inherited one where its interface adds one of the two, or
// makes the bound of a type parameter covariant: `super.m == m` is false. N365.

class Base<T> {
  String byClass(T a, T b) => 'byClass $a $b';
  String byWord(covariant num a, num b) => 'byWord $a $b';
  String both(covariant T a) => 'both $a';
  String bound<S extends T>(S a) => 'bound $a';
  String top(Object? a) => 'top $a';
}

abstract class Word<T> {
  String byClass(covariant T a, T b);
}

abstract class Plain<T> {
  String byWord(T a, num b);
  String both(T a);
  String bound<S extends num>(S a);
  String top(T a);
}

class AddsWord extends Base<num> implements Word<num> {
  bool get same => super.byClass == byClass;
}

class AddsClass extends Base<num> implements Plain<num> {
  List<bool> get same => [
    super.byWord == byWord,
    super.both == both,
    super.bound == bound,
    super.top == top,
  ];
}

/// The superclass has each of them already.
class AddsNothing extends AddsClass implements Word<num>, Plain<num> {
  List<bool> get again => [
    super.byClass == byClass,
    super.byWord == byWord,
    super.both == both,
    super.bound == bound,
    super.top == top,
  ];
}

class Simple {
  String bound<S extends num>(S a) => 'bound $S $a';
}

abstract class Bounds<T> {
  String bound<S extends T>(S a);
}

class AddsBound extends Simple implements Bounds<num> {
  bool get same => super.bound == bound;
}

class AddsBoundBelow extends AddsBound {
  bool get below => super.bound == bound;
}

/// The application of the mixin has the methods.
mixin Mixed {
  String byClass(num a, num b) => 'mixed $a $b';
  String bound<S extends num>(S a) => 'mixed $S $a';
}

mixin After on Object {
  bool get after => true;
}

class Applied extends Base<num> with Mixed, After implements Word<num>, Bounds<num> {
  List<bool> get same => [super.byClass == byClass, super.bound == bound];
}

void attempt(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  print([AddsWord().same, AddsClass().same]);
  print([AddsNothing().same, AddsNothing().again]);
  print([AddsBound().same, AddsBoundBelow().same, AddsBoundBelow().below]);
  print(Applied().same);
  final Base<Object?> word = AddsWord();
  attempt(() => word.byClass(1, 2));
  attempt(() => word.byClass('x', 2));
  attempt(() => word.byClass(1, 'x'));
  attempt(() => (word.byClass as dynamic)('x', 2));
  final Base<Object?> applied = Applied();
  attempt(() => applied.byClass(1, 2));
  attempt(() => applied.byClass('x', 2));
  final Bounds<Object?> bound = AddsBoundBelow();
  attempt(() => bound.bound<int>(1));
  attempt(() => (AddsBound().bound as dynamic)<int>(1));
}
