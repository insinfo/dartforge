// The context of the value assigned to a local variable is the type that the variable
// was promoted to: a function literal takes its parameters and its result from it.
typedef F = List<int> Function();
typedef Gen = S Function<S>(S);

T id<T>(T x) => x;

class A {
  const A(this.n);
  final int n;
}

void parameters(Object o, Function k, num Function(int)? j) {
  if (o is int Function(int)) {
    o = (x) => x;
    print('${o is int Function(int)} ${o is int Function(String)}');
  }
  if (k is int Function(int)) {
    k = (x) {
      return x;
    };
    print('${k is int Function(int)} ${k is int Function(Object?)}');
  }
  if (k is A Function(A)) {
    k = (x) => A(x.n + 1);
    print(k(const A(1)).n);
  }
  if (j is int Function(int)) {
    j = (x) => x * 2;
    print('${j is int Function(int)} ${j(2)}');
  }
}

void results(List<int> ints, dynamic d) {
  List<Object> Function() f = () => ints;
  print(f is F);
  f = () => d;
  print('${f is F} ${f is List<Object> Function()}');
  if (f is F) {
    f = () => d;
    print(f is F);
    f = () {
      return d;
    };
    print('${f is F} ${f()}');
    f = () => <int>[7];
    print('${f is F} ${f()}');
  }
  f = () => ints;
  if (f is! F) return;
  f = () => d;
  print(f is F);
}

void interest(List<int> ints, dynamic d) {
  Object h = 1;
  if (h is F) print('never');
  final F written = () => ints;
  h = written;
  h = () => d;
  print('${h is F} ${h is List<Object> Function()}');
  h = (x) => x;
  print('${h is F} ${h is dynamic Function(dynamic)}');
}

void generic(Object q) {
  if (q is Gen) {
    q = <T>(x) {
      print([x] is List<num>);
      return x;
    };
    print('${q is Gen} ${q is Object? Function<T>(Object?)}');
    if (q is Gen) print(q<num>(3));
  }
  if (q is Gen) {
    q = <T>(T x) {
      final all = [x];
      print(all is List<num>);
      return all.first;
    };
    if (q is Gen) print(q<num>(4));
  }
}

int apply(int Function(int) f) => f(1);

void main() {
  parameters((int x) => x, (int x) => x, (int x) => x);
  parameters(1, (A a) => a, null);
  results([1], [2]);
  interest([1], [2]);
  generic(id);
  Object o = apply;
  if (o is int Function(int Function(int))) {
    o = (f) => f(5);
    print(o((x) => x + 1));
  }
}
