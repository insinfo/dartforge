// The words that are not reserved name functions, methods, variables and labels, after a
// type or not; `await` and `yield` outside `async` and generators.
int Function() => 1;

class Names {
  int Function() => 2;
  static List<T> as<T>(T x) => [x];
  int? is_() => null;
  int Function() Function2() => () => 3;
  Object? get late => null;
  void await() => print('method await');
}

abstract class Abstract {
  int Function();
}

class Concrete extends Abstract {
  int Function() => 4;
}

int withAwait(int a) {
  int calls = 0;
  await(int a) {
    calls += a;
  }

  await(a);
  await(0);
  return calls;
}

int withTypedAwait() {
  int await() => 5;
  return await() + await();
}

T withGenericAwait<T>(T x) {
  S await<S>(S y) => y;
  return await<T>(x);
}

int withYield(int yield) {
  int f(int yield) => yield + 1;
  yield:
  for (;;) {
    break yield;
  }
  return f(yield);
}

void callAwait(Names names) => names.await();

Future<int> beside() async {
  int inner() {
    var await = 6;
    return await + 1;
  }

  return await Future.value(inner());
}

void local() {
  void Function() => print('local');
  Function();
}

void main() async {
  print(Function());
  print(Names().Function());
  print(Names.as<int>(7));
  print(Names().Function2()());
  print(Names().late);
  callAwait(Names());
  print(Concrete().Function());
  print(withAwait(3));
  print(withTypedAwait());
  print(withGenericAwait('g'));
  print(withYield(1));
  print(await beside());
  int as() => 8;
  print(as());
  local();
  int Function(int) make() => (x) => x * 2;
  print(make()(9));
  int async() => 10;
  print(async());
  String dynamic() => 'dynamic';
  print(dynamic());
  T get<T>(T x) => x;
  print(get<int>(11));
}
