import 'dart:async' deferred as d show Future, Completer, Zone;
import 'dart:math' as math;
const dynamic dyn = 'a'; const s = 'a'; const i = 3; const li = [1]; const b = true; const String? ns = null;
final fin = 1; int v = 0; int get g => 1; int fn(int x) => x; T id<T>(T x) => x;
class C { const C([this.v = 0]); C.plain() : v = 0; const factory C.f() = C; factory C.nf() => C(); final int v; int get ig => 1;
  static int sm() => 1; static final sf = 1; static int sv = 1; static int get sg => 1; static const sc = 1; static const cc = C(); }
class M { const M([this.o]); final Object? o; }
class G<T> { const G(); } typedef A = C; typedef AG = G<int>;
extension type const E1(int i) {} extension type E2(int i) {}
enum En { a, b }
extension X on int { static const xc = 1; static int xs() => 1; int get xg => 1; }
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
Object c18() => const M(true ? null : (1.isEven));
Object c19() => const M(true ? null : ((1, 2).hashCode));
//
//
//
//
Object c24() => const M(true ? null : (identical(1, 2).hashCode));
Object c25() => const M(true ? null : (s!.isEmpty));
//
Object c27() => const M(true ? null : (#sym.hashCode));
Object c28() => const M(true ? null : ([1].isEmpty));
Object c29() => const M(true ? null : (const [1].isEmpty));
//
//
Object c32() => const M(true ? null : (id<int>.hashCode));
//
//
Object c35() => const M(true ? null : ((li[0])));
//
//
//
//
//
//
//
Object c43() => const M(true ? null : (C.sf == 1));
Object c44() => const M(true ? null : (C.new.hashCode));
Object c45() => const M(true ? null : (null?.hashCode));
Object c46() => const M(true ? null : ('a'?.isEmpty));
Object c47() => const M(true ? null : (1.xg));
//
//
//
Object c51() => const M(true ? null : (E1(1).i));
Object c52() => const M(true ? null : (const E1(1).i));
Object c53() => const M(true ? null : (s..isEmpty));
Object c54() => const M(true ? null : ('a'..isEmpty));
//
Object c56() => const M(true ? null : (dyn..[0]));
//
Object c58() => const M(true ? null : (C()..v));
Object c59() => const M(true ? null : (li.length..isEven));
//
//
//
Object c63() => const M(true ? null : (switch (1) { var x => 1 }));
//
//
Object c66() => const M(true ? null : (switch (1) { _ when b => 2, _ => 3 }));
Object c67() => const M(true ? null : (switch (1) { _ => C() }));
Object c68() => const M(true ? null : (switch (1) { _ => const C(dyn) }));
Object c69() => const M(true ? null : (switch (1) { const C(1) => 1, _ => 2 }));
//
//
//
//
//
//
//
//
Object c78() => const M(true ? null : (Never));
Object c79() => const M(true ? null : (dynamic));
//
Object c81() => const M(true ? null : (math.Random));
//
Object c83() => const M(true ? null : (math.Random.new));
Object c84() => const M(true ? null : (math.sqrt2));
Object c85() => const M(true ? null : (math.Point(1, 2)));
Object c86() => const M(true ? null : (const math.Point(1, 2)));
Object c87() => const M(true ? null : (math.Point<int>(1, 2)));
//
//
//
Object c91() => const M(true ? null : (C.sv++));
//
Object c93() => const M(true ? null : (li[0]++));
Object c94() => const M(true ? null : ((1, 2).$1 is int));
Object c95() => const M(true ? null : (s is List<int>));
Object c96() => const M(true ? null : (b ? 'a'.isEmpty : C.sf));
Object c97() => const M(true ? null : (b && 'a'.isEmpty));
Object c98() => const M(true ? null : (b && C().ig == 1));
Object c99() => const M(true ? null : ([if ('a'.isEmpty) 1]));
Object c100() => const M(true ? null : ([...'a'.codeUnits]));
Object c101() => const M(true ? null : ({1: 'a'.isEmpty}));
Object c102() => const M(true ? null : ({'a'.isEmpty: 1}));
Object c103() => const M(true ? null : (('a'.isEmpty, x: C.sg)));
Object c104() => const M(true ? null : ('${'a'.isEmpty} ${C.sv}'));
Object c105() => const M(true ? null : (C.f));
Object c106() => const M(true ? null : (const C.f()));
Object c107() => const M(true ? null : (A.new));
Object c108() => const M(true ? null : (AG.new));
Object c109() => const M(true ? null : (En.values));
Object c110() => const M(true ? null : (En.values.length));
Object c111() => const M(true ? null : (En.values[0]));
//
Object c113() => const M(true ? null : (En.a == En.b));
//
Object c115() => const M(true ? null : (print));
//
Object c117() => const M(true ? null : (Function.apply));
//
Object c119() => const M(true ? null : (C.cc == C.cc));
//
//
Object c122() => const M(true ? null : (identical));
Object c123() => const M(true ? null : (math.max<int>));
Object c124() => const M(true ? null : (const String.fromEnvironment('a').length));
Object c125() => const M(true ? null : ('a' 'b'));
//
Object c127() => const M(true ? null : (~C().v));
Object c128() => const M(true ? null : (!'a'.isEmpty));
//
//
//
//
Object c133() => const M(true ? null : (const C() is C));
//
Object c135() => const M(true ? null : ([?1]));
Object c136() => const M(true ? null : (li!));
Object c137() => const M(true ? null : (C.sv!));
Object c138() => const M(true ? null : (C.sg!));
Object c139() => const M(true ? null : ((C.sv, C.sf)));
Object c140() => const M(true ? null : (M(C.sf)));
Object c141() => const M(true ? null : ([C.sf]));
Object c142() => const M(true ? null : (const [C.sf]));
Object c143() => const M(true ? null : (const M('a'.isEmpty)));
//
void main() {}
