typedef F = int Function(int);
String name<T>(T x) => "$T ";
extension Seen on Function {
  String t() => name((call)) + name([call]);
  String h() => name((hashCode)) + name((toString())) + name((runtimeType)) + name((call(3)));
}
extension SeenW<W extends Function> on W {
  String tw() => name((call)) + name([call]);
}
extension SeenF on F {
  String tf() => name((call)) + name((call(3)));
}
extension SeenX<X extends F> on X {
  String tx() => name((call)) + name((call(3)));
}
extension D on dynamic {
  String td() => name((hashCode)) + name((toString())) + name((runtimeType)) + name((isEven)) + name((toString));
  String ts() => name((toString(x: 3)));
  String ta() => '${this == 3} ${noSuchMethod is Function}';
}
extension B<T extends dynamic> on T {
  String tb() => name((hashCode)) + name((toString())) + name((isEven)) + name((toString));
}
class O { String toString({int x = 0}) => 'O$x'; }
int neg(int x) => -x;
void main() {
  final Function f = neg;
  print(f.t());
  print(f.h());
  print(neg.tw());
  print(neg.tf());
  print(neg.tx());
  print(D(2).td());
  print(D(O()).ts());
  print(D(3).ta());
  print(2.tb());
}
