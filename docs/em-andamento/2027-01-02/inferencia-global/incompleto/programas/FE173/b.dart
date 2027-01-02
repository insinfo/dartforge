typedef F = int Function(int);
extension D on dynamic {
  static void s() { foo; foo(); foo = 1; hashCode; toString(); hashCode = 1; }
}
extension S on Function {
  static void s() { call; call(1); call = 1; foo; foo(); foo = 1; hashCode; }
}
extension SF on F {
  static void s() { call; call(1); call = 1; foo; foo(); foo = 1; hashCode; }
}
extension W<X extends Function> on X {
  static void s() { call; call(1); foo; foo(); foo = 1; hashCode; }
}
extension R on (int, {int n}) {
  static void s() { $1; n; n(1); zed; zed(); n = 1; }
}
extension Q on F? {
  static void s() { call; foo; foo(); foo = 1; hashCode; }
}
extension N on int? {
  static void s() { isEven; foo; foo(); foo = 1; hashCode; }
}
extension V on Never {
  static void s() { foo; foo(); foo = 1; hashCode; }
  void i() { foo; foo(); foo = 1; hashCode; }
}
extension L on Null {
  static void s() { foo; foo(); foo = 1; hashCode; }
  void i() { foo; foo(); foo = 1; hashCode; }
}
extension Y<T> on T {
  static void s() { foo; foo(); foo = 1; hashCode; }
  void i() { foo; foo(); foo = 1; hashCode; }
}
extension Z<T extends int> on T {
  static void s() { foo; isEven; isEven(); foo = 1; isEven = true; }
  void i() { foo; isEven; foo(); foo = 1; isEven = true; }
}
extension K on Object? {
  void i() { foo; foo(); foo = 1; hashCode = 1; hashCode; }
}
extension I on F {
  void i() { call = 1; foo = 1; hashCode = 1; }
}
extension J on Function {
  void i() { call = 1; foo = 1; hashCode = 1; }
}
extension J2<X extends Function> on X {
  void i() { call = 1; foo = 1; hashCode = 1; }
}
extension J3<X extends dynamic> on X {
  void i() { hashCode = 1; }
  static void s() { foo; foo(); foo = 1; hashCode; }
}
extension O<T> on Future<T> {
  static void s() { foo; then; foo(); foo = 1; }
}
void main() {}
