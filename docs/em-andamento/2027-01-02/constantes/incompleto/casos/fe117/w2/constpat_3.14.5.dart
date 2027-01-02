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
bool r18(Object? o) { if (o case const (true ? null : (1.isEven))) return true; return false; }
bool r19(Object? o) { if (o case const (true ? null : ((1, 2).hashCode))) return true; return false; }
//
//
//
//
bool r24(Object? o) { if (o case const (true ? null : (identical(1, 2).hashCode))) return true; return false; }
bool r25(Object? o) { if (o case const (true ? null : (s!.isEmpty))) return true; return false; }
//
bool r27(Object? o) { if (o case const (true ? null : (#sym.hashCode))) return true; return false; }
bool r28(Object? o) { if (o case const (true ? null : ([1].isEmpty))) return true; return false; }
bool r29(Object? o) { if (o case const (true ? null : (const [1].isEmpty))) return true; return false; }
//
//
bool r32(Object? o) { if (o case const (true ? null : (id<int>.hashCode))) return true; return false; }
//
//
bool r35(Object? o) { if (o case const (true ? null : ((li[0])))) return true; return false; }
//
//
//
//
//
//
//
bool r43(Object? o) { if (o case const (true ? null : (C.sf == 1))) return true; return false; }
bool r44(Object? o) { if (o case const (true ? null : (C.new.hashCode))) return true; return false; }
bool r45(Object? o) { if (o case const (true ? null : (null?.hashCode))) return true; return false; }
bool r46(Object? o) { if (o case const (true ? null : ('a'?.isEmpty))) return true; return false; }
bool r47(Object? o) { if (o case const (true ? null : (1.xg))) return true; return false; }
//
//
//
bool r51(Object? o) { if (o case const (true ? null : (E1(1).i))) return true; return false; }
bool r52(Object? o) { if (o case const (true ? null : (const E1(1).i))) return true; return false; }
bool r53(Object? o) { if (o case const (true ? null : (s..isEmpty))) return true; return false; }
bool r54(Object? o) { if (o case const (true ? null : ('a'..isEmpty))) return true; return false; }
//
bool r56(Object? o) { if (o case const (true ? null : (dyn..[0]))) return true; return false; }
//
bool r58(Object? o) { if (o case const (true ? null : (C()..v))) return true; return false; }
bool r59(Object? o) { if (o case const (true ? null : (li.length..isEven))) return true; return false; }
//
//
//
bool r63(Object? o) { if (o case const (true ? null : (switch (1) { var x => 1 }))) return true; return false; }
//
//
bool r66(Object? o) { if (o case const (true ? null : (switch (1) { _ when b => 2, _ => 3 }))) return true; return false; }
bool r67(Object? o) { if (o case const (true ? null : (switch (1) { _ => C() }))) return true; return false; }
//
bool r69(Object? o) { if (o case const (true ? null : (switch (1) { const C(1) => 1, _ => 2 }))) return true; return false; }
//
//
//
//
//
//
//
//
bool r78(Object? o) { if (o case const (true ? null : (Never))) return true; return false; }
bool r79(Object? o) { if (o case const (true ? null : (dynamic))) return true; return false; }
//
bool r81(Object? o) { if (o case const (true ? null : (math.Random))) return true; return false; }
//
bool r83(Object? o) { if (o case const (true ? null : (math.Random.new))) return true; return false; }
bool r84(Object? o) { if (o case const (true ? null : (math.sqrt2))) return true; return false; }
bool r85(Object? o) { if (o case const (true ? null : (math.Point(1, 2)))) return true; return false; }
bool r86(Object? o) { if (o case const (true ? null : (const math.Point(1, 2)))) return true; return false; }
bool r87(Object? o) { if (o case const (true ? null : (math.Point<int>(1, 2)))) return true; return false; }
//
//
//
bool r91(Object? o) { if (o case const (true ? null : (C.sv++))) return true; return false; }
//
bool r93(Object? o) { if (o case const (true ? null : (li[0]++))) return true; return false; }
bool r94(Object? o) { if (o case const (true ? null : ((1, 2).$1 is int))) return true; return false; }
bool r95(Object? o) { if (o case const (true ? null : (s is List<int>))) return true; return false; }
bool r96(Object? o) { if (o case const (true ? null : (b ? 'a'.isEmpty : C.sf))) return true; return false; }
bool r97(Object? o) { if (o case const (true ? null : (b && 'a'.isEmpty))) return true; return false; }
bool r98(Object? o) { if (o case const (true ? null : (b && C().ig == 1))) return true; return false; }
//
//
//
//
//
bool r104(Object? o) { if (o case const (true ? null : ('${'a'.isEmpty} ${C.sv}'))) return true; return false; }
bool r105(Object? o) { if (o case const (true ? null : (C.f))) return true; return false; }
bool r106(Object? o) { if (o case const (true ? null : (const C.f()))) return true; return false; }
bool r107(Object? o) { if (o case const (true ? null : (A.new))) return true; return false; }
bool r108(Object? o) { if (o case const (true ? null : (AG.new))) return true; return false; }
bool r109(Object? o) { if (o case const (true ? null : (En.values))) return true; return false; }
bool r110(Object? o) { if (o case const (true ? null : (En.values.length))) return true; return false; }
bool r111(Object? o) { if (o case const (true ? null : (En.values[0]))) return true; return false; }
//
bool r113(Object? o) { if (o case const (true ? null : (En.a == En.b))) return true; return false; }
//
bool r115(Object? o) { if (o case const (true ? null : (print))) return true; return false; }
//
bool r117(Object? o) { if (o case const (true ? null : (Function.apply))) return true; return false; }
//
bool r119(Object? o) { if (o case const (true ? null : (C.cc == C.cc))) return true; return false; }
//
//
bool r122(Object? o) { if (o case const (true ? null : (identical))) return true; return false; }
bool r123(Object? o) { if (o case const (true ? null : (math.max<int>))) return true; return false; }
bool r124(Object? o) { if (o case const (true ? null : (const String.fromEnvironment('a').length))) return true; return false; }
bool r125(Object? o) { if (o case const (true ? null : ('a' 'b'))) return true; return false; }
//
bool r127(Object? o) { if (o case const (true ? null : (~C().v))) return true; return false; }
bool r128(Object? o) { if (o case const (true ? null : (!'a'.isEmpty))) return true; return false; }
//
//
//
//
bool r133(Object? o) { if (o case const (true ? null : (const C() is C))) return true; return false; }
//
bool r135(Object? o) { if (o case const (true ? null : ([?1]))) return true; return false; }
bool r136(Object? o) { if (o case const (true ? null : (li!))) return true; return false; }
bool r137(Object? o) { if (o case const (true ? null : (C.sv!))) return true; return false; }
bool r138(Object? o) { if (o case const (true ? null : (C.sg!))) return true; return false; }
//
//
//
//
//
//
void main() {}
