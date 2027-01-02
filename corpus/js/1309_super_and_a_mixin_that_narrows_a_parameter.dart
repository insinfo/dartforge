// ddc-wrong: dartdevc 3.6.2 and 3.14.5 do not check what the method of a mixin takes where the superclass has the parameter `covariant` (UP222), and in 3.6.2 `super.add` of a list jumps over the `add` of a mixin (UP228); the VM and dart2js are right.
// A mixin takes less than the superclass of its application, where the parameter is
// `covariant`. The `super` of the next mixin reaches it in that application, and the
// argument is checked there. JS365.

import 'dart:collection';

class Put {
  Put([this.n = 0]);
  Put.named({required this.n});
  final int n;
  void put(covariant Object? x) => print('Put $x');
  void many(Object? a, covariant Object? b, [covariant Object? c]) => print('Put $a $b $c');
  void named({covariant Object? x}) => print('Put $x');
  void typed<T>(T a, covariant Object? x) => print('Put $T $a $x');
  Object? operator [](covariant Object? i) => 'Put $i';
  Object? operator +(covariant Object? x) => 'Put $x';
  void operator []=(covariant Object? i, Object? v) => print('Put $i $v');
  void _own(covariant Object? x) => print('Put $x');
  Object? call(covariant Object? x) => 'Put $x';
  void calls(Object? x) => _own(x);
}

mixin Narrow {
  int count = 0;
  void put(List<int> x) => print('Narrow ${++count} $x');
  void many(Object? a, List<int> b, [List<int>? c]) => print('Narrow $a $b $c');
  void named({covariant List<int>? x}) => print('Narrow $x');
  void typed<T>(T a, List<int> x) => print('Narrow $T $a $x');
  Object? operator [](List<int> i) => 'Narrow $i';
  Object? operator +(List<int> x) => 'Narrow $x';
  void operator []=(List<int> i, Object? v) => print('Narrow $i $v');
  void _own(List<int> x) => print('Narrow $x');
  Object? call(List<int> x) => 'Narrow $x';
}

mixin Uses on Put {
  void uses(Object? x) {
    attempt('put', () => super.put(x));
    attempt('tear-off', () {
      final f = super.put;
      f(x);
    });
    attempt('many', () => super.many(x, [1]));
    attempt('many b', () => super.many(1, x));
    attempt('many c', () => super.many(1, [1], x));
    attempt('named', () => super.named(x: x));
    attempt('nothing', () => super.named());
    attempt('typed', () => super.typed<Object?>(1, x));
    attempt('[]', () => print(super[x]));
    attempt('+', () => print(super + x));
    attempt('[]=', () => super[x] = 1);
    attempt('_own', () => super._own(x));
    attempt('call', () => print(super(x)));
    attempt('closure', () {
      void Function() f() => () => super.put(x);
      f()();
    });
  }

  @override
  void put(covariant Object? x) {
    print('Uses');
    super.put(x);
  }

  Future<void> later(Object? x) async {
    await null;
    super.put(x);
  }
}

class First extends Put with Narrow, Uses {}

class Alias = Put with Narrow, Uses;

class Named extends Put with Narrow, Uses {
  Named(super.n);
  Named.other(int n) : super.named(n: n);
}

// Two copies of the mixin, each with its field.
class Twice extends Named with Narrow, Uses {
  Twice() : super(2);
}

// Another mixin between the two.
mixin Between on Put {
  @override
  void put(covariant Object? x) {
    print('Between');
    super.put(x);
  }
}

class Three extends Put with Narrow, Between, Uses {}

// The keyword is in an interface that a mixin adds.
class Plain {
  void plain(List<int> x) => print('Plain $x');
}

abstract class Any {
  void plain(covariant Object? x);
}

mixin Adds implements Any {}

mixin OnAny on Any {
  void onAny(Object? x) {
    attempt('plain', () => super.plain(x));
  }
}

class Added extends Plain with Adds, OnAny {}

// Fields and setters over a covariant field.
class Fields {
  covariant Object? field;
  covariant Object? written;
}

mixin NarrowFields {
  List<int> field = [0];
  List<int> get written => [-1];
  set written(List<int> x) => print('NarrowFields $x');
}

