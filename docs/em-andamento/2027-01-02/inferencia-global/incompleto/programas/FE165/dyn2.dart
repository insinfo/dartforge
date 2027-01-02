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
    foo = 5;
    foo += 2;
    final before = foo++;
    final after = --foo;
    foo ??= 3;
    final kept = foo;
    foo = null;
    foo ??= 9;
    for (foo in [7, 8]) {}
    return [before, after, kept, foo, foo..toString()];
  }
  Object? calls() => [fun(4), call(2), id<num>(3), missing, missing(1), shared, hashCode is int];
  Object? inside() => [for (final x in [1, 2]) () => foo + x].map((f) => f()).toList();
  Object? local() { int f(int n) => n == 0 ? foo : f(n - 1); return f(2); }
  Object? torn() { final c = call; return c(6); }
  Object? text() => '$foo ${foo.runtimeType}';
  Object? shown() { final top = foo; return top; }
}
extension B<T extends dynamic> on T {
  Object? typed(Object? v) { foo = v; return foo is T; }
  Object? calledT() => call(1);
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
