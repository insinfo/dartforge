class O { String toString({int x = 0}) => 'O$x'; }
extension B<T extends dynamic> on T {
  String b1() => '${toString(x: 3)}';
  String b2() => '${this.toString(x: 3)}';
}
void main() { print(O().b1()); print(O().b2()); }
