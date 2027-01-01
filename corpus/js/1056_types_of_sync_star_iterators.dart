// The iterators of a `sync*` have the type of their iterable, the first one and
// the next ones; and a generic class keeps its type arguments when the
// constructor of its generic superclass does nothing.

Iterable<T> twice<T>(T value) sync* {
  yield value;
  yield value;
}

Iterable<Object?> mixed(int n) sync* {
  yield n;
  yield* twice('$n');
  yield null;
}

Iterable raw() sync* {
  yield 1;
}

class Source<E> {
  final E first;
  Source(this.first);

  Iterable<E> values() sync* {
    yield first;
  }

  Iterable<Map<String, E>> maps() sync* {
    yield {'first': first};
  }
}

List<bool> tests(Iterator it) => [
  it is Iterator<int>,
  it is Iterator<String>,
  it is Iterator<num>,
  it is Iterator<Object>,
  it is Iterator<Map<String, int>>,
];

void show(String name, Iterable values) {
  print('$name ${tests(values.iterator)} ${tests(values.iterator)}');
  final a = values.iterator, b = values.iterator;
  print('${identical(a, b)} ${a.runtimeType == b.runtimeType} ${a.moveNext()} ${b.moveNext()} ${a.current == b.current}');
}

class Base<T> {
  bool holds(Object? o) => o is T;
}

class Middle extends Base<String> {}

class Same<T> extends Base<T> {}

class Swapped<A, B> extends Base<B> {
  final List<A> items = [];
  bool other(Object? o) => o is A;
}

class Above<T> extends Middle {
  bool mine(Object? o) => o is T;
}

class Words<T> extends Iterable<T> {
  final List<T> words;
  Words(this.words);

  @override
  Iterator<T> get iterator => words.iterator;
}

void main() {
  show('int', twice<int>(1));
  show('String', twice<String>('a'));
  show('double', twice<double>(1.5));
  show('int again', twice<int>(2));
  show('mixed', mixed(3));
  show('raw', raw());
  show('source', Source<int>(4).values());
  show('source of num', Source<num>(4).values());
  show('maps', Source<int>(5).maps());
  print(mixed(6).toList());
  print([for (final x in twice<num>(7)) x is int]);

  final same = Same<int>(), swapped = Swapped<int, String>(), above = Above<int>();
  print([same.holds(1), same.holds('a'), same is Base<int>, same is Base<String>]);
  print([swapped.holds(1), swapped.holds('a'), swapped.other(1), swapped.items is List<int>]);
  print([above.holds(1), above.holds('a'), above.mine(1), above.mine('a')]);
  print([Words<int>([1, 2]) is Iterable<int>, Words<Object>([1]) is Iterable<int>, Words(['a', 'b']).join('-')]);
}