mixin Writes on Fields {
  void writes(Object? x) {
    attempt('field', () => super.field = x);
    attempt('written', () => super.written = x);
    print('${super.field} $field ${super.written} $written');
  }
}

class Written extends Fields with NarrowFields, Writes {}

class PlainFields {
  List<int> field = [0];
  List<int> get written => [-1];
  set written(List<int> x) => print('PlainFields $x');
}

abstract class AnyFields {
  abstract covariant Object? field;
  abstract covariant Object? written;
}

mixin AddsFields implements AnyFields {}

mixin WritesAny on AnyFields {
  void writes(Object? x) {
    attempt('field', () => super.field = x);
    attempt('written', () => super.written = x);
    print('${super.field} $field ${super.written} $written');
  }
}

class AddedFields extends PlainFields with AddsFields, WritesAny {}

// A member with the name of one of the SDK.
class Numbers extends ListBase<Object?> {
  final List<Object?> all = [];
  @override
  int get length => all.length;
  @override
  set length(int n) => all.length = n;
  @override
  Object? operator [](int i) => all[i];
  @override
  void operator []=(int i, Object? v) => all[i] = v;
  @override
  void add(covariant Object? v) => all.add(v);
}

mixin Ints {
  void add(int v) => print('Ints $v');
}

mixin Lists on Numbers {
  void lists(Object? x) {
    attempt('add', () => super.add(x));
    final List<Object?> a = this;
    attempt('add outside', () => a.add(x));
  }
}

class Listed extends Numbers with Ints, Lists {}

// The interface of the SDK comes after the mixin that uses `super`.
class Compared {
  int compareTo(covariant Object? x) => 0;
}

mixin ComparesInts {
  int compareTo(List<int> x) {
    print('ComparesInts $x');
    return 1;
  }
}

mixin UsesCompare on Compared {
  void compares(Object? x) {
    attempt('compareTo', () => print(super.compareTo(x)));
    final Object? me = this;
    attempt('compareTo outside', () => print((me as Comparable<Object?>).compareTo(x)));
  }
}

class Both extends Compared with ComparesInts, UsesCompare implements Comparable<List<int>> {}

// A field of a mixin with the name of one of `List`.
abstract class AnyFirst extends ListBase<num> {
  @override
  covariant num first = 0.5;
  @override
  int length = 1;
  @override
  num operator [](int i) => i;
  @override
  void operator []=(int i, num v) {}
}

mixin IntFirst {
  int first = 1;
}

mixin WritesFirst on AnyFirst {
  void writes(Object? x) {
    attempt('first', () => super.first = x is String ? 1.5 : x as int);
    print('$first ${super.first} ${(this as List<num>).first}');
    attempt('first outside', () => (this as List<num>).first = 2.5);
  }
}

class Firsts extends AnyFirst with IntFirst, WritesFirst {}

// Two copies of a field that the superclass makes covariant.
class AnyCount {
  covariant Object? count = 'AnyCount';
}

mixin IntCount {
  int count = 0;
}

mixin WritesCount on AnyCount {
  void writes(Object? x) {
    attempt('count', () => super.count = x);
    print('$count ${super.count}');
  }
}

class Counted extends AnyCount with IntCount {}

class CountedTwice extends Counted with IntCount, WritesCount {}

// A type parameter of the class.
mixin Typed<T> {
  void put(T x) => print('Typed $T $x');
}

class Generic<T> extends Put with Typed<List<T>>, Uses {}

void attempt(String name, void Function() body) {
  try {
    body();
  } on TypeError {
    print('$name rejected');
  }
}

Future<void> main() async {
  for (final Object? x in <Object?>['text', 1, null, <int>[2], <String>[]]) {
    for (final Uses u in <Uses>[
      First(),
      Alias(3),
      Named(4),
      Named.other(5),
      Twice(),
      Three(),
      Generic<int>(),
      Generic<Object?>(),
    ]) {
      print('${u.n} $x');
      u.uses(x);
      attempt('outside', () => u.put(x));
      attempt('_own outside', () => u.calls(x));
      try {
        await u.later(x);
      } on TypeError {
        print('later rejected');
      }
    }
    Added().onAny(x);
    Written().writes(x);
    AddedFields().writes(x);
    Listed().lists(x);
    Both().compares(x);
    Firsts().writes(x is List ? x.length + 2 : x);
    CountedTwice().writes(x);
  }
}
