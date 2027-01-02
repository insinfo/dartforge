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
Object k3() => const M((C()));
Object k4() => const M((const C()));
//
//
Object k7() => const M((C.f()));
//
Object k9() => const M((A(1)));
Object k10() => const M((G<int>()));
Object k11() => const M((AG()));
Object k12() => const M((E1(1)));
Object k13() => const M((const E1(1)));
//
//
//
//
//
Object k19() => const M(([1]));
Object k20() => const M((const [1]));
//
//
//
Object k24() => const M(({1}));
//
//
//
//
Object k29() => const M(([C()]));
//
//
//
//
//
//
//
Object k37() => const M(('a'.length));
Object k38() => const M((s.length));
Object k39() => const M(((s).length));
//
//
//
Object k43() => const M((En.a));
//
//
Object k46() => const M((dyn.length));
//
//
//
//
//
//
//
//
//
Object k56() => const M((identical(1, 2)));
//
Object k58() => const M((identical(1, C())));
//
//
//
//
//
//
Object k65() => const M((fn));
Object k66() => const M((id));
Object k67() => const M((id<int>));
//
//
Object k70() => const M((C.sm));
//
//
//
//
Object k75() => const M((C.sc));
Object k76() => const M((C.new));
Object k77() => const M((C.plain));
Object k78() => const M((C.nf));
Object k79() => const M((X.xc));
Object k80() => const M((X.xs));
//
Object k82() => const M((math.pi));
Object k83() => const M((math.max));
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
Object k96() => const M((-i));
//
//
//
//
//
//
//
Object k104() => const M((dyn == 1));
Object k105() => const M((C() == C()));
Object k106() => const M((const C() == const C()));
//
Object k108() => const M((i < 2));
Object k109() => const M(('a' + 'b'));
//
//
//
Object k113() => const M((dyn is int));
Object k114() => const M((dyn is! int));
Object k115() => const M((C() is C));
Object k116() => const M((dyn!));
//
//
Object k119() => const M(('$dyn'));
//
//
//
//
//
//
//
//
//
Object k129() => const M(([...li]));
//
//
//
Object k133() => const M(({...li}));
//
Object k135() => const M(((1, 2)));
//
Object k137() => const M(((1, C())));
//
//
Object k140() => const M((#sym));
Object k141() => const M((int));
Object k142() => const M((List<int>));
Object k143() => const M((List<int>.filled));
//
//
//
Object k147() => const M((s?.length));
//
Object k149() => const M((ns?.length));
//
//
//
//
Object k154() => const M((int.fromEnvironment('a')));
Object k155() => const M((const int.fromEnvironment('a')));
Object k156() => const M((const int.fromEnvironment(dyn)));
Object k157() => const M((bool.hasEnvironment('a')));
Object k158() => const M((const bool.hasEnvironment('a')));
//
Object k160() => const M((Symbol('a')));
Object k161() => const M((const Symbol('a')));
Object k162() => const M((const Symbol(dyn)));
Object k163() => const M((Object()));
Object k164() => const M((const Object()));
Object k165() => const M((Duration(seconds: 1)));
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
Object k208() => const M((#sym.hashCode));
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
Object k226() => const M((null?.hashCode));
//
//
//
//
//
Object k232() => const M((E1(1).i));
Object k233() => const M((const E1(1).i));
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
Object k259() => const M((Never));
Object k260() => const M((dynamic));
//
Object k262() => const M((math.Random));
//
Object k264() => const M((math.Random.new));
Object k265() => const M((math.sqrt2));
Object k266() => const M((math.Point(1, 2)));
Object k267() => const M((const math.Point(1, 2)));
Object k268() => const M((math.Point<int>(1, 2)));
//
//
//
//
//
//
//
Object k276() => const M((s is List<int>));
//
//
//
//
//
//
//
//
//
Object k286() => const M((C.f));
Object k287() => const M((const C.f()));
Object k288() => const M((A.new));
Object k289() => const M((AG.new));
Object k290() => const M((En.values));
//
//
//
Object k294() => const M((En.a == En.b));
//
Object k296() => const M((print));
//
Object k298() => const M((Function.apply));
//
Object k300() => const M((C.cc == C.cc));
//
//
Object k303() => const M((identical));
Object k304() => const M((math.max<int>));
Object k305() => const M((const String.fromEnvironment('a').length));
Object k306() => const M(('a' 'b'));
//
//
//
//
//
//
//
Object k314() => const M((const C() is C));
//
Object k316() => const M(([?1]));
Object k317() => const M((li!));
//
//
//
//
//
//
//
//
void main() {}
