// A `late` variable whose value is `null`, or the result of a `void` function, has a value: the initializer runs once, and again only after it threw.
int runs = 0;
void nothing() {
  runs++;
  print('nothing $runs');
}

void early(bool b) {
  print('early');
  if (b) return;
  print('late');
}

Null none() {
  print('none');
  return null;
}

dynamic any() {
  print('any');
  return null;
}

Object? maybe() {
  print('maybe');
  return null;
}

T as<T>(Object? v) {
  print('as');
  return v as T;
}

int count = 0;
Object? fails(String s) {
  print('fails $s');
  if (count++ < 2) throw 'thrown';
  return null;
}

void failsVoid(String s) {
  print('fails $s');
  if (count++ < 2) throw 'thrown';
}

late void topVoid = nothing();
late Null topNull = none();
late dynamic topAny = any();
late Object? topMaybe = maybe();
late var topVar = any();
late final void topFinalVoid = nothing();
late final topFinal = none();
late final Object? topFinalMaybe = maybe();
late Object? topFails = fails('top');
late final void topFinalFails = failsVoid('topFinal');
late final Object? topUnset;
late void topUnsetVoid;
void lazyPlain = nothing();
final void finalPlain = nothing();
Object? plainMaybe = maybe();

class S {
  static late void v = nothing();
  static late Null n = none();
  static late dynamic a = any();
  static late Object? m = maybe();
  static late final void fv = nothing();
  static late final f = none();
  static late Object? e = fails('static');
  static late final void fe = failsVoid('staticFinal');
  static void p = nothing();
  static late void u;
  static late final void fu;
}

class I<T> {
  late void v = nothing();
  late Null n = none();
  late dynamic a = any();
  late Object? m = maybe();
  late T t = as<T>(null);
  late final void fv = nothing();
  late final f = none();
  late final T ft = as<T>(null);
  late Object? e = fails('instance');
  late final void fe = failsVoid('instanceFinal');
  late void u;
  late final void fu;
  late final Object? fo;
  late T ut;
  late void _pv = nothing();
  late final void _pf = nothing();
  late final void _pu;
}

void t(String n, void Function() f) {
  try {
    f();
    print('$n ok');
  } catch (e) {
    print('$n threw ${e is Error ? e.runtimeType : e}');
  }
}

void twice(String n, Object? Function() f) {
  t(n, () {
    f();
    f();
  });
}

Object? o(void x) => x as dynamic == null;
void main() {
  twice('topVoid', () => o(topVoid));
  twice('topNull', () => topNull);
  twice('topAny', () => topAny);
  twice('topMaybe', () => topMaybe);
  twice('topVar', () => topVar);
  twice('topFinalVoid', () => o(topFinalVoid));
  twice('topFinal', () => topFinal);
  twice('topFinalMaybe', () => topFinalMaybe);
  twice('lazyPlain', () => o(lazyPlain));
  twice('finalPlain', () => o(finalPlain));
  twice('plainMaybe', () => plainMaybe);
  for (var k = 0; k < 4; k++) t('topFails', () => topFails);
  count = 0;
  for (var k = 0; k < 4; k++) t('topFinalFails', () => o(topFinalFails));
  count = 0;
  t('topUnset', () => topUnset);
  t('topUnsetVoid', () => o(topUnsetVoid));
  topUnset = maybe();
  topUnsetVoid = nothing();
  twice('topUnset', () => topUnset);
  twice('topUnsetVoid', () => o(topUnsetVoid));
  t('topUnset again', () => topUnset = 1);
  twice('S.v', () => o(S.v));
  twice('S.n', () => S.n);
  twice('S.a', () => S.a);
  twice('S.m', () => S.m);
  twice('S.fv', () => o(S.fv));
  twice('S.f', () => S.f);
  twice('S.p', () => o(S.p));
  for (var k = 0; k < 4; k++) t('S.e', () => S.e);
  count = 0;
  for (var k = 0; k < 4; k++) t('S.fe', () => o(S.fe));
  count = 0;
  t('S.u', () => o(S.u));
  S.u = nothing();
  t('S.u', () => o(S.u));
  t('S.fu', () => o(S.fu));
  S.fu = early(true);
  t('S.fu', () => o(S.fu));
  t('S.fu again', () => S.fu = early(false));
  final i = I<Object?>();
  twice('v', () => o(i.v));
  twice('n', () => i.n);
  twice('a', () => i.a);
  twice('m', () => i.m);
  twice('t', () => i.t);
  twice('fv', () => o(i.fv));
  twice('f', () => i.f);
  twice('ft', () => i.ft);
  twice('_pv', () => o(i._pv));
  twice('_pf', () => o(i._pf));
  for (var k = 0; k < 4; k++) t('e', () => i.e);
  count = 0;
  for (var k = 0; k < 4; k++) t('fe', () => o(i.fe));
  count = 0;
  t('u', () => o(i.u));
  i.u = nothing();
  t('u', () => o(i.u));
  t('fu', () => o(i.fu));
  i.fu = nothing();
  t('fu', () => o(i.fu));
  t('fu again', () => i.fu = early(true));
  t('fo', () => i.fo);
  i.fo = null;
  t('fo', () => i.fo);
  t('fo again', () => i.fo = null);
  t('ut', () => i.ut);
  i.ut = null;
  t('ut', () => i.ut);
  t('_pu', () => o(i._pu));
  i._pu = nothing();
  t('_pu', () => o(i._pu));
  t('_pu again', () => i._pu = nothing());
  late void lv = nothing();
  late Null ln = none();
  late dynamic la = any();
  late Object? lm = maybe();
  late var lx = none();
  late final void lfv = nothing();
  late final lf = none();
  late final Object? lfm = maybe();
  late Object? le = fails('local');
  late final void lfe = failsVoid('localFinal');
  twice('lv', () => o(lv));
  twice('ln', () => ln);
  twice('la', () => la);
  twice('lm', () => lm);
  twice('lx', () => lx);
  twice('lfv', () => o(lfv));
  twice('lf', () => lf);
  twice('lfm', () => lfm);
  for (var k = 0; k < 4; k++) t('le', () => le);
  count = 0;
  for (var k = 0; k < 4; k++) t('lfe', () => o(lfe));
  late void lu;
  late final void lfu;
  void set() {
    lu = nothing();
    lfu = early(true);
  }

  t('lu', () {
    if (count > 99) lu = 1;
    o(lu);
  });
  set();
  twice('lu', () => o(lu));
  twice('lfu', () => o(lfu));
  t('set', set);
  G<void>(nothing()).show();
  G<void>.late(() => nothing()).show2();
}

class G<T> {
  late T a;
  late final T b;
  late T c = f!();
  T Function()? f;
  G(T v) {
    a = v;
    b = v;
  }
  G.late(this.f);
  void show() {
    t('G', () {
      a;
      b;
      print('$a $b');
    });
  }

  void show2() {
    t('G2', () {
      c;
      c;
      print('$c');
    });
  }
}
