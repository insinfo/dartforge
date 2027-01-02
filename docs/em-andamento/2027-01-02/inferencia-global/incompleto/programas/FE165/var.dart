typedef F = int Function(int);
String name<T>(T x) => '$T ';
extension W<X extends Function> on X {
  Object? a() { final g = this; return g(4); }
  String b() { final g = this; return name(g(4)) + name(g) + name([g]); }
}
extension X<X1 extends F> on X1 {
  Object? a() { final g = this; return g(4); }
  String b() { final g = this; return name(g(4)) + name(g) + name([g].map(g.call2).toList()); }
  String call2(X1 x) => 'c';
}
String t<T extends F>(T x) => name(x.call) + name(x.call(1));
String u<T>(T x) => x is F ? name(x.call) + name(x.call(1)) : '';
void main() {
  final f = (num x) => -(x as int);
  print([f.hashCode is int, W(f).a(), X(f).a()]);
  print(W(f).b());
  print(X(f).b());
  print(t(f));
  print(u<Object>(f));
}
