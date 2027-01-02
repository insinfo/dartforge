typedef F = int Function(int);
String name<T>(T x) => "$T ";
extension Seen on Function {
  String t() => name((this.call)) + name([this.call]);
  String h() => name((this.hashCode)) + name((this.toString())) + name((this.runtimeType)) + name((this.call(3)));
}
extension SeenW<W extends Function> on W {
  String tw() => name((this.call)) + name([this.call]);
}
extension SeenF on F {
  String tf() => name((this.call)) + name((this.call(3)));
}
extension SeenX<X extends F> on X {
  String tx() => name((this.call)) + name((this.call(3)));
}
extension D on dynamic {
  String td() => name((this.hashCode)) + name((this.toString())) + name((this.runtimeType)) + name((this.isEven)) + name((this.toString));
  String ts() => name((this.toString(x: 3)));
  String ta() => '${this == 3} ${this.noSuchMethod is Function}';
}
extension B<T extends dynamic> on T {
  String tb() => name((this.hashCode)) + name((this.toString())) + name((this.isEven)) + name((this.toString));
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
