// The index of `a[i] op= v` when it is `dynamic`: `[]` and `[]=` may take
// different types, and each one converts it. The conversion of `[]=` is that of
// an argument, before the read, unless the value of the assignment is used.
final log = <String>[];
class N {
  int operator [](num i) { log.add('read $i'); return 1; }
  void operator []=(int i, int v) => log.add('write $i $v');
}
class Q {
  int? operator [](num i) { log.add('read $i'); return null; }
  void operator []=(int i, int? v) => log.add('write $i $v');
}
class W {
  int operator [](int i) { log.add('read $i'); return 1; }
  void operator []=(num i, int v) => log.add('write $i $v');
}
class D {
  int operator [](dynamic i) { log.add('read $i'); return 1; }
  void operator []=(int i, int v) => log.add('write $i $v');
}
class G<K> {
  int? operator [](Object? i) { log.add('read $i'); return null; }
  void operator []=(K i, int? v) => log.add('write $i $v');
}
extension type X(String s) {
  int operator [](num i) => 1;
  void operator []=(int i, int v) => log.add('write $i $v');
}
extension E on bool {
  int operator [](num i) => 1;
  void operator []=(int i, int v) => log.add('write $i $v');
}
class S extends N {
  void eff(dynamic d) { super[d] += rhs(); }
  int val(dynamic d) => super[d] += rhs();
}
int rhs() { log.add('rhs'); return 5; }
dynamic ix(dynamic d) { log.add('index'); return d; }
N rn(N n) { log.add('recv'); return n; }
void t(String n, void Function() f) {
  log.clear();
  try { f(); } on TypeError { log.add('TypeError'); } catch (e) { log.add('other error'); }
  print('$n: ${log.join(', ')}');
}
void use(Object? o) => log.add('value $o');
void main() {
  for (final dynamic d in <dynamic>[1, 1.5, 'x']) {
    final n = N(), q = Q(), w = W(), s = S();
    N? m = DateTime.now().year > 0 ? n : null;
    t('effect $d', () { rn(n)[ix(d)] += rhs(); });
    t('value $d', () { use(rn(n)[ix(d)] += rhs()); });
    t('post effect $d', () { rn(n)[ix(d)]++; });
    t('post value $d', () { use(rn(n)[ix(d)]++); });
    t('pre value $d', () { use(++rn(n)[ix(d)]); });
    t('null effect $d', () { q[ix(d)] ??= rhs(); });
    t('null value $d', () { use(q[ix(d)] ??= rhs()); });
    t('null aware $d', () { m?[ix(d)] += rhs(); });
    t('null aware value $d', () { use(m?[ix(d)] += rhs()); });
    t('cascade $d', () { use((n..[ix(d)] += rhs()) == n); });
    t('narrow read $d', () { w[ix(d)] += rhs(); });
    t('super effect $d', () { s.eff(d); });
    t('super value $d', () { use(s.val(d)); });
    t('dynamic read $d', () { D()[d] += rhs(); });
    t('generic $d', () { G<int>()[ix(d)] ??= rhs(); });
    t('generic value $d', () { use(G<int>()[ix(d)] ??= rhs()); });
    t('extension type $d', () { X('a')[ix(d)] += rhs(); });
    t('extension type value $d', () { use(X('a')[ix(d)] += rhs()); });
    t('dynamic read value $d', () { use(D()[ix(d)]++); });
    t('extension $d', () { true[ix(d)] += rhs(); });
    t('explicit extension $d', () { use(E(true)[ix(d)]++); });
    t('loop $d', () { for (var i = 0; i < 1; n[ix(d)]++, i++) {} });
    t('map $d', () { final m = <num, int>{1: 1, 1.5: 1}; m[d] = (m[d] ?? 0) + 1; m[ix(d)] ??= rhs(); log.add('$m'); });
    t('map write $d', () { final Map<int, int> m = {}; m[ix(d)] ??= rhs(); log.add('$m'); });
    t('list $d', () { final l = <num>[1, 2, 3]; l[ix(d)] += rhs(); log.add('$l'); });
    t('variable $d', () { final dynamic v = d; n[v] += rhs(); });
  }
}
