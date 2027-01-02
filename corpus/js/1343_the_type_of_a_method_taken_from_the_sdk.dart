// The function of a method of the SDK takes `Object?` where the type parameter of the class
// makes the parameter covariant: a list of `int` seen as a list of `num` gives a function
// that is a `void Function(num)`, and the method checks the value. So does a method of the
// program that implements the one of the SDK from a superclass. JS379.

import 'dart:collection';
import 'dart:typed_data';

String kinds(dynamic f) => [
  f is void Function(Object?),
  f is void Function(num),
  f is Function(int, int),
  f is Function(int, Object?),
  f is Function(Object?, Object?),
].map((b) => b ? 'y' : 'n').join();

void attempt(String name, void Function() body) {
  try {
    body();
    print('$name done');
  } on TypeError {
    print('$name TypeError');
  } on UnsupportedError {
    print('$name UnsupportedError');
  }
}

class Values<E> {
  void add(E value) => print('add $value');
}

class IntValues extends Values<int> implements List<int> {
  @override
  dynamic noSuchMethod(Invocation i) => 'nothing';
}

class Plain {
  void add(int value) => print('add $value');
  void insert(int i, int value) => print('insert $i $value');
  int indexOf(Object? x, [int start = 0]) => 7;
}

class PlainList extends Plain implements List<int> {
  @override
  dynamic noSuchMethod(Invocation i) => 'nothing';
}

class PlainBelow extends PlainList {}

void main() {
  final List<num> numbers = <int>[1];
  final dynamic add = numbers.add;
  final void Function(num) taken = (numbers.add as dynamic) as void Function(num);
  taken(2);
  print(numbers);
  attempt('taken', () => taken(1.5));
  attempt('dynamic', () => (numbers as dynamic).add('text'));
  attempt('function', () => add('text'));
  attempt('insert', () => (numbers.insert as dynamic)(0, 'text'));
  print(numbers);

  final lists = <List<num>>[
    numbers,
    const <int>[1],
    List<int>.filled(2, 0),
    Uint8List(2),
    UnmodifiableListView<int>([1]),
  ];
  for (final l in lists) {
    print([kinds(l.add), kinds(l.addAll), kinds(l.insert), kinds(l.remove), kinds(l.indexOf)]);
    print(l.fillRange is void Function(int, int, [Object?]));
  }
  for (final Set<num> s in [<int>{1}, HashSet<int>(), SplayTreeSet<int>()]) {
    print([kinds(s.add), kinds(s.addAll), kinds(s.remove)]);
  }
  for (final Map<num, num> m in [<int, int>{1: 1}, HashMap<int, int>()]) {
    print([kinds(m.putIfAbsent), kinds(m.addAll), kinds(m.remove)]);
  }
  for (final Queue<num> q in [Queue<int>(), ListQueue<int>()]) {
    print([kinds(q.add), kinds(q.addFirst)]);
  }
  final Comparable<num> one = 1;
  print([kinds(one.compareTo), kinds('a'.compareTo), kinds(<int>[1].followedBy)]);

  for (final List<num> l in [IntValues(), PlainList(), PlainBelow()]) {
    print([kinds(l.add), kinds(l.insert), kinds(l.indexOf)]);
    attempt('inherited', () => l.add(1.5));
    attempt('inherited dynamic', () => (l as dynamic).add('text'));
    attempt('inherited function', () => (l.add as dynamic)('text'));
  }
}
