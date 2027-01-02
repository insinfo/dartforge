String name<T>(T x) => '${T == int} ${T == num} ${T == double} $x; ';
extension E on int {
  String run() => name(clamp(1, 5)) + name(remainder(2)) + name(this.clamp(1, 5)) + name(this.remainder(2));
}
extension E2<T extends int> on T {
  String run2() => name(clamp(1, 5)) + name(remainder(2)) + name(this.clamp(1, 5)) + name(this.remainder(2));
}
class C<T> { T get(T x) => x; T value; C(this.value); }
extension E3<T, K extends C<T>> on K {
  String run3() => '${<T>[get(value)] is List<int>}';
}
void main() { print(7.run()); print(7.run2()); print(E3<int, C<int>>(C<int>(3)).run3()); }
