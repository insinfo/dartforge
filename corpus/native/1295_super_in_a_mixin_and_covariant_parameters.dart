// The member that `super` finds from a mixin depends on the class that applies it. That
// member may take less than the one of the `on` type, where the parameter is `covariant`:
// each call checks its arguments. N388.

import 'dart:collection';

class Put {
  void put(covariant Object? x) => print('Put $x');
  void named({covariant Object? x}) => print('Put $x');
  void kept(covariant Object? x) => print('Put $x');
  void typed<T>(covariant Object? x) => print('Put $T $x');
  void operator []=(covariant Object? i, covariant Object? v) => print('Put $i $v');
  Object? operator [](covariant Object? i) => 'Put $i';
  Object? operator +(covariant Object? x) => 'Put $x';
  Object? call(covariant Object? x) => 'Put $x';
  set written(covariant Object? x) => print('Put $x');
  Object? get written => 'Put';
  Object? field;
  set hidden(covariant Object? x) => print('Put $x');
}

class Ints extends Put {
  @override
  void put(covariant int x) => print('Ints ${x + 1}');
  @override
  void named({covariant int? x}) => print('Ints $x');
  // The keyword comes from the superclass.
  @override
  void kept(num x) => print('Ints $x');
  @override
  void typed<T>(covariant T x) => print('Ints $T $x');
  @override
  void operator []=(covariant int i, covariant List<int> v) => print('Ints $i $v');
  @override
  Object? operator [](covariant int i) => 'Ints $i';
  @override
  Object? operator +(covariant num x) => 'Ints $x';
  @override
  Object? call(covariant List<int> x) => 'Ints $x';
  @override
  List<int> get written => [];
  @override
  set written(covariant List<int> x) => print('Ints $x');
}

class Lists<T> extends Put {
  @override
  void put(covariant T x) => print('Lists $T $x');
  @override
  void named({covariant List<T>? x}) => print('Lists $T $x');
  @override
  void typed<S>(covariant List<S> x) => print('Lists $T $S $x');
}

class Fields extends Put {
  @override
  covariant List<int>? field;
  // The keyword comes from the superclass.
  @override
  List<int> hidden = [];
  @override
  covariant num? written = 0;
}

mixin Writes on Put {
  void test(Object? x) {
    attempt('put', () => super.put(x));
    attempt('named', () => super.named(x: x));
    attempt('nothing', () => super.named());
    attempt('kept', () => super.kept(x));
    attempt('typed', () => super.typed<int>(x));
    attempt('inferred', () => super.typed(x));
    attempt('[]=', () => super[x] = x);
    attempt('[]= value', () => super[0] = x);
    attempt('[]', () => print(super[x]));
    attempt('+', () => print(super + x));
    attempt('call', () => print(super(x)));
    attempt('written', () => super.written = x);
    attempt('field', () {
      super.field = x;
      print(super.field);
    });
    attempt('hidden', () => super.hidden = x);
    attempt('tear-off', () {
      final f = super.put;
      f(x);
    });
    print(field);
    print(written);
  }

  Future<void> later(Object? x) async {
    await null;
    attempt('later', () => super.put(x));
    try {
      super.put(x);
    } on TypeError {
      print('later rejected');
    }
  }

  Iterable<int> each(Object? x) sync* {
    yield 1;
    super.put(x);
    yield 2;
  }
}

class WithPut extends Put with Writes {}

class WithInts extends Ints with Writes {}

class WithLists<T> extends Lists<T> with Writes {}

class WithFields extends Fields with Writes {}

mixin class Over implements Put {
  @override
  void put(covariant num x) => print('Over $x');
  @override
  dynamic noSuchMethod(Invocation i) => 'nothing';
}

class Chain = Put with Over, Writes;

// A class of the program between the mixin and a class of the SDK.
class Numbers extends ListBase<Object?> {
  final List<Object?> all = [];
  @override
  int get length => all.length;
  @override
  set length(int n) => all.length = n;
  @override
  Object? operator [](int i) => all[i];
  @override
  void operator []=(int i, covariant num v) => all[i] = v;
  @override
  void add(covariant int v) => all.add(v);
}

mixin Adds on ListBase<Object?> {
  void lists(Object? x) {
    attempt('add', () => super.add(x));
    attempt('addAll', () => super.addAll([x]));
    print(length);
  }
}

class Listed extends Numbers with Adds {}

// A mixin with a type parameter: what its method takes was checked already.
mixin Same<T> on Lists<T> {
  void same(T x) => super.put(x);
}

class SameInts extends Lists<int> with Same<int> {}

// The superclass takes less than the `on` type without the keyword in the member found: the
// keyword is in the member that it overrides, or in an interface of the superclass.
mixin Narrow {
  void put(List<int> x) => print('Narrow $x');
  void named({covariant List<int>? x}) => print('Narrow $x');
  Object? operator +(List<int> x) => 'Narrow $x';
  void operator []=(List<int> i, Object? v) => print('Narrow $i $v');
  covariant List<int>? field;
}

class NarrowThenWrites extends Put with Narrow, Writes {}

class Plain {
  void put(List<int> x) => print('Plain $x');
}

class Generic<T> {
  void put(T x) => print('Generic $T $x');
}

abstract class Any {
  void put(covariant Object? x);
}

class PlainAny extends Plain implements Any {}

class GenericAny<T> extends Generic<T> implements Any {}

mixin Puts on Any {
  void puts(Object? x) {
    attempt('puts', () => super.put(x));
    attempt('puts tear-off', () {
      final f = super.put;
      f(x);
    });
  }
}

class PlainPuts extends PlainAny with Puts {}

class IntPuts extends GenericAny<int> with Puts {}

class ListPuts<T> extends GenericAny<List<T>> with Puts {}

// The interface is above the application: what `super` finds was resolved.
mixin Resolved on Plain {
  void resolved() => super.put([1]);
}

class PlainResolved extends Plain with Resolved {}

class AnyResolved extends PlainResolved implements Any {}

void attempt(String name, void Function() body) {
  try {
    body();
  } on TypeError {
    print('$name rejected');
  }
}

Future<void> main() async {
  for (final Object? x in [1, 'text', null, <int>[2], <String>[]]) {
    for (final Writes w in [
      WithPut(),
      WithInts(),
      WithLists<int>(),
      WithLists<Object?>(),
      WithFields(),
      Chain(),
      NarrowThenWrites(),
    ]) {
      print('${w is WithInts} ${w is WithFields} $x');
      w.test(x);
      await w.later(x);
      attempt('each', () => print(w.each(x).toList()));
    }
    Listed().lists(x);
    PlainPuts().puts(x);
    IntPuts().puts(x);
    ListPuts<int>().puts(x);
    ListPuts<Object?>().puts(x);
  }
  AnyResolved().resolved();
  SameInts().same(4);
  final Same<Object?> s = SameInts();
  attempt('same', () => s.same('text'));
}
