// The implementation that a class inherits from a generic one, when an interface makes a
// parameter covariant, has the types of the class.
class Box<E> {
  Box(this.value);

  E value;

  E put(num x) => value;

  void fill(List<E> x) => print(x);
}

abstract class Checked<T> {
  T put(covariant int x);
}

class IntBox extends Box<int> implements Checked<int> {
  IntBox() : super(3);
}

// Two steps above, with another type argument.
class Lists<T> extends Box<List<T>> {
  Lists(super.value);
}

class IntLists extends Lists<int> implements Checked<List<num>> {
  IntLists() : super([4]);
}

// The class that gets the covariant parameter is generic too, and is extended.
class Half<K> extends Box<K> implements Checked<K> {
  Half(super.value);
}

class TextHalf extends Half<String> {
  TextHalf() : super('text');
}

class AgainHalf extends Half<String> implements Checked<String> {
  AgainHalf() : super('again');
}

mixin Puts<E> {
  E get kept;

  E put(num x) => kept;
}

class Mixed extends Object with Puts<String> implements Checked<String> {
  @override
  String get kept => 'mixed';
}

class Named<E> {
  E? show({num? x, E? y}) => y;
}

abstract class NamedChecked {
  int? show({covariant int? x, int? y});
}

class IntNamed extends Named<int> implements NamedChecked {}

// The interface comes by two ways.
abstract class Source<E> implements Checked<E> {}

class Both<E> extends Box<E> implements Source<E>, Checked<E> {
  Both(super.value);
}

class IntBoth extends Both<int> implements Source<int>, Checked<int> {
  IntBoth() : super(6);
}

// Without a body: `noSuchMethod` answers.
class Ghost implements Box<int>, Checked<int> {
  @override
  dynamic noSuchMethod(Invocation i) => 7;
}

class Setter<E> {
  E? kept;

  set item(E x) => kept = x;
}

abstract class SetterChecked {
  set item(covariant int x);
}

class IntSetter extends Setter<int> implements SetterChecked {}

void main() {
  for (final Checked<Object> c in [IntBox(), IntLists(), TextHalf(), AgainHalf(), Mixed(), IntBoth(), Ghost()]) {
    print(c.put(1));
    print(c.put is Object Function(Object?));
    try {
      print((c as dynamic).put('a'));
    } on TypeError {
      print('TypeError');
    }
  }
  IntBox().fill([1]);
  print(IntNamed().show(x: 1, y: 2));
  final s = IntSetter()..item = 5;
  print(s.kept);
}
