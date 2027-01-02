typedef F = int Function(int);
extension Seen on Function {
  Object? run() => this.call(3);
  Object? torn() { final g = this.call; return g(4); }
  Object? type() => this.call is F;
  Object? cascade() => (this.call..toString())(5);
  Object? closure() => [1, 2].map((x) => this.call(x)).toList();
  Object? given() => [1, 2].map((x) => Function.apply(this.call, [x])).toList();
}
extension SeenF on F {
  int runF() => this.call(3);
  int tornF() { final g = this.call; return g(4); }
  bool same() => this.call == this;
  List<int> given() => [1, 2].map(this.call).toList();
  F get self => this.call;
}
extension SeenW<W extends Function> on W {
  Object? runW() => this.call(3);
  Object? tornW() { final g = this.call; return g(4); }
}
extension SeenX<X extends F> on X {
  int runX() => this.call(3);
  int tornX() { final g = this.call; return g(4); }
}
typedef G = String Function<T>(T);
extension SeenG on G {
  String runG() => this.call('a') + this.call<num>(1);
  String tornG() { final String Function(int) g = this.call; return g(4); }
}
int neg(int x) => -x;
String show<T>(T x) => '$T $x ';
void main() {
  final Function f = neg;
  print([f.run(), f.torn(), f.type(), f.cascade(), f.closure(), f.given()]);
  print([neg.runF(), neg.tornF(), neg.same(), SeenF(neg).given(), neg.self(7)]);
  print([neg.runW(), neg.tornW(), neg.runX(), neg.tornX()]);
  print([show.runG(), show.tornG()]);
}
