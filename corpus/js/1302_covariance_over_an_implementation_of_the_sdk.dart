// ddc-wrong: dartdevc 3.6.2 and 3.14.5 stop at the covariance check of a generic method whose parameter has its type variable (UP221), and a class that only checks the argument of `==` checks `null` too (UP223); the VM and dart2js are right.
// A method that the class inherits from the SDK, with a parameter that only an interface
// of the program makes covariant: the class checks it before the method runs, through
// any of its types, and the torn-off method has the type of what the class checks. JS359.
import 'dart:collection';

abstract class Checked {
  bool contains(covariant Object? x);
  Iterable<int> followedBy(covariant Object? other);
  String join([covariant Object? separator]);
  Iterable<int> where(covariant Object? test);
  Iterable<int> take(covariant num count);
  T fold<T>(T first, covariant Object? combine);
}

class Ints extends IterableBase<int> implements Checked {
  @override
  Iterator<int> get iterator => [1, 2].iterator;
}

abstract class CheckedAdd {
  void add(covariant Object? x);
  void insert(covariant Object? at, covariant Object? x);
  bool remove(covariant Object? x);
}

class Numbers with ListMixin<int> implements CheckedAdd {
  final List<int> all = [1];

  @override
  int get length => all.length;

  @override
  set length(int n) => all.length = n;

  @override
  int operator [](int i) => all[i];

  @override
  void operator []=(int i, int v) => all[i] = v;

  @override
  void add(int x) => all.add(x);
}

/// Inherits the one that checks.
class More extends Ints {}

/// Calls the one of the superclass.
class Last extends More {
  String up(Object? x) {
    final dynamic f = super.join;
    return '${super.join('+')} ${f(x)}';
  }
}

/// `==` takes `null` before the check.
abstract class Equal {
  @override
  bool operator ==(covariant Duration other);
}

class Second extends Duration implements Equal {
  Second() : super(seconds: 1);
}

/// Has its own.
class Own extends Ints {
  @override
  String join([Object? separator]) => 'own ${separator is String}';
}

/// Nothing to check.
class Free extends IterableBase<int> {
  @override
  Iterator<int> get iterator => [1, 2].iterator;
}

void attempt(String name, Object? Function() body) {
  try {
    print('$name ${body()}');
  } on TypeError {
    print('$name rejected');
  }
}

void main() {
  bool above(int x) => x > 1;
  final values = <Object?>[null, 'a', 1, <int>[3], <String>['b'], above];
  for (final Checked c in [Ints(), More(), Own()]) {
    for (final Object? x in values) {
      attempt('join', () => c.join(x));
      attempt('followedBy', () => c.followedBy(x));
      attempt('where', () => c.where(x));
      attempt('contains', () => c.contains(x));
    }
    attempt('take', () => c.take(1));
    attempt('take', () => c.take(1.5));
    attempt('fold', () => c.fold<int>(1, (int a, int b) => a + b));
    attempt('fold', () => c.fold<int>(1, 2));
    final Iterable<int> i = c as Iterable<int>;
    attempt('iterable', () => [i.join('-'), i.where(above), i.followedBy([5])]);
    attempt('dynamic', () => (c as dynamic).join(3));
    print([
      c.join is String Function([Object?]),
      c.followedBy is Iterable<int> Function(Object?),
      c.take is Iterable<int> Function(Object?),
      i.take is Iterable<int> Function(Object?),
    ]);
  }
  final n = Numbers();
  final CheckedAdd a = n;
  attempt('add', () => (n..add(4)).length);
  attempt('add', () {
    a.add('x');
    return n;
  });
  attempt('insert', () {
    a.insert(0, 7);
    return n;
  });
  attempt('insert', () {
    a.insert('0', 7);
    return n;
  });
  attempt('insert', () {
    a.insert(0, 'x');
    return n;
  });
  attempt('remove', () => [a.remove('x'), a.remove(7), n]);
  attempt('super', () => Last().up('-'));
  attempt('super', () => Last().up(1));
  final Second? none = n.isEmpty ? Second() : null;
  final Object second = Second();
  print([second == none, second == Second(), second == 1, Second() == none]);
  final Iterable<int> free = Free();
  print([free.join('-'), free.take is Iterable<int> Function(Object?)]);
}
