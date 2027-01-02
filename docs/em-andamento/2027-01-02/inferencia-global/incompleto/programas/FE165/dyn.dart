class A {
  int foo = 1;
  int bar(int x) => x + foo;
}
extension D on dynamic {
  Object? read() => foo;
  Object? run() => bar(2);
  Object? write() { foo = 5; foo += 2; return foo; }
}
extension B<T extends dynamic> on T {
  Object? readT() => foo;
  Object? runT() => bar(2);
  Object? writeT() { foo = 6; foo++; return foo; }
}
void main() {
  final a = A();
  print([D(a).read(), D(a).run(), D(a).write()]);
  print([a.readT(), a.runT(), a.writeT()]);
}
