// `this.v` in a constructor of an extension type has the type of the representation:
// a dynamic call checks it, and the type of the tear-off tells it.
extension type E<T extends num>(T v) {
  E.of(this.v);
  E.named({required this.v});
  E.list(T x) : v = x;
  factory E.made(T x) => E(x);
}

extension type I(int i) {
  I.of(this.i);
  I.and(this.i, String s);
  const I.constant(this.i);
}

extension type F(int Function(String) f) {
  F.of(this.f);
}

extension type N._(int? n) {
  N(this.n);
  N.zero([this.n]);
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

void main() {
  final tearOffs = <String, dynamic>{
    'E.of': E.of,
    'E.list': E.list,
    'E.made': E.made,
    'E<int>.of': E<int>.of,
    'I.of': I.of,
    'I.constant': I.constant,
    'N': N.new,
    'N.zero': N.zero,
  };
  tearOffs.forEach((name, f) {
    print('$name ${f.runtimeType}');
    t('$name 1', () => f(1));
    t('$name text', () => f('x'));
    t('$name null', () => f(null));
  });
  print((E.named).runtimeType);
  print((I.and).runtimeType);
  print((F.of).runtimeType);
  final dynamic text = 'x';
  t('E.of of a dynamic', () => E<int>.of(text));
  t('E.named of a dynamic', () => E<int>.named(v: text));
  t('I.of of a dynamic', () => I.of(text));
  t('I.and of a dynamic', () => I.and(text, 'a'));
  t('F.of of a dynamic', () => F.of(text));
  t('N of a dynamic', () => N(text));
  I Function(int) f = I.of;
  print(f(3).i + 1);
  print(I.of(4).i.isEven);
  print(F.of((s) => s.length).f('four'));
}
