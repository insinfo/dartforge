class A {
  int foo = 1;
  int bar(int x) => x + foo;
}
extension D on dynamic {
  Object? read() => this.foo;
  Object? run() => this.bar(2);
  Object? write() { this.foo = 5; this.foo += 2; return this.foo; }
}
extension B<T extends dynamic> on T {
  Object? readT() => this.foo;
  Object? runT() => this.bar(2);
  Object? writeT() { this.foo = 6; this.foo++; return this.foo; }
}
void main() {
  final a = A();
  print([D(a).read(), D(a).run(), D(a).write()]);
  print([a.readT(), a.runT(), a.writeT()]);
}
