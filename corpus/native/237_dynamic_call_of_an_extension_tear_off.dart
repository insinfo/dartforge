// The tear-off of an extension member takes the type arguments of the call and
// checks them and the arguments, as a tear-off of a method does.
extension E on int {
  int twice(int x) => this * 2 + x;
  String kind<T extends num>(T x) => '$T $x';
  int opt([int y = 5, double z = 1]) => this + y;
  List<T> many<T>(List<T> l) => l;
}

extension G<S> on List<S> {
  String both<T>(T x, [S? s]) => '$S $T $x $s';
  S put(S x) => x;
  Type get s => S;
  Type own() => S;
}

extension type W<S>(List<S> l) {
  String both<T>(T x, [S? s]) => '$S $T $x $s';
  S put(S x) => x;
}

extension B<S extends num> on List<S> {
  R f<R extends S>(R r) => r;
}

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NSM');
  } catch (e) {
    print('$name ${'$e'.split('\n').first}');
  }
}

void inside<X>(List<X> l, X x) {
  final a = l.both, b = l.put, w = W<X>(l).both, p = W<X>(l).put, o = l.own;
  dynamic da = a, db = b, dw = w, dp = p;
  t('own', () => o());
  t('typed', () => a<int>(1));
  t('typed2', () => w<int>(1));
  t('put', () => b(x));
  t('put w', () => p(x));
  t('dyn', () => da<int>(1, x));
  t('dyn none', () => da(1, x));
  t('dyn bad', () => da<int>('a'));
  t('dyn bad s', () => da(1, #a));
  t('dyn put bad', () => db(#a));
  t('dyn w', () => dw<int>(1, x));
  t('dyn w bad', () => dw<int>('a'));
  t('dyn w bad s', () => dw(1, #a));
  t('dyn w put', () => dp(#a));
  print(a.runtimeType);
  print(b.runtimeType);
  print(w.runtimeType);
  print(p.runtimeType);
}

void main() {
  inside<String>(['z'], 'k');
  inside<num>([1.5], 3);
  inside<Object>([], 1);
  dynamic tw = 1.twice, k = 1.kind, o = 1.opt, m = 1.many, f = <int>[1].f;
  t('twice bad', () => tw('x'));
  t('twice', () => tw(3));
  t('kind', () => k<double>(1.5));
  t('kind none', () => k(1.5));
  t('kind bound', () => k<String>('a'));
  t('kind bad', () => k<int>(1.5));
  t('kind bad none', () => k('s'));
  t('opt', () => o());
  t('opt1', () => o(1));
  t('opt bad', () => o('a'));
  t('opt bad2', () => o(1, 2));
  t('opt 2', () => o(1, 2.5));
  t('many', () => m<int>(<int>[1]));
  t('many bad', () => m<int>(<num>[1]));
  t('f', () => f<int>(1));
  t('f bad', () => f<double>(1.0));
  final T Function<T extends num>(T)? z = null;
  print(z);
  print(1.kind.runtimeType);
  print(<int>[1].f.runtimeType);
  print(1.twice == 1.twice);
  final l = [1];
  print(l.put == l.put);
  final String Function(int) inst = 1.kind;
  print(inst(2));
  print(inst.runtimeType);
}
