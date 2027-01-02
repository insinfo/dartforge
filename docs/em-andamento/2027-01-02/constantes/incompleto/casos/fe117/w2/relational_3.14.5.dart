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
bool r17(Object? o) { if (o case == (true ? null : ((1).isEven))) return true; return false; }
bool r18(Object? o) { if (o case == (true ? null : (1.isEven))) return true; return false; }
bool r19(Object? o) { if (o case == (true ? null : ((1, 2).hashCode))) return true; return false; }
bool r20(Object? o) { if (o case == (true ? null : ('a'.isEmpty.hashCode))) return true; return false; }
bool r21(Object? o) { if (o case == (true ? null : ('a'.length.isEven))) return true; return false; }
bool r22(Object? o) { if (o case == (true ? null : ('a'.length.hashCode))) return true; return false; }
bool r23(Object? o) { if (o case == (true ? null : (s.length.isEven))) return true; return false; }
bool r24(Object? o) { if (o case == (true ? null : (identical(1, 2).hashCode))) return true; return false; }
bool r25(Object? o) { if (o case == (true ? null : (s!.isEmpty))) return true; return false; }
bool r26(Object? o) { if (o case == (true ? null : ((s!).isEmpty))) return true; return false; }
bool r27(Object? o) { if (o case == (true ? null : (#sym.hashCode))) return true; return false; }
bool r28(Object? o) { if (o case == (true ? null : ([1].isEmpty))) return true; return false; }
bool r29(Object? o) { if (o case == (true ? null : (const [1].isEmpty))) return true; return false; }
bool r30(Object? o) { if (o case == (true ? null : ((int).hashCode))) return true; return false; }
//
bool r32(Object? o) { if (o case == (true ? null : (id<int>.hashCode))) return true; return false; }
bool r33(Object? o) { if (o case == (true ? null : (li[0].isEven))) return true; return false; }
bool r34(Object? o) { if (o case == (true ? null : (li[0].bitLength))) return true; return false; }
bool r35(Object? o) { if (o case == (true ? null : ((li[0])))) return true; return false; }
bool r36(Object? o) { if (o case == (true ? null : (li[fin]))) return true; return false; }
bool r37(Object? o) { if (o case == (true ? null : (fin.isEven))) return true; return false; }
bool r38(Object? o) { if (o case == (true ? null : (fn.hashCode))) return true; return false; }
bool r39(Object? o) { if (o case == (true ? null : (C.sm.hashCode))) return true; return false; }
bool r40(Object? o) { if (o case == (true ? null : (C.sv.isEven))) return true; return false; }
bool r41(Object? o) { if (o case == (true ? null : (C.sf.isEven))) return true; return false; }
bool r42(Object? o) { if (o case == (true ? null : (C.sc.isEven))) return true; return false; }
bool r43(Object? o) { if (o case == (true ? null : (C.sf == 1))) return true; return false; }
bool r44(Object? o) { if (o case == (true ? null : (C.new.hashCode))) return true; return false; }
bool r45(Object? o) { if (o case == (true ? null : (null?.hashCode))) return true; return false; }
bool r46(Object? o) { if (o case == (true ? null : ('a'?.isEmpty))) return true; return false; }
bool r47(Object? o) { if (o case == (true ? null : (1.xg))) return true; return false; }
bool r48(Object? o) { if (o case == (true ? null : (X(1).xg))) return true; return false; }
bool r49(Object? o) { if (o case == (true ? null : (X(i).xg))) return true; return false; }
bool r50(Object? o) { if (o case == (true ? null : (X(fin).xg))) return true; return false; }
bool r51(Object? o) { if (o case == (true ? null : (E1(1).i))) return true; return false; }
bool r52(Object? o) { if (o case == (true ? null : (const E1(1).i))) return true; return false; }
bool r53(Object? o) { if (o case == (true ? null : (s..isEmpty))) return true; return false; }
bool r54(Object? o) { if (o case == (true ? null : ('a'..isEmpty))) return true; return false; }
bool r55(Object? o) { if (o case == (true ? null : (s..toUpperCase()))) return true; return false; }
bool r56(Object? o) { if (o case == (true ? null : (dyn..[0]))) return true; return false; }
bool r57(Object? o) { if (o case == (true ? null : (li..[0] = 1))) return true; return false; }
bool r58(Object? o) { if (o case == (true ? null : (C()..v))) return true; return false; }
bool r59(Object? o) { if (o case == (true ? null : (li.length..isEven))) return true; return false; }
bool r60(Object? o) { if (o case == (true ? null : (switch (1) { _ => fn(1) }))) return true; return false; }
bool r61(Object? o) { if (o case == (true ? null : (switch (1) { _ => fin }))) return true; return false; }
bool r62(Object? o) { if (o case == (true ? null : (switch (1) { var x => x }))) return true; return false; }
bool r63(Object? o) { if (o case == (true ? null : (switch (1) { var x => 1 }))) return true; return false; }
bool r64(Object? o) { if (o case == (true ? null : (switch (fin) { _ => 1 }))) return true; return false; }
bool r65(Object? o) { if (o case == (true ? null : (switch (1) { _ when fn(1) == 1 => 2, _ => 3 }))) return true; return false; }
bool r66(Object? o) { if (o case == (true ? null : (switch (1) { _ when b => 2, _ => 3 }))) return true; return false; }
bool r67(Object? o) { if (o case == (true ? null : (switch (1) { _ => C() }))) return true; return false; }
//
bool r69(Object? o) { if (o case == (true ? null : (switch (1) { const C(1) => 1, _ => 2 }))) return true; return false; }
//
//
//
//
//
//
//
//
bool r78(Object? o) { if (o case == (true ? null : (Never))) return true; return false; }
bool r79(Object? o) { if (o case == (true ? null : (dynamic))) return true; return false; }
//
bool r81(Object? o) { if (o case == (true ? null : (math.Random))) return true; return false; }
bool r82(Object? o) { if (o case == (true ? null : (math.Random()))) return true; return false; }
bool r83(Object? o) { if (o case == (true ? null : (math.Random.new))) return true; return false; }
bool r84(Object? o) { if (o case == (true ? null : (math.sqrt2))) return true; return false; }
bool r85(Object? o) { if (o case == (true ? null : (math.Point(1, 2)))) return true; return false; }
bool r86(Object? o) { if (o case == (true ? null : (const math.Point(1, 2)))) return true; return false; }
bool r87(Object? o) { if (o case == (true ? null : (math.Point<int>(1, 2)))) return true; return false; }
bool r88(Object? o) { if (o case == (true ? null : (v += 1))) return true; return false; }
bool r89(Object? o) { if (o case == (true ? null : (v ??= 1))) return true; return false; }
bool r90(Object? o) { if (o case == (true ? null : (C.sv = 1))) return true; return false; }
bool r91(Object? o) { if (o case == (true ? null : (C.sv++))) return true; return false; }
bool r92(Object? o) { if (o case == (true ? null : (li[0] = 1))) return true; return false; }
bool r93(Object? o) { if (o case == (true ? null : (li[0]++))) return true; return false; }
bool r94(Object? o) { if (o case == (true ? null : ((1, 2).$1 is int))) return true; return false; }
bool r95(Object? o) { if (o case == (true ? null : (s is List<int>))) return true; return false; }
bool r96(Object? o) { if (o case == (true ? null : (b ? 'a'.isEmpty : C.sf))) return true; return false; }
bool r97(Object? o) { if (o case == (true ? null : (b && 'a'.isEmpty))) return true; return false; }
bool r98(Object? o) { if (o case == (true ? null : (b && C().ig == 1))) return true; return false; }
bool r99(Object? o) { if (o case == (true ? null : ([if ('a'.isEmpty) 1]))) return true; return false; }
bool r100(Object? o) { if (o case == (true ? null : ([...'a'.codeUnits]))) return true; return false; }
bool r101(Object? o) { if (o case == (true ? null : ({1: 'a'.isEmpty}))) return true; return false; }
bool r102(Object? o) { if (o case == (true ? null : ({'a'.isEmpty: 1}))) return true; return false; }
bool r103(Object? o) { if (o case == (true ? null : (('a'.isEmpty, x: C.sg)))) return true; return false; }
bool r104(Object? o) { if (o case == (true ? null : ('${'a'.isEmpty} ${C.sv}'))) return true; return false; }
bool r105(Object? o) { if (o case == (true ? null : (C.f))) return true; return false; }
bool r106(Object? o) { if (o case == (true ? null : (const C.f()))) return true; return false; }
bool r107(Object? o) { if (o case == (true ? null : (A.new))) return true; return false; }
bool r108(Object? o) { if (o case == (true ? null : (AG.new))) return true; return false; }
bool r109(Object? o) { if (o case == (true ? null : (En.values))) return true; return false; }
bool r110(Object? o) { if (o case == (true ? null : (En.values.length))) return true; return false; }
bool r111(Object? o) { if (o case == (true ? null : (En.values[0]))) return true; return false; }
bool r112(Object? o) { if (o case == (true ? null : (En.a.name))) return true; return false; }
bool r113(Object? o) { if (o case == (true ? null : (En.a == En.b))) return true; return false; }
bool r114(Object? o) { if (o case == (true ? null : (fn(1).isEven))) return true; return false; }
bool r115(Object? o) { if (o case == (true ? null : (print))) return true; return false; }
bool r116(Object? o) { if (o case == (true ? null : (print(1)))) return true; return false; }
bool r117(Object? o) { if (o case == (true ? null : (Function.apply))) return true; return false; }
bool r118(Object? o) { if (o case == (true ? null : (Function.apply(fn, [1])))) return true; return false; }
bool r119(Object? o) { if (o case == (true ? null : (C.cc == C.cc))) return true; return false; }
bool r120(Object? o) { if (o case == (true ? null : (<T>(T x) => x))) return true; return false; }
//
bool r122(Object? o) { if (o case == (true ? null : (identical))) return true; return false; }
bool r123(Object? o) { if (o case == (true ? null : (math.max<int>))) return true; return false; }
bool r124(Object? o) { if (o case == (true ? null : (const String.fromEnvironment('a').length))) return true; return false; }
bool r125(Object? o) { if (o case == (true ? null : ('a' 'b'))) return true; return false; }
//
bool r127(Object? o) { if (o case == (true ? null : (~C().v))) return true; return false; }
bool r128(Object? o) { if (o case == (true ? null : (!'a'.isEmpty))) return true; return false; }
//
//
//
//
bool r133(Object? o) { if (o case == (true ? null : (const C() is C))) return true; return false; }
bool r134(Object? o) { if (o case == (true ? null : ([for (var x in li) if (x == 1) x]))) return true; return false; }
bool r135(Object? o) { if (o case == (true ? null : ([?1]))) return true; return false; }
bool r136(Object? o) { if (o case == (true ? null : (li!))) return true; return false; }
bool r137(Object? o) { if (o case == (true ? null : (C.sv!))) return true; return false; }
bool r138(Object? o) { if (o case == (true ? null : (C.sg!))) return true; return false; }
bool r139(Object? o) { if (o case == (true ? null : ((C.sv, C.sf)))) return true; return false; }
bool r140(Object? o) { if (o case == (true ? null : (M(C.sf)))) return true; return false; }
bool r141(Object? o) { if (o case == (true ? null : ([C.sf]))) return true; return false; }
//
//
//
void main() {}
