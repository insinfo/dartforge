// The functions that `tests/lower.rs` compares with the Kernel of the CFE.
class Node {
  int count = 0;
  Node? next;
  void Function(int)? _f;
  void Function(int) get handler { return _f!; }
  int operator [](int i) => i;
  void operator []=(int i, int v) {}
  int get size => count;
  set size(int v) { count = v; }
  void run(int a, {int b = 0}) {}
  static void Function(int) get shared => (_) {};
  void Function(int) field = (_) {};
  Function untyped = () {};
  Callable callable = Callable();
}
class Callable { void call(int x) {} }
class Child extends Node {
  @override
  void run(int a, {int b = 0}) {}
  void viaSuper() { super.run(b: next(), next()); super.handler(next()); super.count = super.size; super[next()] = super[1]; }
  void viaThis() { handler(next()); field(next()); run(next()); count++; size -= 2; this[0]++; }
}
class Box<T> {
  late List<T> items;
  void Function(T) callback = (x) {};
}
extension Twice on int { int get twice => this * 2; int plus(int o) => this + o; }
int total = 0;
Node make() => Node();
int next() => total++;

void getterCall(Node n) { n.handler(next()); }
void named(Node n) { make().run(b: next(), next()); }
void increment() { make().count++; }
int postfix() { return make().count++; }
int prefix() { return ++make().count; }
void pair(Node n) { n.size += next(); }
void element() { make()[next()] += 2; }
int elementValue(Node n) { return n[next()] = next(); }
void lazy(Node n) { n.next ??= make(); }
Node lazyValue(Node n) { return n.next ??= make(); }
void guarded(Node? n) { n?.next?.count += next(); }
int local(int x) { var y = x++; y ??= 1; return y; }
int extension(int x) { return x.twice.plus(next()); }
void checked(dynamic d) { int x = d; total = d.length; for (int y in d) { total = y; } }
Object covariant(Box<Object> b) { return b.callback; }
void loops(List<int> l) { outer: for (final x in l) { while (true) { if (x == 1) continue outer; break; } } }
int captured() { var n = 0; void add(int by) { n += by; } add(2); final f = () => n; return f(); }
void values(Node n) {
  (n.handler)(next());
  Node.shared(next());
  n.field(next());
  n.untyped(next(), 2);
  n.callable(next());
  final c = Callable();
  c(next());
  n.handler.call(next());
  final tear = n.handler.call;
  Function f = tear;
  f.call(1);
  f(1);
}
int? shortened(Node? n) { n?.field(next()); n?.run(b: next(), 1); n?.count++; return n?.next!.count.twice; }
void cascades(Node? n) { make()..count = next()..run(1)..next?.count = 3; n?..count += 1..[0] = 2; }
int elements(List<int> l, Map<String, int> m) { l[next()]++; final y = ++l[0]; m['a'] ??= next(); m.update('b', (x) => x, ifAbsent: () => 1); return l[0] = m['a']!; }
bool logic(int? a, Object b, dynamic d) { return a != null && a > 1 || b is! int || d == 1 || (b as num) < 2 || !(b == a) || d + 1 > d[0] || -d == ~next(); }
String text(int a, dynamic d) => 'x' 'y$a-${d.foo}' '${d.bar(next(), z: 1)}';
void dynamics(dynamic d) { d.x = next(); d.x += 1; d[next()] = 2; d[0] ??= 1; d(next()); d.y++; }
List<Object?> literals(int a, List<int>? more, bool on) => [a, ...?more, ...[1, a], if (on) a else 'b', {a, 2}, {a: 'x', 3: null}, -1, -0, -a, 1.5];
int numbers(int a) { double x = 1; num y = a; x++; y--; a <<= 2; a ~/= 3; x *= a; return a >>> 1; }
int switched(int a, String s) { switch (a) { case 1: case 2: a = 4; case 3: return 3; default: break; } switch (s) { case 'a': return 1; } return a; }
void jumps(List<int> l) { for (var i = 0, j = 1; i < j; i++, j--) { if (i == 1) continue; if (i == 2) break; l.add(i); } var k = 0; for (k = 1; ; ) { do { k++; } while (k < 3); break; } a: { if (k == 1) break a; k = 2; } int e; for (e in l) { k += e; } }
int nested(int n) { int go(int x) => x == 0 ? n : go(x - 1); try { next(); } catch (e, s) { print('$e$s'); } on Object { next(); } finally { n = 2; } return go(n); }
T generic<T>(T x, List<T> l) { l.add(x); l.first; return identity<T>(l[0]); }
T identity<T>(T x) => x;
int Function(int) instantiated() { int Function(int) f = identity; return f; }
int tried() { try { return next(); } on StateError catch (e) { rethrow; } finally { next(); } }

int counter = next();
int? unset;
late final int lazy2 = next() + 1;
class Point {
  final int x, y;
  int sum = next(), other = 4;
  int? nothing;
  late int later;
  late int own = x + sum;
  static int made = 0;
  static final List<int> all = [next()];
  final void Function() printer;
  Point(this.x, int y, {this.other = 5, int z = 2}) : y = y + x, printer = (() { made = x + z; }), assert(x > 0, 'no $x'), super() { made++; sum = this.x; nothing = x; }
  Point.zero() : this(0, next());
  Point.both(dynamic d) : x = d, y = next(), printer = make {}
  Point.swapped(int a) : this(other: next(), next(), a);
  factory Point.cached(int x) { return Point(x, next()); }
  factory Point.sub(int x) = Point3.at;
}
class Point3 extends Point {
  int depth;
  Point3(super.x, super.y, this.depth, {super.other});
  Point3.at(int x) : depth = x, super(z: next(), x, 1) { depth++; }
  Point3.local() : depth = next(), super.swapped(next());
}
mixin Named { String name = 'n'; int size2 = next(); }
class Plain extends Node with Named {}
class Applied = Node with Named;
abstract class Shape { int sides = next(); }
class Square extends Shape { Square() { sides = 4; } }
class Pair<A, B> { A a; B b; Pair(this.a, this.b); factory Pair.of(A a, B b) => Pair<A, B>(a, b); factory Pair.other(A a, B b) = OtherPair<A, B>; }
class OtherPair<C, D> extends Pair<C, D> { OtherPair(super.a, super.b); }
Object creates() { Square(); Plain(); Point3.at(next()); Pair(1, 'a'); return Point.sub(2); }

class Wide { int operator [](num i) => 1; void operator []=(int i, int v) {} }
class Blank { int? operator [](Object? i) => null; void operator []=(int i, int? v) {} }
void wide(Wide w, dynamic d) { w[d] += next(); w[d.x]++; }
void widePrefix(Wide w, dynamic d) { ++w[d.x]; for (w[d] += 1; ; --w[d]) {} }
int wideValue(Wide w, dynamic d) => w[d.x] += next();
int wideOld(Wide w, dynamic d) => w[d.x]++;
void wideNull(Blank w, dynamic d) { w[d.x] ??= next(); }
int? wideNullValue(Blank w, dynamic d) => w[d.x] ??= next();

void main() {}
