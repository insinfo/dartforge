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
bool k3(Object? o) { if (o case const (C())) return true; return false; }
bool k4(Object? o) { if (o case const (const C())) return true; return false; }
//
//
bool k7(Object? o) { if (o case const (C.f())) return true; return false; }
//
bool k9(Object? o) { if (o case const (A(1))) return true; return false; }
bool k10(Object? o) { if (o case const (G<int>())) return true; return false; }
bool k11(Object? o) { if (o case const (AG())) return true; return false; }
bool k12(Object? o) { if (o case const (E1(1))) return true; return false; }
bool k13(Object? o) { if (o case const (const E1(1))) return true; return false; }
//
//
//
//
//
bool k19(Object? o) { if (o case const ([1])) return true; return false; }
bool k20(Object? o) { if (o case const (const [1])) return true; return false; }
//
//
//
bool k24(Object? o) { if (o case const ({1})) return true; return false; }
//
//
//
//
bool k29(Object? o) { if (o case const ([C()])) return true; return false; }
//
//
//
//
//
//
//
bool k37(Object? o) { if (o case const ('a'.length)) return true; return false; }
bool k38(Object? o) { if (o case const (s.length)) return true; return false; }
bool k39(Object? o) { if (o case const ((s).length)) return true; return false; }
//
//
//
bool k43(Object? o) { if (o case const (En.a)) return true; return false; }
//
//
bool k46(Object? o) { if (o case const (dyn.length)) return true; return false; }
//
//
//
//
//
//
//
//
//
bool k56(Object? o) { if (o case const (identical(1, 2))) return true; return false; }
//
bool k58(Object? o) { if (o case const (identical(1, C()))) return true; return false; }
//
//
//
//
//
//
bool k65(Object? o) { if (o case const (fn)) return true; return false; }
bool k66(Object? o) { if (o case const (id)) return true; return false; }
bool k67(Object? o) { if (o case const (id<int>)) return true; return false; }
//
//
bool k70(Object? o) { if (o case const (C.sm)) return true; return false; }
//
//
//
//
bool k75(Object? o) { if (o case const (C.sc)) return true; return false; }
bool k76(Object? o) { if (o case const (C.new)) return true; return false; }
bool k77(Object? o) { if (o case const (C.plain)) return true; return false; }
bool k78(Object? o) { if (o case const (C.nf)) return true; return false; }
bool k79(Object? o) { if (o case const (X.xc)) return true; return false; }
bool k80(Object? o) { if (o case const (X.xs)) return true; return false; }
//
bool k82(Object? o) { if (o case const (math.pi)) return true; return false; }
bool k83(Object? o) { if (o case const (math.max)) return true; return false; }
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
bool k96(Object? o) { if (o case const (-i)) return true; return false; }
//
//
//
//
//
//
//
bool k104(Object? o) { if (o case const (dyn == 1)) return true; return false; }
bool k105(Object? o) { if (o case const (C() == C())) return true; return false; }
bool k106(Object? o) { if (o case const (const C() == const C())) return true; return false; }
//
bool k108(Object? o) { if (o case const (i < 2)) return true; return false; }
bool k109(Object? o) { if (o case const ('a' + 'b')) return true; return false; }
//
//
//
bool k113(Object? o) { if (o case const (dyn is int)) return true; return false; }
bool k114(Object? o) { if (o case const (dyn is! int)) return true; return false; }
bool k115(Object? o) { if (o case const (C() is C)) return true; return false; }
bool k116(Object? o) { if (o case const (dyn!)) return true; return false; }
//
//
bool k119(Object? o) { if (o case const ('$dyn')) return true; return false; }
//
//
//
//
//
//
//
//
//
bool k129(Object? o) { if (o case const ([...li])) return true; return false; }
//
//
//
bool k133(Object? o) { if (o case const ({...li})) return true; return false; }
//
bool k135(Object? o) { if (o case const ((1, 2))) return true; return false; }
//
bool k137(Object? o) { if (o case const ((1, C()))) return true; return false; }
//
//
bool k140(Object? o) { if (o case const (#sym)) return true; return false; }
bool k141(Object? o) { if (o case const (int)) return true; return false; }
bool k142(Object? o) { if (o case const (List<int>)) return true; return false; }
bool k143(Object? o) { if (o case const (List<int>.filled)) return true; return false; }
//
//
//
bool k147(Object? o) { if (o case const (s?.length)) return true; return false; }
//
bool k149(Object? o) { if (o case const (ns?.length)) return true; return false; }
//
//
//
//
bool k154(Object? o) { if (o case const (int.fromEnvironment('a'))) return true; return false; }
bool k155(Object? o) { if (o case const (const int.fromEnvironment('a'))) return true; return false; }
bool k156(Object? o) { if (o case const (const int.fromEnvironment(dyn))) return true; return false; }
bool k157(Object? o) { if (o case const (bool.hasEnvironment('a'))) return true; return false; }
bool k158(Object? o) { if (o case const (const bool.hasEnvironment('a'))) return true; return false; }
//
bool k160(Object? o) { if (o case const (Symbol('a'))) return true; return false; }
bool k161(Object? o) { if (o case const (const Symbol('a'))) return true; return false; }
bool k162(Object? o) { if (o case const (const Symbol(dyn))) return true; return false; }
bool k163(Object? o) { if (o case const (Object())) return true; return false; }
bool k164(Object? o) { if (o case const (const Object())) return true; return false; }
bool k165(Object? o) { if (o case const (Duration(seconds: 1))) return true; return false; }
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
//
//
//
//
//
//
bool k208(Object? o) { if (o case const (#sym.hashCode)) return true; return false; }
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
bool k226(Object? o) { if (o case const (null?.hashCode)) return true; return false; }
//
//
//
//
//
bool k232(Object? o) { if (o case const (E1(1).i)) return true; return false; }
bool k233(Object? o) { if (o case const (const E1(1).i)) return true; return false; }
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
//
//
//
//
//
//
//
bool k259(Object? o) { if (o case const (Never)) return true; return false; }
bool k260(Object? o) { if (o case const (dynamic)) return true; return false; }
//
bool k262(Object? o) { if (o case const (math.Random)) return true; return false; }
//
bool k264(Object? o) { if (o case const (math.Random.new)) return true; return false; }
bool k265(Object? o) { if (o case const (math.sqrt2)) return true; return false; }
bool k266(Object? o) { if (o case const (math.Point(1, 2))) return true; return false; }
bool k267(Object? o) { if (o case const (const math.Point(1, 2))) return true; return false; }
bool k268(Object? o) { if (o case const (math.Point<int>(1, 2))) return true; return false; }
//
//
//
//
//
//
//
bool k276(Object? o) { if (o case const (s is List<int>)) return true; return false; }
//
//
//
//
//
//
//
//
//
bool k286(Object? o) { if (o case const (C.f)) return true; return false; }
bool k287(Object? o) { if (o case const (const C.f())) return true; return false; }
bool k288(Object? o) { if (o case const (A.new)) return true; return false; }
bool k289(Object? o) { if (o case const (AG.new)) return true; return false; }
bool k290(Object? o) { if (o case const (En.values)) return true; return false; }
//
//
//
bool k294(Object? o) { if (o case const (En.a == En.b)) return true; return false; }
//
bool k296(Object? o) { if (o case const (print)) return true; return false; }
//
bool k298(Object? o) { if (o case const (Function.apply)) return true; return false; }
//
bool k300(Object? o) { if (o case const (C.cc == C.cc)) return true; return false; }
//
//
bool k303(Object? o) { if (o case const (identical)) return true; return false; }
bool k304(Object? o) { if (o case const (math.max<int>)) return true; return false; }
bool k305(Object? o) { if (o case const (const String.fromEnvironment('a').length)) return true; return false; }
bool k306(Object? o) { if (o case const ('a' 'b')) return true; return false; }
//
//
//
//
//
//
//
bool k314(Object? o) { if (o case const (const C() is C)) return true; return false; }
//
bool k316(Object? o) { if (o case const ([?1])) return true; return false; }
bool k317(Object? o) { if (o case const (li!)) return true; return false; }
//
//
//
//
//
//
//
//
void main() {}
