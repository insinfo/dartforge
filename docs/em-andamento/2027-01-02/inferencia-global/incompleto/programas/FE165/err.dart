typedef F = int Function(int);
String name<T>(T x) => '$T ';
extension D on dynamic {
  String object() => name(hashCode) + name(toString()) + name(runtimeType) + name(toString);
  String shaped() => name(toString(x: 3));
  int typed() => hashCode.isEvenn;
  void writes() { foo = 1; foo += 2; foo++; foo ??= 3; hashCode = 2; for (foo in [1]) {} }
  void reads() { foo; foo.bar; foo(1); foo.bar(1); foo?.bar; foo..bar; }
}
extension B<T extends dynamic> on T {
  String shaped() => name(toString(x: 3)) + name(this.toString(x: 3));
  void reads() { foo; foo = 1; bar(1); hashCode; }
}
extension S on Function {
  void reads() { call; call(1); call..toString(); foo; foo(); final int x = call; hashCode; }
}
extension W<X extends Function> on X {
  void reads() { call; call(1); foo; foo(1); }
}
extension SF on F {
  void reads() { call; call(1); call('a'); foo; final int x = call; final int y = call(1); }
}
extension SX<X extends F> on X {
  void reads() { call; call(1); foo; }
}
extension U on Undefined {
  void reads() { foo; foo(1); foo = 2; }
}
extension R on (int, {int n}) {
  void reads() { $1; n; $2; n = 2; }
}
void main() {}
