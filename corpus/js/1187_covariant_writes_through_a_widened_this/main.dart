// A covariant field written through `this` seen with wider type arguments:
// a getter that returns `this`, the same getter inside a closure, a cast of
// `this`, and a local holding `this`. Each write checks the value, for a
// public field and for a private one (JS309).

import 'dart:async';

class Pub<T> {
  T? last;
  Pub<Object?> get self => this;
  void viaGetter(Object v) { self.last = v; }
  void Function(Object) closure() => (v) { self.last = v; };
  Future<void> viaCast(Object v) async { (this as Pub<Object?>).last = v; }
  void viaLocal(Object v) { final Pub<Object?> me = this; me.last = v; }
  void viaThis(T v) { this.last = v; last = v; }
}

class Priv<T> {
  T? _last;
  Priv<Object?> get self => this;
  void viaGetter(Object v) { self._last = v; }
  void Function(Object) closure() => (v) { self._last = v; };
  Future<void> viaCast(Object v) async { (this as Priv<Object?>)._last = v; }
  void viaLocal(Object v) { final Priv<Object?> me = this; me._last = v; }
  void viaThis(T v) { this._last = v; _last = v; }
  T? get last => _last;
}

Future<void> attempt(String what, FutureOr<void> Function() f) async {
  try {
    await f();
    print('$what: stored');
  } on TypeError {
    print('$what: TypeError');
  }
}

Future<void> main() async {
  await attempt('pub getter', () => Pub<int>().viaGetter('s'));
  await attempt('pub closure', () => Pub<int>().closure()('s'));
  await attempt('pub cast', () => Pub<int>().viaCast('s'));
  await attempt('pub local', () => Pub<int>().viaLocal('s'));
  final p = Pub<int>()..viaThis(3);
  print('pub this: ${p.last}');
  await attempt('priv getter', () => Priv<int>().viaGetter('s'));
  await attempt('priv closure', () => Priv<int>().closure()('s'));
  await attempt('priv cast', () => Priv<int>().viaCast('s'));
  await attempt('priv local', () => Priv<int>().viaLocal('s'));
  final q = Priv<int>()..viaThis(4);
  print('priv this: ${q.last}');
}
