// The members that patterns read once: a getter and the one that overrides it
// are one read; a member of an extension is one read for each list of type
// arguments. An assignment writes captured, `late` and `async` variables only
// after the whole pattern has matched.
class A {
  int get x {
    print('A.x');
    return 1;
  }
}

class B extends A {
  @override
  int get x {
    print('B.x');
    return 2;
  }
}

class P<T> {
  final T v;
  P(this.v);
}

class Q<T> extends P<T> {
  Q(super.v);
}

extension X<T> on P<T> {
  T get value {
    print('value $T');
    return v;
  }
}

extension type E<T>(T r) {
  T get twice {
    print('twice $T');
    return r;
  }
}

String overridden(Object o) => switch (o) {
      B(x: 5) => 'b5',
      A(x: 4) => 'a4',
      B(x: 3) => 'b3',
      A(x: 1) => 'a1',
      _ => '-',
    };

String extensions(P<int> p) => switch (p) {
      Q<int>(value: 1) => 'q1',
      P<int>(value: 2) => 'p2',
      P<num>(value: 3) => 'n3',
      Q(value: 4) => 'q4',
      P(value: 6) => 'p6',
      _ => '-',
    };

String types(E<int> e) => switch (e) {
      E<int>(twice: 1) => 'one',
      E<num>(twice: 2) => 'two',
      E<int>(twice: 3) => 'three',
      _ => '-',
    };

Future<void> later() async {
  var a = 1, b = 'b';
  try {
    (a, [b, _]) = (await Future.value(2), ['c']);
  } catch (_) {
    print('async $a $b');
  }
  (a, [b, _]) = (await Future.value(3), ['c', 'd']);
  print('async $a $b');
}

void main() async {
  print(overridden(A()));
  print(overridden(B()));
  print(extensions(Q(5)));
  print(extensions(P(6)));
  print(types(E(3)));
  var captured = 0;
  void show(String s) => print('$s $captured');
  late int late_;
  late final int once;
  try {
    (captured, late_, [_]) = (1, 2, []);
  } catch (_) {
    show('captured');
  }
  try {
    print(late_);
  } catch (_) {
    print('late not written');
  }
  (captured, late_, once) = (3, 4, 5);
  show('$late_ $once');
  double d = 0;
  int? n;
  (d, n) = (1.5, null);
  print('$d $n');
  final r = (captured, d) = (7, 8.5);
  print('$r $captured $d');
  await later();
}
