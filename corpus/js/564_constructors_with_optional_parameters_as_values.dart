// The value of a constructor takes the optional and the named arguments: classes, mixin applications, type aliases, extension types.
class A {
  final Object? a, b, c;
  A(this.a, [this.b = 5]) : c = null;
  A.n(this.a, {this.b = 6, this.c});
  factory A.f(Object? a, [Object? b = 7]) => A(a, b);
  factory A.g(Object? a, {Object? c}) = A.n;
  String toString() => '$a $b $c';
}

class G<T> {
  final T a;
  final T? b;
  G(this.a, [this.b]);
  G.n(this.a, {this.b});
  String toString() => '$runtimeType $a $b';
}

extension type E(int v) {
  E.o(int a, [int b = 2]) : this(a * b);
  E.n(int a, {int b = 3}) : this(a * b);
  factory E.f(int a, {int b = 4}) => E(a * b);
  static int s(int a, [int b = 9]) => a * b;
}
extension type EG<T>(List<T> v) {
  EG.o(T a, [T? b]) : this([a, if (b != null) b]);
}
typedef TA = A;
typedef TG<S> = G<List<S>>;

class Sub extends A {
  Sub(super.a, [super.b]);
  Sub.n(super.a, {super.b = 8, super.c}) : super.n();
}

mixin M {}
class MA = A with M;
String top(int a, [int b = 1]) => '$a $b';
String topn(int a, {int b = 1}) => '$a $b';
void main() {
  final a = A.new;
  print(a(1));
  print(a(1, 2));
  final n = A.n;
  print(n(1));
  print(n(1, b: 2, c: 3));
  final f = A.f;
  print(f(1));
  print(f(1, 2));
  final g = A.g;
  print(g(1));
  print(g(1, c: 2));
  final ga = G.new;
  print(ga(1));
  print(ga<num>(1, 2));
  final gn = G<num>.n;
  print(gn(1));
  print(gn(1, b: 2));
  final gs = G<int>.new;
  print(gs(1, 2));
  final e = E.new;
  print(e(3).v);
  final eo = E.o;
  print(eo(3).v);
  print(eo(3, 4).v);
  final en = E.n;
  print(en(3).v);
  print(en(3, b: 5).v);
  final ef = E.f;
  print(ef(3).v);
  print(ef(3, b: 5).v);
  final es = E.s;
  print(es(1));
  print(es(1, 2));
  final eg = EG<int>.o;
  print(eg(1).v);
  print(eg(1, 2).v);
  final egg = EG.o;
  print(egg<num>(1, 2).v);
  final ta = TA.n;
  print(ta(1, c: 9));
  final tg = TG<int>.n;
  print(tg([1], b: [2]));
  final tgg = TG.new;
  print(tgg<int>([1], [2]));
  final s = Sub.new;
  print(s(1));
  print(s(1, 2));
  final sn = Sub.n;
  print(sn(1));
  print(sn(1, c: 4));
  final ma = MA.n;
  print(ma(1, b: 2));
  print(MA.new(1, 3));
  final m2 = MA.new;
  print(m2(1, 3));
  final t = top;
  print(t(1, 2));
  final tn = topn;
  print(tn(1, b: 2));
  const cs = A.n;
  print(cs(1, c: 3));
  const ce = E.n;
  print(ce(1, b: 7).v);
}
