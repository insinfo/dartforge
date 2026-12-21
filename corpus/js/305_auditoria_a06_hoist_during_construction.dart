// Attacks the hoisting of final fields of `this` (`const t$hf0_ = this.x`)
// and its premise "all initializer lists run before any body": a method that
// reads a final field twice is called from a superclass constructor body,
// from a field initializer of a late field, and from a constructor body
// itself. Also: a method body whose first statements throw before the
// reads, and a method whose hoisted field is read in a loop and in a
// closure.

final List<String> log = <String>[];

class Data {
  int n;
  Data(this.n);
}

class A {
  A() {
    log.add('A body sees ${describe()}');
  }
  String describe() => 'A';
}

class B extends A {
  final int k;
  final Data d;
  final String s = 'init';
  B(this.k) : d = Data(k * 2) {
    log.add('B body sees ${describe()}');
  }

  @override
  String describe() {
    // reads k, d and s twice each
    final a = k + k;
    final b = d.n + d.n;
    return '$a/$b/$s$s';
  }

  late final String lazy = describe();

  int loop() {
    var sum = 0;
    for (var i = 0; i < 3; i++) {
      sum += k + d.n;
    }
    final f = () => k + d.n; // closure keeps this.x
    return sum + f() + k;
  }

  int guarded(bool fail) {
    if (fail) throw StateError('early');
    return k + k + d.n + d.n;
  }

  // `d` is final but its contents change between the two reads: the hoisted
  // value is the same object, so `d.n` must still be re-read.
  int mutateBetween() {
    final first = d.n;
    d.n = 100;
    return first * 1000 + d.n + k + k;
  }
}

class C2 extends B {
  final int extra;
  C2(int k, this.extra) : super(k);
  @override
  String describe() => '${super.describe()}+${extra + extra}';
}

void main() {
  final b = B(3);
  print(log.join(' | '));
  log.clear();
  print(b.lazy);
  print(b.loop());
  try {
    b.guarded(true);
  } on StateError {
    print('StateError');
  }
  print(b.guarded(false));
  print(b.mutateBetween());
  final c = C2(5, 7);
  print(log.join(' | '));
  print(c.describe());
}
