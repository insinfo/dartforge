void f(int Function(String)? a, {int Function()? b}) {}
int? g(String s) => 1;
int Function(String)? h() => null;
void main() {
  print(f);
  print(f.runtimeType);
  print(<int Function(String)?>[].runtimeType);
  print(g.runtimeType);
  print(h.runtimeType);
  print(<(int, int Function()?)>[].runtimeType);
  print(<int? Function()?>[].runtimeType);
  print(<T Function<T>(T)?>[].runtimeType);
  try { (f as dynamic)(1); } catch (e) { print(e); }
}
