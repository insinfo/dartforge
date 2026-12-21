// late_field_read with @pragma('dart2js:late:trust'): the read becomes
// `recv[store]` without regard to whether the field has an INITIALIZER, so a
// trusted `late x = init` (and `late final`) may read the empty store
// instead of running the initializer. Also: a trusted field read through
// `super.x`, and from a non-`this` receiver. Every read here is of an
// initialized field (no undefined behaviour under trust).

int inits = 0;

int compute() {
  inits++;
  return 40 + inits;
}

int? computeNull() {
  inits += 100;
  return null;
}

class T1 {
  @pragma('dart2js:late:trust')
  late int withInit = compute();

  @pragma('dart2js:late:trust')
  late final int finalInit = compute();

  @pragma('dart2js:late:trust')
  late int assigned;

  @pragma('dart2js:late:trust')
  late int? nullableInit = computeNull();

  @pragma('dart2js:late:trust')
  late final String _privateInit = 'p${compute()}';

  int read() => withInit + finalInit + finalInit;
  String readPrivate() => _privateInit;
}

class T2 extends T1 {
  T2() {
    assigned = 9;
  }
  int viaSuper() => super.assigned;
  int viaSuperInit() => super.withInit;
}

class G<T> {
  @pragma('dart2js:late:trust')
  late T value;
  @pragma('dart2js:late:trust')
  late T lazy = make();
  T Function() make;
  G(this.make);
}

void main() {
  final t = T1();
  print(['withInit', t.withInit, inits]);
  print(['withInitAgain', t.withInit, inits]);
  print(['finalInit', t.finalInit, t.finalInit, inits]);
  print(['read', t.read(), inits]);
  final t2 = T1();
  print(['read2', t2.read(), inits]);
  print(['nullableInit', t.nullableInit, t.nullableInit, inits]);
  print(['private', t.readPrivate(), t.readPrivate(), inits]);
  t.withInit = 7;
  print(['reset', t.withInit, t.read()]);
  t.assigned = 5;
  print(['assigned', t.assigned]);
  t.assigned = 6;
  print(['reassigned', t.assigned]);

  final s = T2();
  print(['super', s.viaSuper(), s.viaSuperInit(), inits]);

  final g = G<int?>(() {
    inits += 1000;
    return null;
  });
  g.value = null;
  print(['generic', g.value, g.lazy, g.lazy, inits]);
  final g2 = G<String>(() => 'made');
  g2.value = 'v';
  print(['generic2', g2.value, g2.lazy]);
}
