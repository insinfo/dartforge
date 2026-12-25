// Object, relational and record patterns whose members come from an extension
// or an extension type.
class P<T> { final T v; P(this.v); T m(T x) => x; }
extension X<T> on P<T> { Type get t => T; T get vv => v; bool operator <(Object o) { print('< $T $o'); return true; } bool operator >=(P<Object?> o) => false; String g() => 'g$T'; }
extension Any on Object? { bool operator >(int o) { print('any > $o $this'); return o == 1; } }
extension type E<T>(T r) { Type get t => T; bool operator <(int x) { print('E< $T $x'); return x > 3; } T get twice => r; String say() => 'say $T $r'; }
extension type F<T>(List<T> l) implements E<List<T>> { int get len => l.length; T operator <=(int x) => l[x]; }
sealed class Sh {} class Ci extends Sh { final int r; Ci(this.r); } class Sq extends Sh { final int s; Sq(this.s); }
extension Ar on Sh { int get area => switch (this) { Ci(:final r) => 3 * r * r, Sq(:var s) => s * s }; }
extension type Id(int v) { bool get even => v.isEven; }
extension Rec on (int, {String $01, int a}) { int get $3 => 33; int get b => 44; }
int n = 0; P<int> mk() { n++; return P<int>(n); }
void main() {
  for (final Object? Function() f in [() => switch (U(2)) { < 0 => true, _ => false }, () => switch (U(2) as dynamic) { < 0 => true, _ => false }]) { try { print(f()); } on TypeError { print('type error'); } }
  if (mk() case P(:var t, vv: > 0 && var w, g: var tear)) print('$t $w ${tear()}');
  print(n);
  if (P<num>(1) case < 3) print('lt'); if (P<num>(1) case P<num>() && < 'q') print('lt2');
  switch (P(1)) { case >= const Q(): print('no'); case P(vv: 2): print('no2'); case P(vv: 1): print('one'); }
  if (('a', 2) case (> 1, > 1)) print('rec no'); else print('rec stop'); if ([null, 3] case [> 1, _]) print('null ok');
  if (E<num>(5) case E(:var t, r: num q, :var twice, say: var s)) print('$t $q $twice ${s()}');
  if (E(5) case < 3 || < 4) print('or'); if (F<int>([1, 2]) case F(:var len, :var t, l: [var a, ...]) && < 9) print('$len $t $a');
  print([Ci(2), Sq(3)].map((s) => s.area)); print([for (final Sh(:area) in [Ci(1), Sq(5)]) area]);
  print(switch (Id(4)) { Id(even: true, v: > 3) => 'big even', Id(even: true) => 'even', Id() => 'odd' });
  final r = (1, $01: 'one', a: 2); print(r.$01); print(r.$3); print(r.b);
  final (k, :$01, :a) = (1, $01: "z", a: 2); print("$k ${$01} $a"); if (r case (int(:var isEven), $01: var s1, a: _)) print("$isEven $s1"); if (r case Object(:var hashCode)) print(hashCode == r.hashCode);
}
class Q implements P<int> { const Q(); int get v => 0; int m(int x) => x; }
class U { final int v; U(this.v); dynamic operator <(Object rhs) => v; }
