// The function of a method that has no type parameters refuses a call with type arguments,
// and the one of a generic method a wrong number of them. dart2js ignores the former. N339.
// A method that a class makes over an inherited one, because its interface adds the keyword
// `covariant`, checks the parameters in its own order, as its function does. N365.

enum Color { red }

abstract class Named {
  String name(int a);
  String each<T extends num>(T a);
}

class Silent implements Named {
  @override
  dynamic noSuchMethod(Invocation i) => 'silent ${i.typeArguments} ${i.positionalArguments}';
}

class Loud implements Named {
  @override
  String name(int a) => 'name $a';
  @override
  String each<T extends num>(T a) => '$T $a';
}

class Base<T> {
  String both(T a, T b) => 'both $a $b';
}

abstract class Word<T> {
  String both(covariant T a, T b);
}

class AddsWord extends Base<num> implements Word<num> {
  Object get above => super.both;
}

class Below extends AddsWord {
  Object get below => super.both;
}

void first(Object? Function() body) {
  try {
    print(body());
  } on TypeError catch (e) {
    final text = '$e';
    print(text.substring(text.lastIndexOf(' of ')));
  }
}

void show(Object? Function() body) {
  try {
    print(body());
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final dynamic x in [Color.red, int, (1, 2), (a: 1, b: 2)]) {
    final dynamic f = x.toString;
    show(() => f<int>());
  }
  for (final Named named in [Silent(), Loud()]) {
    final dynamic name = named.name;
    final dynamic each = named.each;
    show(() => name<int>(1));
    show(() => name(1));
    show(() => each<int>(1));
    show(() => each(1));
    show(() => each<int, int>(1));
    show(() => each<String>('x'));
    show(() => each<int>(1.5));
  }
  for (final Base<Object?> base in [Base<num>(), AddsWord(), Below()]) {
    first(() => base.both('x', 'y'));
    first(() => (base as dynamic).both('x', 'y'));
    first(() => (base.both as dynamic)('x', 'y'));
    first(() => base.both(1, 'y'));
  }
  first(() => (AddsWord().above as dynamic)('x', 'y'));
  first(() => (Below().above as dynamic)('x', 'y'));
  first(() => (Below().below as dynamic)('x', 'y'));
}
