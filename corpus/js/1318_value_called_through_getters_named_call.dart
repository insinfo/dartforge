// ddc-wrong: dartdevc 3.6.2 and 3.14.5 call the object, and not what its getter `call` of type `dynamic` or `Function` gives, in `o.g(1)` (UP226); the VM and dart2js are right.
// `value(…)` where the `call` of the value is a getter: what it gives is called, also
// through a `call` that is another getter, of an extension, of an extension type or of a
// class. The last getter of a class is read after the arguments, the others before them.
typedef F = int Function(int);

int arg(int x) {
  print('arg $x');
  return x;
}

T said<T>(String what, T value) {
  print(what);
  return value;
}

// What ends a chain.
class K {
  int call(int x) => x + 50;
}

class KG<T> {
  String call<S>(S x, {T? n}) => '$T $S $x $n';
}

extension type M(int i) {
  String call<T>(T x, {int? n}) => 'M$i $T $x $n';
}

// The getters of classes.
class GF {
  F get call => said('GF', (x) => x + 100);
}

class GK {
  K get call => said('GK', K());
}

class GM {
  M get call => said('GM', M(7));
}

class GG {
  GF get call => said('GG', GF());
}

class GJ {
  J get call => said('GJ', J(3));
}

class GD {
  dynamic get call => said('GD', (int x, {int n = 0}) => x + n + 70);
}

class GU {
  Function get call => said('GU', <T>(T x) => '$T $x');
}

class GN {
  Never get call => throw 'GN';
}

class GT<T> {
  T value;
  GT(this.value);
  T get call => value;
}

class Kept {
  F call = (x) => x * 3;
}

// The getters of extension types.
extension type I(int i) {
  F get call => said('I', (x) => x + i);
}

extension type J(int i) {
  I get call => said('J', I(i));
}

extension type JG(int i) {
  GK get call => said('JG', GK());
}

extension type Rep(M call) {}

extension type RepRep(Rep call) {}

extension type Maybe(int? i) {
  int? get call => i;
}

extension type Box<T>(List<T> l) {
  Inner<T> get call => Inner(l);
}

extension type Inner<T>(List<T> l) {
  String call(T x, {int y = 1}) => '$T $x $y $l';
}

extension type Shown(GF g) implements GF {}

extension type Own(GF g) implements GF {
  int call(int x) => 9;
}

extension type Fails(int i) {
  Never get call => throw 'Fails $i';
}

extension type Plain(int i) {}

// The getters of extensions.
extension OnString on String {
  int get call => said('on String', 3);
}

extension OnInt on int {
  String call(int x) => 'int $this $x';
  GF get g => said('g', GF());
  F get f => said('f', (x) => x);
  void own() {
    print(this.g(arg(1)));
    print(f(2));
  }
}

extension OnNullableInt on int? {
  String call(int x) => 'nullable $this $x';
}

extension OnBool on bool {
  GM get call => GM();
}

extension OnDouble on double {
  GG get call => GG();
}

extension OnList<T> on List<T> {
  T get call => first;
}

extension OnSet<T> on Set<T> {
  List<T> get call => toList();
}

extension OnMap<T extends num> on Map<T, T> {
  Set<String Function(T)> get call => {(x) => '$T $x'};
}

extension OnNum on num? {
  J get call => J(this == null ? 1 : 2);
}

extension OnSymbol on Symbol {
  Never get call => throw 'symbol';
}

extension OnPlain on Plain {
  Plain? get call => null;
}

extension OnPlainQ on Plain? {
  String call(int x) => 'plain $x';
}

extension OnHold on Hold {
  GF get added => said('added', GF());
  void r() => print(gf(arg(1)));
}

class Hold {
  GF get gf => said('gf', GF());
  GG get gg => said('gg', GG());
  GK get gk => said('gk', GK());
  GJ get gj => said('gj', GJ());
  GM get gm => said('gm', GM());
  GD get gd => said('gd', GD());
  GU get gu => said('gu', GU());
  GN get gn => said('gn', GN());
  GT<KG<num>> get gt => said('gt', GT(KG()));
  Kept kept = Kept();
  JG get jg => said('jg', JG(1));
  Shown get shown => said('shown', Shown(GF()));
  Own get own => Own(GF());
  late GF later = GF();
  final GF? _maybe = GF();
  String s = 'h';
  static String st = 'st';
  void run() {
    print(gf(arg(1)));
    print(this.gf(arg(2)));
    print(added(arg(3)));
    print(later(arg(4)));
    if (_maybe != null) print(_maybe(arg(5)));
    print(s(arg(6)));
  }
}

