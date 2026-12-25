// Static fields, methods and accessors of extensions and extension types, named
// with and without the extension, and their initializers.
extension Sx on String { static int n = make('n'); static final List<String> log = ['a$n']; static const k = 'k'; static String cat(String a, [String b = k]) => '$a$b$n'; static int Function(int) fn = (x) => x + n; static int make(String s) { print('make $s'); return s.length; } String deco() => cat(this) + k + '${log.length}'; void up() { n++; n += 2; fn = (x) => x * n; } static T id<T>(T x) => x; T own<T>(T x) => id(x); static int get gg => n * 2; static set gg(int v) { n = v; } static String str = '${cat("z")}-${gg}-${id<int>(3)}'; }
extension on int { static int priv = 4; int plus() => this + priv++; }
extension type T1(int v) { static int n = 1; static final T1 zero = T1(n); static const c = 5; int total() => v + n + c + zero.v; static int Function() cb = () => n; int viaCb() => cb(); static late int lz = init(); static int init() { print('init'); return 6; } }
extension Gx<T> on List<T> { static int cnt = 0; static Map<K, List<V>> mm<K, V>(K k, V v) => {k: [v]}; Map<int, List<T>> w() { cnt++; return mm(cnt, first); } static Type ty<Q>() => Q; Type tyT() => ty<T>(); Type tyL() => ty<List<T>>(); }
void main() {
  print('x'.deco()); 'x'.up(); print(Sx.fn(4)); print(Sx.n); print(Sx.cat('q', 'r')); print('p'.own(3.5)); Sx.gg = 11; print(Sx.gg); Sx.gg++; print(Sx.gg); print(Sx.str); print(Sx.k); final c = Sx.cat; print(c('m'));
  print(2.plus()); print(2.plus());
  print(T1(3).total()); T1.n = 8; print(T1(3).viaCb()); print(T1.lz); print(T1.lz); T1.cb = () => 99; print(T1.cb()); print(T1.cb.call());
  print([1.5].w() is Map<int, List<double>>); print(['a'].w()); print(Gx.cnt); print([1].tyT()); print(<num>[1].tyL()); final m = Gx.mm; print(m(1, 'a') is Map<int, List<String>>); print(Gx.mm<num, num>(1, 2) is Map<num, List<num>>);
}
