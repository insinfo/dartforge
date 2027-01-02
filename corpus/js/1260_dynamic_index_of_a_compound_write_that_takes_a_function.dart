// A `dynamic` index of `a[i] op= v` is not torn off: an object with a `call`
// method is refused where the operator takes a function.
class Key {
  int call() => 4;
}

class ReadsFunction {
  int operator [](int Function() k) {
    final Object it = k;
    print('[] ${it is Key}');
    return 10;
  }

  void operator []=(Object? k, int v) => print('[]= ${k is Key} $v');
}

class WritesFunction {
  int operator [](Object? k) {
    print('[] ${k is Key}');
    return 10;
  }

  void operator []=(int Function() k, int v) {
    final Object it = k;
    print('[]= ${it is Key} $v');
  }
}

void step(void Function() f) {
  try {
    f();
  } on TypeError {
    print('TypeError');
  }
}

void test(dynamic i) {
  final r = ReadsFunction();
  step(() => r[i] += 1);
  step(() {
    r[i]++;
  });
  final w = WritesFunction();
  step(() => print(w[i] += 1));
  step(() {
    w[i]++;
  });
}

void main() {
  test(Key());
  test(Key().call);
}
