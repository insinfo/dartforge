// The operator of a `dynamic` operand checks its argument, also when the compiler
// knows the value of the operand: no analysis compared the types.
class V {
  final int n;
  V(this.n);
  V operator +(V o) => V(n + o.n);
  bool operator <(V o) => n < o.n;
  String toString() => 'V($n)';
}

void t(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on TypeError catch (e) {
    print('$name: $e');
  } on NoSuchMethodError {
    print('$name: NoSuchMethodError');
  }
}

int one() => 1;
const int k = 7;

void main() {
  final int i = one();
  final double d = i + 0.5;
  final BigInt b = BigInt.from(i);
  final V v = V(i);
  final num n = i;
  const Object text = 'x';
  t('constant +', () => (1 as dynamic) + 'x');
  t('constant -', () => (1 as dynamic) - 'x');
  t('constant *', () => (k as dynamic) * 'x');
  t('constant /', () => (1 as dynamic) / 'x');
  t('constant ~/', () => (1 as dynamic) ~/ 'x');
  t('constant %', () => (1 as dynamic) % 'x');
  t('constant <', () => (1 as dynamic) < 'x');
  t('constant >=', () => (1 as dynamic) >= 'x');
  t('constant &', () => (1 as dynamic) & 1.5);
  t('constant <<', () => (1 as dynamic) << 'x');
  t('constant + null', () => (1 as dynamic) + null);
  t('double constant +', () => (1.5 as dynamic) + 'x');
  t('double constant &', () => (1.5 as dynamic) & 1);
  t('double constant |', () => (1.5 as dynamic) | d);
  t('double constant <<', () => (d as dynamic) << 1);
  t('int constant >>> double', () => (1 as dynamic) >>> d);
  t('double constant *', () => (1.5 as dynamic) * text);
  t('String constant +', () => ('a' as dynamic) + 1);
  t('String constant *', () => ('a' as dynamic) * 'x');
  t('int +', () => (i as dynamic) + 'x');
  t('int + double', () => (i as dynamic) + d);
  t('int * null', () => (i as dynamic) * null);
  t('double -', () => (d as dynamic) - 'x');
  t('num +', () => (n as dynamic) + 'x');
  t('BigInt +', () => (b as dynamic) + 1);
  t('BigInt <', () => (b as dynamic) < 1);
  t('BigInt << BigInt', () => (b as dynamic) << b);
  t('V +', () => (v as dynamic) + 1);
  t('V + V', () => (v as dynamic) + v);
  t('V <', () => (v as dynamic) < 'x');
  t('V >', () => (v as dynamic) > v);
  t('typed and then dynamic', () {
    final w = BigInt.two;
    return '${w + b} ${(w as dynamic) + 'x'}';
  });
  t('+=', () {
    dynamic x = 1;
    x += 'x';
    return x;
  });
  t('+= of a BigInt', () {
    dynamic x = b;
    x += 1;
    return x;
  });
  t('pattern', () => switch (b as dynamic) { > 0 => 'more', _ => 'other' });
  t('pattern of an int', () => switch (i as dynamic) { < 'x' => 'less', _ => 'other' });
  t('pattern of a V', () => switch (v as dynamic) { < 1 => 'less', _ => 'other' });
}
