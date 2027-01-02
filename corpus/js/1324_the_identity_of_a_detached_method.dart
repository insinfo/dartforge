// ddc-wrong: dartdevc 3.6.2 and 3.14.5 do not check what the method of a mixin takes where the superclass has the parameter `covariant` (UP222), and give a method taken with `super` the type that the class of the object has for it (UP224); the VM and dart2js are right.
// The function taken from a method is that of the method that the object runs: two of
// them are equal when they run the same method for the same object, `super.m` too, and
// arguments that it does not take are its own error, not a call of `noSuchMethod`.

/// The superclass passes the member to `noSuchMethod`, or checks it for the interface.
abstract class Wide {
  String put(covariant Object? x);
}

class Narrow {
  String put(int x) => 'Narrow $x';
}

class Checks extends Narrow implements Wide {}

class Passes implements Wide {
  @override
  String put(int x);

  @override
  dynamic noSuchMethod(Invocation i) => '${i.typeArguments} ${i.positionalArguments}';
}

mixin Same on Wide {
  bool get same => super.put == put;
}

class SameChecks = Checks with Same;
class SamePasses = Passes with Same;

class Again extends Passes {
  @override
  String put(int x);
  bool get same => super.put == put;
}

/// Its method takes another type: it is another function.
class Other extends Passes {
  @override
  String put(num x);
  bool get same => super.put == put;
}

/// The class is the first one that has to check the argument.
class First extends Narrow implements Wide {
  bool get same => super.put == put;
}

/// The application of the mixin has the one that checks, and the class inherits it.
class WideBase implements Wide {
  @override
  String put(covariant Object? x) => 'WideBase $x';
}

mixin Takes {
  String put(List<int> x) => 'Takes $x';
}

class Applied extends WideBase with Takes {
  dynamic get above => super.put;
  bool get same => super.put == put;
}

class AppliedAgain extends Applied with Takes {
  @override
  dynamic get above => super.put;
  @override
  bool get same => super.put == put;
}

/// Here only the class has to check.
class Near extends Object with Takes implements Wide {
  dynamic get above => super.put;
  bool get same => super.put == put;
}

/// The same method through several views.
abstract class Left {
  String go([int x]);
}

abstract class Right {
  String go([Object? x]);
}

class Both implements Left, Right {
  @override
  String go([Object? x = 'own']) => 'Both $x';

  @override
  dynamic noSuchMethod(Invocation i) => 'no ${i.positionalArguments}';
}

class Alone implements Left {
  @override
  String go([int x = 7]) => 'Alone $x';
}

class Over extends Both {
  @override
  String go([Object? x = 'over']) => 'Over $x';
  bool get same => super.go == go;
  bool get self => super.go == super.go;
}

void show(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}

void main() {
  print([SameChecks().same, SamePasses().same, Again().same, Other().same, First().same]);
  for (final Wide w in [Checks(), SameChecks(), First(), Passes(), SamePasses(), Again()]) {
    show(() => w.put(1));
    show(() => w.put('x'));
  }

  for (final dynamic o in [Applied(), AppliedAgain(), Near()]) {
    final dynamic f = o.above;
    final Wide w = o;
    print([o.same, f is String Function(Object?), w.put is String Function(Object?)]);
    show(() => f([1]));
    show(() => f('x'));
    show(() => f([1], 2));
    show(() => w.put([2]));
    show(() => w.put('x'));
  }

  final both = Both();
  final Left left = both;
  final Right right = both;
  final dynamic any = both;
  print([left.go == right.go, right.go == both.go, any.go == both.go, any.go == left.go]);
  print([left.go.hashCode == any.go.hashCode, Both().go == both.go]);
  print([left.go(), right.go(), any.go()]);
  final over = Over();
  print([over.same, over.self, (over as Left).go == (over as dynamic).go]);

  for (final Left o in [both, Alone(), over]) {
    final dynamic f = o.go;
    print([f is String Function([int]), f is String Function([Object?])]);
    show(() => f());
    show(() => f('x'));
    show(() => f(1, 2));
    show(() => f<int>(1));
    show(() => f(x: 1));
  }
  for (final Wide w in [Passes(), Again(), Other(), Checks()]) {
    final dynamic f = w.put;
    print([f is String Function(int), f is String Function(Object?)]);
    show(() => f('x'));
    show(() => f(1, 2));
    show(() => f());
    show(() => f<int>(1));
    show(() => (w as dynamic).put(1, 2));
  }
}