class Sub extends Hold with Mx {}

mixin Mx on Hold {
  void m() => print(gg(arg(1)));
}

enum En {
  a;

  GF get g => GF();
}

Hold hold() => said('hold', Hold());

void bounded<A extends I, B extends Rep, C extends GF, D extends A>(
    A a, B b, C c, D d) {
  print(a(arg(1)));
  print(b(arg(2)));
  print(GT<C>(c).value(arg(3)));
  print((c, 1).$1(arg(4)));
  print(d(arg(5)));
}

Future<void> waited() async {
  print((await Future.value('q'))(await Future.value(5)));
  print(hold().gg(await Future.value(6)));
  final h = Hold();
  print(h.gm(await Future.value(7), n: await Future.value(8)));
}

void thrown(Object? Function() f) {
  try {
    print(f());
  } catch (e) {
    print('thrown $e');
  }
}

Future<void> main() async {
  print('-- extensions');
  print('a'(arg(1)));
  print(true(arg(2)));
  print(2.5(arg(3)));
  print([(int x) => x * 2](arg(4)));
  print([
    [(int x) => x * 2]
  ](arg(5)));
  print([
    [
      ['a']
    ]
  ](arg(6)));
  print({1}(arg(7)));
  print({1: 2}(arg(8)));
  num? n = [null, 2].first;
  print(n(arg(9)));
  print(Plain(1)(arg(10)));
  print([M(2)](1, n: 2));
  print([M(2)]<num>(1));
  print(OnString('a')(arg(11)));
  print(OnList<F>([(x) => x - 1])((arg(12), 1).$1));
  print('-- extension types');
  print(J(1)(arg(1)));
  print(Rep(M(5))(arg(2)));
  print(RepRep(Rep(M(6)))(arg(3)));
  print(Maybe(null)(arg(4)));
  print(Maybe(4)(arg(4)));
  print(Box([1.5])(6.5));
  print(Box([1.5])(6.5, y: 3));
  print(JG(1)(arg(5)));
  bounded(I(2), Rep(M(3)), GF(), I(4));
  print('-- objects');
  print(hold().gf(arg(1)));
  print(hold().gg(arg(2)));
  print(hold().gk(arg(3)));
  print(hold().gj(arg(4)));
  print(hold().gm(arg(5), n: arg(6)));
  print(hold().gm<num>(arg(7)));
  print(hold().gd(n: arg(8), arg(9)));
  print(hold().gu(arg(10)));
  print(hold().gu<num>(arg(11)));
  print(hold().gt(arg(12), n: 2.5));
  print(hold().gt<Object>('x'));
  print(hold().kept(arg(13)));
  print(hold().jg(arg(14)));
  print(hold().shown(arg(15)));
  print(Hold().own(arg(16)));
  print(Hold().added(arg(17)));
  print(Hold.st(arg(18)));
  print(GG().call(arg(19)));
  print([GF()].first(arg(20)));
  print(En.a.g(arg(21)));
  print(3.g(arg(22)));
  3.own();
  Hold().r();
  Hold().run();
  Sub().m();
  Hold()
    ..gf(arg(23))
    ..gk(arg(24));
  print('-- null-aware');
  Hold? none = [null, Hold()].first;
  print(none?.s(arg(1)));
  print(none?.gf(arg(2)));
  none = Hold();
  print(none?.s(arg(3)));
  print(none?.gf(arg(4)));
  print(none?.gg(arg(5)).isEven);
  print('-- a variable that an argument or the getter changes');
  var h = Hold();
  final kept = h;
  h.kept.call = (x) => x * 1000;
  print(h.kept((h = Hold()) == kept ? 1 : 2));
  var x = 1;
  final changes = GT<GT<F>>(GT((int y) => y));
  changes.value = GT((int y) => y + x);
  print(changes.value(x++ + x));
  print('-- thrown');
  thrown(() => hold().gn(arg(1)));
  thrown(() => #a(arg(2)));
  thrown(() => Fails(3)(arg(3)));
  await waited();
}
