String name<T>(T x) => '$T $x ';
class A {
  int add(int x, {int by = 0}) => x + by;
  T same<T>(T x) => x;
  int Function(int) get twice => (x) => x * 2;
}
extension OnA<T extends A> on T {
  String run() => name(add(1, by: 2)) + name(same(3)) + name(twice(4)) + name([add(1)]);
  String more() => name(same<num>(3)) + name(hashCode is int) + name([toString()].length);
}
extension OnInt<T extends int> on T {
  String run() => name(abs()) + name([abs()]) + name(toDouble()) + name(compareTo(1));
}
extension OnList<E, T extends List<E>> on T {
  String run() => name(sublist(1)) + name(map((x) => '$x').toList()) + name(indexOf(last));
}
extension OnRecord on (int Function(int), {String Function(int) n}) {
  String run() => name($1(1)) + name(n(2)) + name([$1(3)]) + name([n(4)]);
  String read() => name([$1].length) + name($1 == this.$1) + name(hashCode == this.hashCode);
}
extension OnRecords<R extends (int Function(int), {String Function(int) n})> on R {
  String run() => name($1(1)) + name(n(2)) + name([$1(3)]) + name([n(4)]) + name(toString() is String);
}
C make(int i) => C();
class C {
  String go() => name(make(1)) + name([make(2)]);
}
extension Make<X extends C> on X {
  X make(int i) => this;
  String go2() => name([make(1)].length) + name(go() is String);
}
void main() {
  print(A().run());
  print(A().more());
  print((-3).run());
  print([1, 2, 3].run());
  final r = ((int x) => -x, n: (int x) => 's$x');
  print(OnRecord(r).run());
  print(r.read());
  print(OnRecords(r).run());
  print(C().go2());
}
