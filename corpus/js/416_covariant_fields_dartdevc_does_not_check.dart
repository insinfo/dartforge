// ddc-wrong: dartdevc 3.6.2 stores a value of the wrong type in a covariant field that comes from a mixin, and in a `covariant` field that a subclass declares again; the VM and dart2js throw `TypeError`
//
// These fields are covariant like the one of a generic class (415): the object
// may have them with a narrower type than the receiver shows.
mixin Mx<T> {
  T? _plain;
  late T _late;
  T? open;
  void inside(Object v) { final Mx<Object?> m = this; m._plain = v; }
}
class Direct<T> with Mx<T> {}
class Below<T> extends Direct<T> {}
class Fixed extends Object with Mx<int> {}
class Holder<X extends Mx<Object>> { Holder(this.x); X x; void put(Object v) { x._plain = v; } }
class A { final int n; A(this.n); }
class B extends A { B(super.n); }
class Base { covariant A _again = A(1); covariant A openAgain = A(1); }
class Narrow extends Base { @override B _again = B(2); @override B openAgain = B(2); }

@pragma('dart2js:never-inline') void plain(Direct<Object> g, Object v) { g._plain = v; }
@pragma('dart2js:never-inline') void late_(Direct<Object> g, Object v) { g._late = v; }
@pragma('dart2js:never-inline') void open(Direct<Object> g, Object v) { g.open = v; }
@pragma('dart2js:never-inline') void ifNull(Direct<Object> g, Object v) { g._plain ??= v; }
@pragma('dart2js:never-inline') void asMixin(Mx<Object> g, Object v) { g._plain = v; }
@pragma('dart2js:never-inline') void asMixinLate(Mx<Object> g, Object v) { g._late = v; }
@pragma('dart2js:never-inline') void add(Direct<num> g, num v) { g._plain = g._plain! + v; }
@pragma('dart2js:never-inline') void again(Base b, A a) { b._again = a; }
@pragma('dart2js:never-inline') void openAgain(Base b, A a) { b.openAgain = a; }

void t(String k, Object? Function() f) {
  try {
    print('$k ${f()}');
  } on TypeError {
    print('$k TypeError');
  }
}

void main() {
  for (final Object v in [2, 's']) {
    for (final make in [() => Direct<int>(), () => Below<int>()]) {
      t('plain', () { final g = make(); plain(g, v); return g._plain; });
      t('late', () { final g = make(); late_(g, v); return g._late; });
      t('open', () { final g = make(); open(g, v); return g.open; });
      t('if null', () { final g = make(); ifNull(g, v); return g._plain; });
      t('as the mixin', () { final g = make(); asMixin(g, v); return g._plain; });
      t('inside', () { final g = make(); g.inside(v); return g._plain; });
      t('holder', () { final g = make(); Holder<Mx<Object>>(g).put(v); return g._plain; });
    }
    t('fixed', () { final g = Fixed(); asMixin(g, v); return g._plain; });
    t('fixed, late', () { final g = Fixed(); asMixinLate(g, v); return g._late; });
    t('the same type', () { final g = Direct<Object>(); plain(g, v); return g._plain; });
  }
  t('add', () { final g = Direct<int>().._plain = 1; add(g, 2); return g._plain; });
  t('add, wrong', () { final g = Direct<int>().._plain = 1; add(g, 0.5); return g._plain; });
  for (final a in [B(3), A(4)]) {
    for (final make in [() => Base(), () => Narrow()]) {
      t('declared again', () { final b = make(); again(b, a); return b._again.n; });
      t('declared again, public', () { final b = make(); openAgain(b, a); return b.openAgain.n; });
    }
  }
}
