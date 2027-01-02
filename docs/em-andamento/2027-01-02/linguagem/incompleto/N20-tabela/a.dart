import 'dart:async';
void r(String n, Function() f) { try { f(); print('$n no'); } catch (e) { print('$n: ${'$e'.replaceAll('\n', ' | ')}'); } }
void _private(int a) {}
int opt(int a, [int? b, String c = '']) => a;
int req(int a, {required int b, String? c}) => a;
T gen<T extends num>(T a) => a;
Future<int> asy(int a) async => a;
Iterable<int> syn(int a) sync* {}
void fun(int Function(String s, {bool? k}) cb, (int, {String n}) rec, Object? o, dynamic d, void Function<X>(X) g) {}
final topClosure = (int a) => a;
final topNested = () { return (int a) => a; }();
class A<T> {
  A(this.v);
  A.named(int a) : v = null;
  T? v;
  void m(T a, List<T> b) {}
  static int st(int a) => a;
  U gm<U>(U a, T? b) => a;
  final field = (int z) => z;
  static final sfield = (int z) => z;
  late final lazy = (int z) => z;
  Object? inner() => (int z) => z;
  Object? deep() { int loc(int q) => q; return [loc, () => (int z) => z]; }
  Object? get getter => (int z) => z;
  int operator +(int o) => o;
  void operator []=(int a, int b) {}
  set s(int x) {}
  A<T> self() => this;
  void covar(covariant num a) {}
}
class B extends A<int> { B() : super(1); void m(int a, List<int> b, [int? c]) {} }
mixin M { void mm(int a) {} Object? cl() => (int z) => z; }
class C with M {}
enum E { a; void em(int a) {} Object? cl() => (int z) => z; }
extension X on int { void xm(int a) {} Object? cl() => (int z) => z; static void xs(int a) {} }
extension type T(int i) { void tm(int a) {} Object? cl() => (int z) => z; static void ts(int a) {} T.n(this.i); }
class K { int call(int a, {int? k}) => a; }
class N { noSuchMethod(Invocation i) { print('${i.memberName} ${i.isMethod} ${i.positionalArguments} ${i.namedArguments} ${i.typeArguments}'); return super.noSuchMethod(i); } void m(int a) {} }
void main() async {
  dynamic x;
  x = _private; r('private', () => x());
  x = opt; r('opt', () => x()); r('opt4', () => x(1, 2, '3', 4)); r('optn', () => x(1, z: 2));
  x = req; r('req', () => x(1)); r('req2', () => x(b: 1)); r('reqn', () => x(1, b: 1, d: 2));
  x = gen; r('gen', () => x()); r('gent', () => x<int, int>(1)); r('gent2', () => x<int>());
  x = gen<int>; r('geni', () => x()); r('genit', () => x<int>(1));
  x = asy; r('asy', () => x());
  x = syn; r('syn', () => x());
  x = fun; r('fun', () => x());
  x = topClosure; r('top', () => x());
  x = topNested; r('topnested', () => x());
  dynamic a = A<String>('q');
  x = A<String>.new; r('new', () => x());
  x = A.new; r('newg', () => x());
  x = A<String>.named; r('namedc', () => x());
  x = A.st; r('static', () => x());
  x = a.m; r('tear', () => x());
  x = a.gm; r('teargm', () => x()); r('teargmt', () => x<int, int>(1, null));
  r('m', () => a.m(1)); r('m0', () => a.m()); r('mn', () => a.m('1', <String>[], z: 1));
  r('gm', () => a.gm()); r('gmt', () => a.gm<int, int>(1, null));
  r('field', () => a.field()); r('sfield', () => (A.sfield as dynamic)()); r('lazy', () => a.lazy());
  r('inner', () => a.inner()()); r('deep0', () => a.deep()[0]()); r('deep1', () => a.deep()[1]()()); r('deep2', () => a.deep()[1](1));
  r('getter', () => a.getter()); r('plus', () => Function.apply(a.self, [1]));
  r('covar', () => a.covar()); r('self', () => a.self(1)); r('setget', () => a.s(1));
  dynamic b = B(); r('bm', () => b.m(1)); r('bself', () => b.self(2)); x = b.self; r('bselft', () => x(2)); x = b.gm; r('bgm', () => x());
  dynamic c = C(); r('mm', () => c.mm()); x = c.mm; r('mmt', () => x()); r('mcl', () => c.cl()());
  dynamic e = E.a; r('em', () => e.em()); x = e.em; r('emt', () => x()); r('ecl', () => e.cl()());
  x = 1.xm; r('xm', () => x()); x = X.xs; r('xs', () => x()); x = 1.cl(); r('xcl', () => x());
  x = T(1).tm; r('tm', () => x()); x = T.ts; r('ts', () => x()); x = T(1).cl(); r('tcl', () => x()); x = T.n; r('tn', () => x()); x = T.new; r('tnew', () => x());
  dynamic k = K(); r('call', () => k()); r('calln', () => k(1, z: 1)); r('callc', () => k.call()); x = k.call; r('callt', () => x());
  dynamic n = N(); r('nsm', () => n.m()); r('nsmx', () => n.zz<int>(1, q: 2)); x = n.m; r('nsmt', () => x());
  void local(int a) {} x = local; r('local', () => x());
  x = (int a) { return () => (int b) => b; }; r('c0', () => x()); r('c1', () => x(1)(2)); r('c2', () => x(1)()());
  x = [1].add; r('sdk', () => x()); x = 'a'.substring; r('sdks', () => x()); x = print; r('print', () => x()); x = int.parse; r('parse', () => x(1, 2, 3)); x = List.filled; r('filled', () => x());
  r('sdkm', () => ([1] as dynamic).add()); r('sdkg', () => ([1] as dynamic).length(1)); r('int', () => (1 as dynamic).abs(2)); r('str', () => ('a' as dynamic).substring());
  r('null', () => (null as dynamic)(1)); r('nullcall', () => (null as dynamic).call(1)); r('nulls', () => (null as dynamic).toString(1)); r('nullt', () => (null as dynamic)<int>(1));
  r('type', () => (int as dynamic)(1)); r('intc', () => (1 as dynamic)(1)); r('strc', () => ('a' as dynamic)('x\n'));
  r('fcall', () => x.call()); r('tos', () => x.toString(1)); r('fmiss', () => x.zap(1));
  r('apply', () => Function.apply(opt, [])); r('applyn', () => Function.apply(req, [1], {#b: 1, #zz: 2})); r('applynull', () => Function.apply(opt, null)); r('applyk', () => Function.apply(K() as dynamic, []));
  Function st = opt; r('fn', () => st()); r('fnn', () => st(1, k: 1));
  await Future(() { r('async', () { dynamic y = (int a) => a; y(); }); });
  for (var i = 0; i < 1; i++) { x = (int a) => i; } r('loop', () => x());
}
