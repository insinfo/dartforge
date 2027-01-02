// The function called through `.call` of a type variable, or read from an extension type and
// promoted, has the type that the program gives it: a generic argument is instantiated for
// its parameter, and the result has its type.
T id<T>(T x) => x;
typedef Take = int Function(int Function(int));
typedef Pick = R Function<R>(R Function(int));
int take(int Function(int) f) => f(42);
R pick<R>(R Function(int) f) => f(7);

class Callable {
  int call(int Function(int) f) => f(1);
}

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on TypeError {
    print('$name type error');
  }
}

int? nullAware<S extends Take?>(S f) => f?.call(id);
int call<S extends Take>(S f) => f.call(id);
int chained<S extends Take, U extends S>(U f) => f.call(id);
int asserted<S extends Take?>(S f) => f!.call(id);
int promoted<S extends Object?>(S f) => f is Take ? f.call(id) : 0;
int tested<S extends Take?>(S f) => f != null ? f.call(id) : 0;
int object<S extends Callable>(S f) => f.call(id) + f(id);
int? objectOf<S extends Callable?>(S f) => f?.call(id);
String generic<S extends Pick>(S f) => '${f.call(id)} ${f.call<num>(id)} ${f.call((x) => '$x')}';
int cascade<S extends Take>(S f) => (f..call(id)).call(id);
int torn<S extends Take>(S f) {
  final g = f.call;
  return g(id);
}

class Hold<S extends Take?> {
  Hold(this._f, this.open);
  final S _f;
  S open;
  int get first => _f != null ? _f.call(id) : 0;
  int? get second => open?.call(id);
}

extension type W(Take? _take) {
  Take get some => _take!;
  Take? get maybe => _take;
  int run() => _take != null ? _take(id) : 0;
  int early() {
    if (_take == null) return 0;
    return _take(id) + this._take(id);
  }

  int loop() {
    while (_take != null) {
      return _take(id);
    }
    return 0;
  }

  int got() => some(id) + this.some(id) + some.call(id);
  int forced() => maybe!(id);
  int? aware() => maybe?.call(id);
}

extension type V<S extends Take>(S rep) {
  int run() => rep(id);
  int call2() => rep.call(id) + this.rep.call(id);
}

extension type P<T>(T Function(int Function(int)) _make) {
  T run() => _make(id);
}

extension type G(Pick? _pick) {
  int run() => _pick != null ? _pick(id) : 0;
  String more() => _pick != null ? '${_pick<num>(id)} ${_pick((x) => '$x')}' : 'no';
}

extension type O(Object _o) {
  Object run() => _o is Take ? _o(id) : 'no';
  Object generic() => _o is Pick ? _o(id) : 'no';
  Object dynamicOne() => _o is Function ? _o(1) : 'no';
}

extension type I(Object? _o) {
  int run() {
    final o = _o;
    return o is Take ? o(id) : 0;
  }
}

void main() {
  t('null aware', () => [nullAware<Take?>(take), nullAware<Take?>(null)]);
  t('call', () => call<Take>(take));
  t('chained', () => chained<Take, Take>(take));
  t('asserted', () => asserted<Take?>(take));
  t('promoted', () => [promoted<Object?>(take), promoted<Object?>(1)]);
  t('tested', () => [tested<Take?>(take), tested<Take?>(null)]);
  t('object', () => object(Callable()));
  t('object of', () => [objectOf<Callable?>(Callable()), objectOf<Callable?>(null)]);
  t('generic', () => generic<Pick>(pick));
  t('cascade', () => cascade<Take>(take));
  t('torn', () => torn<Take>(take));
  final hold = Hold<Take?>(take, take);
  t('hold', () => [hold.first, hold.second]);
  t('hold none', () => [Hold<Take?>(null, null).first, Hold<Take?>(null, null).second]);
  t('run', () => [W(take).run(), W(null).run()]);
  t('early', () => [W(take).early(), W(null).early()]);
  t('loop', () => [W(take).loop(), W(null).loop()]);
  t('got', () => W(take).got());
  t('forced', () => W(take).forced());
  t('aware', () => [W(take).aware(), W(null).aware()]);
  t('outside', () => W(take)._take!(id));
  final w = W(take);
  t('local', () => w._take != null ? w._take(id) : 0);
  t('type variable', () => V<Take>(take).run() + V<Take>(take).call2());
  t('generic representation', () => P<int>((f) => f(3)).run());
  t('generic promoted', () => [G(pick).run(), G(null).run(), G(pick).more(), O(pick).generic()]);
  t('object promoted', () => [O(take).run(), O(1).run(), O((int x) => x + 1).dynamicOne()]);
  t('object local', () => [I(take).run(), I(null).run()]);
}
