// Null-shorting ends at the parentheses: `(a?.b.c)!` checks the whole chain,
// which is `null` when `a` is, even though the last selector (`.c`) is not
// nullable. The same holds for the value of an assignment, a compound
// assignment, `??=` and an increment whose target is null-shorted
// (`(a?.x = 7)!`), and for an index link (`lo?[0]`). Without the
// parentheses, `a?.b!.c` stays inside the chain and does not throw.
class I { String name = 'inner'; String greet() => 'hi'; List<String> l = ['e']; }
class O { I inner = I(); int x = 0; I? maybe = I(); }
O? pick(int i) => i > 0 ? O() : null;
void t(String label, Object? Function() f) {
  try { print('$label ${f()}'); } catch (e) { print('$label throws'); }
}
void main() {
  for (final i in [0, 1]) {
    final O? o = pick(i);
    final List<O>? lo = i > 0 ? [O()] : null;
    t('prop$i', () => (o?.inner.name)!);
    t('call$i', () => (o?.inner.greet())!);
    t('assign$i', () => (o?.x = 7)!);
    t('compound$i', () => (o?.x += 1)!);
    t('ifnull$i', () => (o?.maybe ??= I())!);
    t('inc$i', () => (o?.x++)!);
    t('preinc$i', () => (++o?.x)!);
    t('index$i', () => (lo?[0].inner.name)!);
    t('inner-index$i', () => (o?.inner.l[0])!);
    t('bang-in-chain$i', () => o?.maybe!.name);
    t('chain-then-bang$i', () => (o?.maybe!.name)!);
    t('deep-assign$i', () => (o?.inner.name = 'w')!);
    final String? s = o?.inner.name;
    t('local$i', () => s!);
    t('len$i', () => (o?.inner.name)?.length);
  }
}
