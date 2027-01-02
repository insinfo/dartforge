// A method of a class of the program, torn off or called through a type of the SDK
// that it implements, has the type that the program declares.
import 'dart:collection';

class Strict extends IterableBase<int> {
  @override
  Iterator<int> get iterator => [1, 2].iterator;

  @override
  int elementAt(covariant int index) => index;

  @override
  Iterable<int> take(covariant int count) => [count];
}

class Wide extends IterableBase<int> {
  @override
  Iterator<int> get iterator => [1, 2].iterator;

  @override
  int elementAt(num index, [int more = 0]) => index.toInt() + more;

  @override
  T fold<T>(T initialValue, Object? combine, {int more = 0}) => initialValue;
}

abstract class Checked {
  int elementAt(covariant int index);
}

// A method that passes the call to `noSuchMethod`.
class Ghost implements Iterable<int>, Checked {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

class Words implements Comparable<String> {
  @override
  int compareTo(Object? other) => 7;
}

Object element(Iterable<int> x) => x.elementAt;

Object taken(Iterable<int> x) => x.take;

Object folded(Iterable<int> x) => x.fold;

Object compared(Comparable<String> x) => x.compareTo;

void main() {
  for (final Iterable<int> x in [Strict(), Wide(), Ghost(), [1]]) {
    final Object e = element(x);
    final dynamic d = x;
    print([
      e is int Function(Object?),
      e is int Function(num),
      e is int Function(int, [int]),
      e is int Function(int),
      d.elementAt is int Function(Object?),
      d.elementAt is int Function(num),
    ]);
    print([
      taken(x) is Iterable<int> Function(Object?),
      taken(x) is Iterable<int> Function(int),
      folded(x) is T Function<T>(T, Object?, {int more}),
    ]);
  }
  final dynamic wide = element(Wide());
  print([wide(1.5, 3), wide(2)]);
  final dynamic fold = folded(Wide());
  print([fold(1, null, more: 2), fold<String>('a', 3)]);
  final dynamic ghost = element(Ghost());
  print(ghost(1));
  for (final x in <Comparable<String>>[Words(), 'a']) {
    print(compared(x) is int Function(Object?));
  }
  final dynamic words = compared(Words());
  print(words(3));
}
