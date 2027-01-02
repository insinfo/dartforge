String name<T>(T x) => '$T ';
class O {
  String toString({int x = 0}) => 'O$x';
  dynamic noSuchMethod(Invocation i, [int k = 0]) => 'nsm$k';
}
extension D on dynamic {
  String d1() => name(toString(x: 3)) + '${toString(x: 3)}';
  String d2() => name(this.toString(x: 3)) + '${this.toString(x: 3)}';
  String d3() => name(noSuchMethod(Invocation.getter(#a), 4)) + '${noSuchMethod(Invocation.getter(#a), 4)}';
  String d4() => name(toString()) + toString();
}
extension B<T extends dynamic> on T {
  String b1() => name(hashCode) + name(toString()) + name(runtimeType) + name(toString);
  String b2() => '${hashCode is int} ${toString()} ${[runtimeType].length} ${toString is Function}';
}
void main() {
  print(D(O()).d1());
  print(D(O()).d2());
  print(D(O()).d3());
  print(D(O()).d4());
  print(B<O>(O()).b1());
  print(B<O>(O()).b2());
}
