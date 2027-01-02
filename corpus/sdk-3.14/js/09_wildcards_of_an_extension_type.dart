// Type parameters named `_` bind nothing (Dart 3.7), and an extension type may have two: the
// constructor as a value had two parameters with one name, a syntax error.
extension type F<_, _>(int l) {
  F.twice(int l) : this(l * 2);
  int get n => l + 1;
}
extension type G<_, _, v>(v l) {}
void main() {
  final f = F<int, String>.new;
  print(f(1).n);
  print(F<int, int>.twice(2).n);
  print(G<int, int, String>.new('a').l);
  final g = G<int, int, String>.new;
  print(g('b').l);
}
