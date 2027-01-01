// A `dynamic` value written through the implicit `this` into a field that
// the class inherits with its type argument fixed (`IntBox extends
// Box<int>`), from a mixin application (`with M<int>`), from the `on` type
// of a mixin, and from a generic subclass (`Sub<U> extends Box<U>`): the
// value is converted to the field's type as the subclass sees it, and a
// wrong one throws, for private fields (stored without a setter) and public
// ones. The forms that were already right stay in the case: `this.x =`,
// `??=`, `super.x =`, a setter, `+=`, `++`, a cascade and a `for`-in
// variable (JS330).

class Acc {
  dynamic operator +(Object? o) => o;
}

class Box<T> {
  T? _last;
  T? last;
  late T _v;
  List<T> _items = [];
  set _relay(T? x) => _last = x;
}

class IntBox extends Box<int> {
  void implicitPriv(dynamic x) => _last = x;
  void implicitPub(dynamic x) => last = x;
  void listPriv(dynamic x) => _items = x;
  void closurePriv(dynamic x) => (() => _last = x)();
  void explicitPriv(dynamic x) => this._last = x;
  void ifNullPriv(dynamic x) => _last ??= x;
  void superPriv(dynamic x) => super._last = x;
  void setterPriv(dynamic x) => _relay = x;
  void cascadePriv(dynamic x) => this.._last = x;
  void forInPriv(List<dynamic> xs) {
    for (_last in xs) {}
  }

  void ownAdd(dynamic x) => _last = x;
}

class AccBox extends Box<Acc> {
  AccBox() {
    _v = Acc();
  }
  void plusPriv(dynamic x) => _v += x;
  void incPriv() => _v++;
}

mixin M<T> {
  T? _m;
}

class MI with M<int> {
  void mixinPriv(dynamic x) => _m = x;
}

mixin MO<U> on Box<U> {
  void onPriv(dynamic x) => _last = x;
}

class CO extends Box<int> with MO<int> {}

class Sub<U> extends Box<U> {
  void genericPriv(dynamic x) => _last = x;
}

void attempt(String what, void Function() f, Object? Function() read) {
  try {
    f();
    print('$what: stored ${read()}');
  } on TypeError {
    print('$what: TypeError');
  }
}

void main() {
  final i = IntBox();
  attempt('implicit private', () => i.implicitPriv('s'), () => i._last);
  final p = IntBox();
  attempt('implicit public', () => p.implicitPub('s'), () => p.last);
  final l = IntBox();
  attempt('list', () => l.listPriv(<Object>['s']), () => l._items);
  final c = IntBox();
  attempt('closure', () => c.closurePriv('s'), () => c._last);
  final m = MI();
  attempt('mixin', () => m.mixinPriv('s'), () => m._m);
  final o = CO();
  attempt('mixin on', () => o.onPriv('s'), () => o._last);
  final g = Sub<int>();
  attempt('generic subclass', () => g.genericPriv('s'), () => g._last);
  final e = IntBox();
  attempt('explicit this', () => e.explicitPriv('s'), () => e._last);
  final n = IntBox();
  attempt('??=', () => n.ifNullPriv('s'), () => n._last);
  final s = IntBox();
  attempt('super', () => s.superPriv('s'), () => s._last);
  final r = IntBox();
  attempt('setter', () => r.setterPriv('s'), () => r._last);
  final k = IntBox();
  attempt('cascade', () => k.cascadePriv('s'), () => k._last);
  final f = IntBox();
  attempt('for-in', () => f.forInPriv(<dynamic>['s']), () => f._last);
  final a = AccBox();
  attempt('+=', () => a.plusPriv('s'), () => a._v);
  final b = AccBox();
  attempt('++', () => b.incPriv(), () => b._v);
  final ok = IntBox();
  attempt('own type', () => ok.ownAdd(3), () => ok._last);
}
