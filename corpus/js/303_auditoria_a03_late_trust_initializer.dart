// Attacks `late_field_read` with `@pragma('dart2js:late:trust')`: the trusted
// read is `recv[store]` alone, but a late field WITH an initializer keeps
// `null` in its storage until the getter runs the initializer. Reading it
// first through the trusted path would give null instead of the value.

int inits = 0;

int compute(int n) {
  inits++;
  return n * 10;
}

class T {
  final int base;
  T(this.base);

  @pragma('dart2js:late:trust')
  late final int a = compute(base);

  @pragma('dart2js:late:trust')
  late int b = compute(base + 1);

  @pragma('dart2js:late:trust')
  late int? n = null;

  @pragma('dart2js:late:trust')
  late String s = 'init-$base';

  int readA() => a; // from `this`
  int sum() => a + b; // from `this`, twice
}

class U {
  @pragma('dart2js:late:trust')
  late final List<int> items = <int>[1, 2, 3];
  int count() => items.length;
}

void main() {
  final t = T(4);
  print(t.readA());
  print(t.sum());
  print(t.a); // other receiver (single target)
  print(t.b);
  print(t.n);
  print(t.s);
  t.b = 7;
  print(t.b);
  final t2 = T(1);
  print(t2.b); // first read through a non-this receiver
  print(t2.s.length);
  print(U().count());
  print(U().items.length);
  print('inits=$inits');
}
