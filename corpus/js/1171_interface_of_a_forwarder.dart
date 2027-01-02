// Interfaces that declare the same method give a class with `noSuchMethod` one method:
// it has the default values and the types of the first of the most specific
// declarations, and the covariant parameters of all of them. A subclass keeps that of
// the superclass while the type is the same.
abstract class Checked {
  String s([covariant String x]);
}

abstract class Plain {
  String s([String x]);
}

abstract class Given {
  String s([String x = 'given']);
}

abstract class GivenFirst implements Given, Plain {}

abstract class PlainFirst implements Plain, Given {}

abstract class Redeclared implements Plain {
  @override
  String s([String x = 'redeclared']);
}

mixin Mixed implements Plain {}

mixin Shown {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

class CheckedPlain with Shown implements Checked, Plain {}

class PlainChecked with Shown implements Plain, Checked {}

class OfGivenFirst with Shown implements GivenFirst {}

class OfPlainFirst with Shown implements PlainFirst {}

class OfRedeclared with Shown implements Redeclared {}

class OfMixed with Shown, Mixed implements Given {}

class Above extends OfGivenFirst implements Plain {}

class Again extends OfPlainFirst {
  @override
  String s([String x = 'again']);
}

abstract class Between extends OfPlainFirst {
  @override
  String s([Object x = 'between']);
}

class Below extends Between {}

abstract class Wide {
  num v(int x, {int k = 1});
}

abstract class Narrow {
  int v(num x, {int k = 2});
}

class WideNarrow implements Wide, Narrow {
  @override
  dynamic noSuchMethod(Invocation i) => i.namedArguments.values.single;
}

class NarrowWide extends WideNarrow implements Narrow, Wide {}

abstract class Cell {
  set value(covariant int v);
}

abstract class Seen {
  num get value;
}

abstract class Count {
  set value(num v);
  int get value;
}

class Cells implements Count, Seen, Cell {
  @override
  dynamic noSuchMethod(Invocation i) => i.isGetter ? 1.5 : null;
}

void show(String Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

bool takesNull(Plain p) => p.s is String Function([String?]);

// The same type after a renaming of the type parameters: the superclass's default.
class Root {
  String f<T>(T x, [String label = 'parent']);

  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments.last}';
}

abstract class Middle extends Root {
  String f<U>(U x, [String label = 'middle']);
}

class Child extends Middle {}

// Types that are subtypes of each other: the first one gives the default.
abstract class AnyResult {
  dynamic f([String x = 'first']);
}

abstract class ObjectResult {
  Object? f([String x]);
}

class AnyFirst implements AnyResult, ObjectResult {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

class ObjectFirst implements ObjectResult, AnyResult {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

// A parameter that a subclass makes covariant, in a method that it does not get again.
abstract class Open {
  String s([String n]);
}

abstract class Closing {
  String s([covariant String n]);
}

class OpenBase implements Open {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

class Declares extends OpenBase {
  @override
  String s([covariant String n]);
}

class Implements extends OpenBase implements Closing {}

// A generic method, whose arguments are checked with its type arguments.
abstract class WithTypes {
  String g<T>([String x]);
}

class PassesTypes implements WithTypes {
  @override
  dynamic noSuchMethod(Invocation i) =>
      '${i.positionalArguments} ${i.typeArguments}';
}

void chosen() {
  print(Child().f<int>(1));
  print([AnyFirst().f(), ObjectFirst().f()]);
  for (final dynamic o in [OpenBase(), Declares(), Implements()]) {
    print([o.s(null), o.s(), o.s is String Function([String?])]);
  }
  final dynamic g = PassesTypes();
  print([g.g(), g.g(null), PassesTypes().g<int>()]);
}

void main() {
  final all = <dynamic>[
    CheckedPlain(),
    PlainChecked(),
    OfGivenFirst(),
    OfPlainFirst(),
    OfRedeclared(),
    OfMixed(),
    Above(),
    Again(),
    Below(),
  ];
  for (final m in all) {
    show(() => m.s());
    show(() => m.s(null));
    show(() => m.s('a'));
    print(takesNull(m));
  }
  for (final Wide w in [WideNarrow(), NarrowWide()]) {
    print(w.v(1));
    print((w as dynamic).v(1.5));
  }
  final Count cells = Cells();
  show(() => '${cells.value}');
  show(() {
    cells.value = 1.5;
    return 'written';
  });
  chosen();
}
