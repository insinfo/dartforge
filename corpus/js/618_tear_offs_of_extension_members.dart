// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// prod-list-class: 38, 39: dart2js cannot be the reference, because it names type parameters as dartdevc does and then calls a method that it did not write.
// Tear-offs of extension members in loops, generic and instantiated, with
// optional parameters, on nullable and function receivers; two tear-offs are
// never equal.
class Pair<A, B> { final A a; final B b; Pair(this.a, this.b); }
extension X<T> on List<T> {
  Type t0() => T;
  Map<K, T> tag<K>(K k, {int n = 3, T? or}) { print('tag $K $T $k $or $n'); return {k: isEmpty ? or as T : first}; }
  String opt(int a, [int b = 5, String? c]) => '$a $b $c ${this.length} $T';
  List<T> Function() get maker => () => <T>[...this];
  set add0(T v) => add(v);
  X2 call2() => X2(length);
}
class X2 { final int n; X2(this.n); }
extension Two<T> on Pair<T, T> { Type t() => T; bool isT(Object? o) => o is T; }
extension Nul<T extends Object> on T? { bool Function() get isN => () => this == null; Type nn() => T; String s() => '$this $T'; }
extension Fn<R, A> on R Function(A) { Type r() => R; Type a() => A; R ap(A x) => this(x); }
extension Sx on String { int sx(int x) => x; }
final l0 = [1];
// A member of a generic extension type: the function keeps the type arguments
// and the receiver, which is evaluated once, when the member is read.
extension type Sig<T>._(List<Object?> _cell) {
  T call() => _cell.first as T;
  Type arg([int n = 1]) => n == 1 ? T : Null;
}
class Holder<T> {
  int reads = 0;
  List<Object?> cell;
  Holder(this.cell);
  Sig<T> get value { reads++; return Sig<T>._(cell); }
  T Function() get read => value.call;
  Type Function() get arg => value.arg;
}
R run<R>(R Function() f) { print(R); return f(); }
int side = 0;
List<int> next() { side++; return List.filled(side, side); }
void main() {
  print('a'.sx == 'a'.sx); final sx = 'a'.sx; print(sx == sx); print(l0.t0 == l0.t0);
  final fs = <Function>[];
  for (var i = 0; i < 3; i++) { fs.add([i, i].opt); fs.add(next().t0); }
  for (final f in fs) { print(f is String Function(int) ? f(1) : f()); }
  print(side);
  var l = [1, 2]; final o = l.opt; l = [9]; print(o(7, 8, 'z'));
  final num Function(int) q = (x) => x + 1; print(q.r()); print(q.a()); final ap = q.ap; print(ap(3));
  final g = <int>[4].tag; print(g.runtimeType); print(g('a')); print(g<Object>('b', n: 9) is Map<Object, int>);
  final Map<String, int> Function(String) h = <int>[5].tag; print(h('x') is Map<String, int>); print(h.runtimeType);
  final gi = <int>[6].tag<double>; print(gi.runtimeType); print(gi(1.5, or: 2));
  final p = Pair<int, double>(1, 2.5); print(p.t()); print(p.t.runtimeType); final pt = p.isT; print(pt('s')); print(pt(3));
  final e = Pair<num, num>(1, 2); print(Two<Object>(e).t()); final te = Two<Object>(e).t; print(te());
  int? z; print(z.isN()); print(z.nn()); final zs = z.s; z = 4; print(zs()); print(z.s());
  List<int>? ln; print(ln?.opt); ln = [1]; final lo = ln?.opt; print(lo!(2));
  print(<int>[1].maker().runtimeType); final mk = <num>[1].maker; print(mk().runtimeType);
  [1, 2, 3].map(q.ap).forEach(print);
  dynamic d = <int>[1]; print(X<int>(d).t0()); print(X<int>(d).opt(1)); final df = X<int>(d).opt; d = 3; print(df(2));
  final ho = Holder<int>([1]); final rd = ho.read, ar = ho.arg; ho.cell = [2];
  print('${rd()} ${rd()} ${ar()} ${ho.reads}'); print(run(ho.value.call)); print(rd.runtimeType);
  final bad = Holder<int>(['s']).read; try { print(bad().isEven); } catch (e) { print(e is TypeError); }
}
