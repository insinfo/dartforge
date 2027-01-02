String name<T>(T x) => '$T $x ';
class A {
  int add(int x, {int by = 0}) => x + by;
  T same<T>(T x) => x;
  int Function(int) get twice => (x) => x * 2;
}
extension OnA<T extends A> on T {
  String run() => name(this.add(1, by: 2)) + name(this.same(3)) + name(this.twice(4)) + name([this.add(1)]);
  String more() => name(this.same<num>(3)) + name(this.hashCode is int) + name([this.toString()].length);
}
extension OnInt<T extends int> on T {
  String run() => name(this.abs()) + name([this.abs()]) + name(this.toDouble()) + name(this.compareTo(1));
}
extension OnList<E, T extends List<E>> on T {
  String run() => name(this.sublist(1)) + name(this.map((x) => '$x').toList()) + name(this.indexOf(this.last));
}
extension OnRecord on (int Function(int), {String Function(int) n}) {
  String run() => name(this.$1(1)) + name(this.n(2)) + name([this.$1(3)]) + name([this.n(4)]);
  String read() => name([this.$1].length) + name(this.$1 == this.$1) + name(this.hashCode == this.hashCode);
}
extension OnRecords<R extends (int Function(int), {String Function(int) n})> on R {
  String run() => name(this.$1(1)) + name(this.n(2)) + name([this.$1(3)]) + name([this.n(4)]) + name(this.toString() is String);
}
C make(int i) => C();
class C {
  String go() => name(make(1)) + name([make(2)]);
}
extension Make<X extends C> on X {
  X make(int i) => this;
  String go2() => name([make(1)].length) + name(this.go() is String);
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
