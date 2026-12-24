// A direct write to a generic field checks the value against the type of the
// field in the object, which may be narrower than in the static type of the
// receiver (`G<Object> g = G<int>(1); g._w = 's'`). The SSA wrote it unchecked:
// a plain property, a `late` field, and a receiver that is `this` seen through a
// wider type. Only a write to `this`, and to an object made there with the same
// type, needs no check. The forms that dartdevc does not check are in 416.
class A { final int n; A(this.n); }
class B extends A { B(super.n); }
class G<T> {
  T _w; T? _n; late T _l; List<T> _xs;
  G(this._w) : _xs = <T>[];
  void put(T v) { _w = v; }
  void ignore(T v) {}
  bool same(T v) => true;
  G<T> operator +(T v) => this;
  int get size => _xs.length;
  void asSelf(Object v) { final G<Object?> g = this; g._w = v; }
  void asSelfLate(Object v) { final G<Object?> g = this; g._l = v; }
  void asSelfCast(Object v) { (this as G<Object?>)._w = v; }
  void asSelfIncrement(Object v) { final G<Object?> g = this; g._n ??= v; }
}
class H extends G<int> { H() : super(1); void own(int v) { _w = v; _l = v; } int get l => _l; int get w => _w; }
class K { A _a = A(0); void take(covariant A a) { _a = a; } void takeOnly(covariant A a) {} set over(covariant A a) { _a = a; } }
class L extends K { @override void take(B a) { _a = a; } @override void takeOnly(B a) {} @override set over(B a) { _a = a; } }
class P<T> { T _v; P(this._v); }
class Q<T extends num> extends P<T> { Q(super.v); }
class F<T> { void Function(T)? _f; T Function()? _g; Map<String, T>? _m; }
class Holder<X extends G<Object>> { Holder(this.x); X x; void put(Object v) => x._w = v; void putLate(Object v) => x._l = v; }
@pragma('dart2js:never-inline') void late_(G<Object> g, Object v) { g._l = v; }
@pragma('dart2js:never-inline') void param<X extends G<Object>>(X x, Object v) { x._w = v; }
@pragma('dart2js:never-inline') void nullable(G<Object>? g, Object v) { g?._w = v; }
@pragma('dart2js:never-inline') void ifNull(G<Object> g, Object v) { g._n ??= v; }
@pragma('dart2js:never-inline') void cascade(G<Object> g, Object v) { g.._w = v.._n = v; }
@pragma('dart2js:never-inline') void promoted(Object g, Object v) { if (g is G<Object>) g._w = v; }
@pragma('dart2js:never-inline') void promotedParam<X extends Object>(X g, Object v) { if (g is G<Object>) g._w = v; }
@pragma('dart2js:never-inline') Object madeHere(Object v) { final g = G<Object>(1); g._w = v; return g._w; }
@pragma('dart2js:never-inline') Object madeHereWider(Object v) { final G<Object> g = G<int>(1); g._w = v; return g._w; }
int count = 0;
Object noisy(Object v) { count++; return v; }
G<Object> noisyG(G<Object> g) { count += 10; return g; }
@pragma('dart2js:never-inline') void put(G<Object> g, Object v) => g.put(v);
@pragma('dart2js:never-inline') void ignore(G<Object> g, Object v) => g.ignore(v);
@pragma('dart2js:never-inline') bool same(G<Object> g, Object v) => g.same(v);
@pragma('dart2js:never-inline') void plus(G<Object> g, Object v) { g + v; }
@pragma('dart2js:never-inline') void take(K k, A a) => k.take(a);
@pragma('dart2js:never-inline') void takeOnly(K k, A a) => k.takeOnly(a);
@pragma('dart2js:never-inline') void over(K k, A a) { k.over = a; }
@pragma('dart2js:never-inline') void sub(P<num> p, num v) { p._v = v; }
@pragma('dart2js:never-inline') void subQ(Q<num> p, num v) { p._v = v; }
@pragma('dart2js:never-inline') void order(G<Object> g, Object v) { noisyG(g)._w = noisy(v); }
@pragma('dart2js:never-inline') Object value(G<Object> g, Object v) => g._w = v;
@pragma('dart2js:never-inline') Object after(G<Object> g, Object v) { g._w = v; return g._w; }
@pragma('dart2js:never-inline') void loop(List<G<Object>> l, Object v) { for (var i = 0; i < l.length; i++) { l[i]._w = v; } }
@pragma('dart2js:never-inline') void nested(G<G<Object>> g, Object v) { g._w._w = v; }
@pragma('dart2js:never-inline') void map(F<Object> f, Map<String, Object> m) { f._m = m; }
@pragma('dart2js:never-inline') void fun(F<Object> f, Object Function() g) { f._g = g; }
@pragma('dart2js:never-inline') void dead(G<Object> g, Object v) { g._w = v; g._w = 1; }
void t(String k, Object? Function() f) { count = 0; try { print('$k ${f()} $count'); } on TypeError { print('$k TypeError $count'); } catch (e) { print('$k other $count'); } }
void main() {
  for (final Object v in [2, 's']) {
    t('put', () { final g = G<int>(1); put(g, v); return g._w; });
    t('ignore', () { ignore(G<int>(1), v); return 'ok'; });
    t('same', () => same(G<int>(1), v));
    t('plus', () { plus(G<int>(1), v); return 'ok'; });
    t('as self', () { final g = G<int>(1); g.asSelf(v); return g._w; });
    t('as self, late', () { final g = G<int>(1); g.asSelfLate(v); return g._l; });
    t('as self, cast', () { final g = G<int>(1); g.asSelfCast(v); return g._w; });
    t('as self, if null', () { final g = G<int>(1); g.asSelfIncrement(v); return g._n; });
    t('order', () { final g = G<int>(1); order(g, v); return g._w; });
    t('value', () => value(G<int>(1), v));
    t('after', () => after(G<int>(1), v));
    t('loop', () { final l = [G<Object>(0), G<int>(1)]; try { loop(l, v); } finally { print(l.map((g) => g._w).join(',')); } return 'ok'; });
    t('nested', () { final g = G<G<Object>>(G<int>(1)); nested(g, v); return g._w._w; });
    t('dead', () { dead(G<int>(1), v); return 'ok'; });
    t('made here', () => madeHere(v));
    t('made here, wider', () => madeHereWider(v));
    t('late', () { late_(G<int>(1), v); return 'ok'; });
    t('type parameter', () { final g = G<int>(1); param(g, v); return g._w; });
    t('nullable', () { nullable(G<int>(1), v); return 'ok'; });
    t('if null', () { ifNull(G<int>(1), v); return 'ok'; });
    t('cascade', () { cascade(G<int>(1), v); return 'ok'; });
    t('promoted', () { promoted(G<int>(1), v); return 'ok'; });
    t('promoted parameter', () { promotedParam<Object>(G<int>(1), v); return 'ok'; });
    t('holder', () { Holder<G<Object>>(G<int>(1)).put(v); return 'ok'; });
    t('holder, late', () { Holder<G<Object>>(G<int>(1)).putLate(v); return 'ok'; });
  }
  for (final a in [B(3), A(4)]) {
    t('take', () { final k = L(); take(k, a); return k._a.n; });
    t('take only', () { takeOnly(L(), a); return 'ok'; });
    t('take, base', () { final k = K(); take(k, a); return k._a.n; });
    t('over', () { final k = L(); over(k, a); return k._a.n; });
  }
  t('sub', () { final p = P<int>(1); sub(p, 2.5); return p._v; });
  t('sub q', () { final p = Q<int>(1); subQ(p, 2.5); return p._v; });
  t('map', () { map(F<int>(), <String, Object>{}); return 'ok'; });
  t('map ok', () { map(F<int>(), <String, int>{}); return 'ok'; });
  t('fun', () { fun(F<int>(), () => 's'); return 'ok'; });
  t('fun ok', () { fun(F<int>(), () => 3); return 'ok'; });
  t('own', () { final h = H(); h.own(5); return '${h.w} ${h.l}'; });
}
