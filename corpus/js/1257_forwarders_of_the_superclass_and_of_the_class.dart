// What the superclass passes to `noSuchMethod` stays, with its default values and its
// checks, while the declaration of the class has the same type; and the first declaration
// is that of the first supertype of the class.
abstract class Checked {
  String g([covariant String x]);
}

abstract class Same {
  String g([String x]);
}

abstract class Plain<T> {
  String g([T x]);
}

mixin Nsm {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

// The same class in every form of what the superclass passes on.
class P1 with Nsm implements Same {}

class C1 extends P1 implements Checked {}

class P2 with Nsm implements Plain<String> {}

class C2 extends P2 implements Checked {}

class P3 with Nsm {
  String g([String x]);
}

class C3 extends P3 implements Checked {}

class P4<T> with Nsm {
  String g([T x]);
}

class C4 extends P4<String> implements Checked {}

class P5<T> with Nsm implements Plain<T> {}

class C5 extends P5<String> implements Checked {}

abstract class Q6 implements Same {}

class P6 extends Q6 with Nsm {}

class C6 extends P6 implements Checked {}

class P7 with Nsm implements Same, Plain<String> {}

class C7 extends P7 implements Checked {}

abstract class Mid<T> implements Plain<T> {}

class P8 with Nsm implements Mid<String> {}

class C8 extends P8 implements Checked {}

class P9 with Nsm implements Plain<String> {}

class C9 extends P9 {}

// Two supertypes in an order that is not the one of the program.
abstract class B {
  String s([String n = 'b']);
}

abstract class A {
  String s([String n = 'a']);
}

class AThenB implements A, B {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

class BThenA implements B, A {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

void main() {
  final List<dynamic> objects = [C1(), C2(), C3(), C4(), C5(), C6(), C7(), C8(), C9()];
  for (final (i, o) in objects.indexed) {
    String tried(Object? Function() f) {
      try {
        return '${f()}';
      } on TypeError {
        return 'rejected';
      }
    }

    print('C${i + 1} ${tried(() => o.g())} ${tried(() => o.g(null))} '
        '${o.g is String Function([Object?])} ${o.g is String Function([String?])}');
  }
  print([AThenB().s(), BThenA().s()]);
}
