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
Object k3() => const [(C())];
Object k4() => const [(const C())];
//
//
Object k7() => const [(C.f())];
//
Object k9() => const [(A(1))];
Object k10() => const [(G<int>())];
Object k11() => const [(AG())];
Object k12() => const [(E1(1))];
Object k13() => const [(const E1(1))];
//
//
//
//
//
Object k19() => const [([1])];
Object k20() => const [(const [1])];
//
//
//
Object k24() => const [({1})];
//
//
//
//
Object k29() => const [([C()])];
//
//
//
//
//
//
//
Object k37() => const [('a'.length)];
Object k38() => const [(s.length)];
Object k39() => const [((s).length)];
//
//
//
Object k43() => const [(En.a)];
//
//
Object k46() => const [(dyn.length)];
//
//
//
//
//
//
//
//
//
Object k56() => const [(identical(1, 2))];
//
Object k58() => const [(identical(1, C()))];
//
//
//
//
//
//
Object k65() => const [(fn)];
Object k66() => const [(id)];
Object k67() => const [(id<int>)];
//
//
Object k70() => const [(C.sm)];
//
//
//
//
Object k75() => const [(C.sc)];
Object k76() => const [(C.new)];
Object k77() => const [(C.plain)];
Object k78() => const [(C.nf)];
Object k79() => const [(X.xc)];
Object k80() => const [(X.xs)];
//
Object k82() => const [(math.pi)];
Object k83() => const [(math.max)];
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
Object k96() => const [(-i)];
//
//
//
//
//
//
//
Object k104() => const [(dyn == 1)];
Object k105() => const [(C() == C())];
Object k106() => const [(const C() == const C())];
//
Object k108() => const [(i < 2)];
Object k109() => const [('a' + 'b')];
//
//
//
Object k113() => const [(dyn is int)];
Object k114() => const [(dyn is! int)];
Object k115() => const [(C() is C)];
Object k116() => const [(dyn!)];
//
//
Object k119() => const [('$dyn')];
//
//
//
//
//
//
//
//
//
Object k129() => const [([...li])];
//
//
//
Object k133() => const [({...li})];
//
Object k135() => const [((1, 2))];
//
Object k137() => const [((1, C()))];
//
//
Object k140() => const [(#sym)];
Object k141() => const [(int)];
Object k142() => const [(List<int>)];
Object k143() => const [(List<int>.filled)];
//
//
//
Object k147() => const [(s?.length)];
//
Object k149() => const [(ns?.length)];
//
//
//
//
Object k154() => const [(int.fromEnvironment('a'))];
Object k155() => const [(const int.fromEnvironment('a'))];
Object k156() => const [(const int.fromEnvironment(dyn))];
Object k157() => const [(bool.hasEnvironment('a'))];
Object k158() => const [(const bool.hasEnvironment('a'))];
//
Object k160() => const [(Symbol('a'))];
Object k161() => const [(const Symbol('a'))];
Object k162() => const [(const Symbol(dyn))];
Object k163() => const [(Object())];
Object k164() => const [(const Object())];
Object k165() => const [(Duration(seconds: 1))];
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
Object k208() => const [(#sym.hashCode)];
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
Object k226() => const [(null?.hashCode)];
//
//
//
//
//
Object k232() => const [(E1(1).i)];
Object k233() => const [(const E1(1).i)];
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
Object k259() => const [(Never)];
Object k260() => const [(dynamic)];
//
Object k262() => const [(math.Random)];
//
Object k264() => const [(math.Random.new)];
Object k265() => const [(math.sqrt2)];
Object k266() => const [(math.Point(1, 2))];
Object k267() => const [(const math.Point(1, 2))];
Object k268() => const [(math.Point<int>(1, 2))];
//
//
//
//
//
//
//
Object k276() => const [(s is List<int>)];
//
//
//
//
//
//
//
//
//
Object k286() => const [(C.f)];
Object k287() => const [(const C.f())];
Object k288() => const [(A.new)];
Object k289() => const [(AG.new)];
Object k290() => const [(En.values)];
//
//
//
Object k294() => const [(En.a == En.b)];
//
Object k296() => const [(print)];
//
Object k298() => const [(Function.apply)];
//
Object k300() => const [(C.cc == C.cc)];
//
//
Object k303() => const [(identical)];
Object k304() => const [(math.max<int>)];
Object k305() => const [(const String.fromEnvironment('a').length)];
Object k306() => const [('a' 'b')];
//
//
//
//
//
//
//
Object k314() => const [(const C() is C)];
//
Object k316() => const [([?1])];
Object k317() => const [(li!)];
//
//
//
//
//
//
//
//
void main() {}
