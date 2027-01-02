class A {
  dynamic foo = 1;
  dynamic fun = (int x) => x * 10;
  T id<T>(T x) => x;
  String call(int x) => 'called $x';
  @override
  dynamic noSuchMethod(Invocation i) => '${i.memberName == #missing} ${i.positionalArguments}';
}
int top = 0;
int get shared => ++top;
extension D on dynamic {
  Object? forms() {
    this.foo = 5;
    this.foo += 2;
    final before = this.foo++;
    final after = --this.foo;
    this.foo ??= 3;
    final kept = this.foo;
    this.foo = null;
    this.foo ??= 9;
    for (final x in [7, 8]) { this.foo = x; }
    return [before, after, kept, this.foo, this.foo..toString()];
  }
  Object? calls() => [this.fun(4), this.call(2), this.id<num>(3), this.missing, this.missing(1), shared, this.hashCode is int];
  Object? inside() => [for (final x in [1, 2]) () => this.foo + x].map((f) => f()).toList();
  Object? local() { int f(int n) => n == 0 ? this.foo : f(n - 1); return f(2); }
  Object? torn() { final c = this.call; return c(6); }
  Object? text() => '${this.foo} ${this.foo.runtimeType}';
  Object? shown() { final top = this.foo; return top; }
}
extension B<T extends dynamic> on T {
  Object? typed(Object? v) { this.foo = v; return this.foo is T; }
  Object? calledT() => this.call(1);
}
void main() {
  final a = A();
  print(D(a).forms());
  print(D(a).calls());
  print(D(a).inside());
  print(D(a).local());
  print(D(a).torn());
  print(D(a).text());
  print(D(a).shown());
  print([B<A>(a).typed(3), B<A>(a).calledT()]);
  final dynamic f = (int x) => x + 1;
  print([D(f).torn(), B<dynamic>(f).calledT()]);
  try {
    print(D(3).inside());
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
  try {
    D('s').forms();
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}
