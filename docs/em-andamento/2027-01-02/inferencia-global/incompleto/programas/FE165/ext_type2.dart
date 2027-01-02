typedef F = int Function(int);
extension type P(F f) {}
extension OnP on P { Object? run() => f(3); }
extension type Q(dynamic f) { Object? run() => f.foo; }
extension type S(F f) { 
  int go(int x) => f(x);
  int go2() => go(2);
}
extension type S2(F f) implements S { int go3() => go(3); int go4() => f(4); }
extension OnS<T extends S> on T { String run() => '${[go(1)]} ${[go2()].runtimeType == [1].runtimeType}'; }
void main() { print(P((x) => -x).run()); print(S2((x) => -x).go3()); print(S2((x) => -x).go4()); print(S((x) => -x).run()); }
