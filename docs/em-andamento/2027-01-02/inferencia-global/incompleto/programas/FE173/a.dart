typedef F = int Function(int);
extension SF on F {
  void reads() { foo; call('a'); }
}
extension R on (int, {int n}) {
  void reads() { $2; n = 2; zed; zed(); }
}
extension W<X extends Function> on X {
  void reads() { foo; foo(1); }
}
void main() {}
