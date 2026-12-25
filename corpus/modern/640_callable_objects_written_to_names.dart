// requer-dart: 3.13
// Callable objects written by a `for`-`in` to a field, a setter or a top-level
// variable, and by a compound assignment to a setter whose getter has another
// type. The front end of 3.6.2 refuses these programs, or stops on them (UP65).
typedef F = int Function(int);
typedef Generic = T Function<T>(T);

T id<T>(T x) => x;

class Callable {
  final int n;
  const Callable(this.n);
  int call(int x) => x + n;
}

class GenericCallable {
  X call<X>(X x) {
    print('call<$X>');
    return x;
  }
}

extension type E(int n) {
  int call(int x) => x * n;
}

class Value {
  Callable operator +(int i) => Callable(i);
  Generic operator -(int i) => id;
}

late F top;
Value get stepped => Value();
set stepped(F f) => print('stepped ${f(1)}');

class Holder {
  late F field;
  late final F once;
  static late F shared;
  static Value get counter => Value();
  static set counter(F f) => print('counter ${f(1)}');
  Value get step => Value();
  set step(F f) => print('step ${f(1)}');
  set accessor(F f) => print('accessor ${f(2)}');

  void run() {
    for (field in <Callable>[Callable(1)]) print(field(3));
    for (field in <GenericCallable>[GenericCallable()]) print(field(3));
    for (once in <E>[E(2)]) print(once(3));
    for (shared in <Callable>[Callable(3)]) print(shared(3));
    for (accessor in <Callable>[Callable(4)]) {}
    step += 1;
    step -= 1;
    this.step++;
  }
}

void main() {
  for (top in <Callable>[Callable(5)]) print('${top is Callable} ${top(1)}');
  for (top in <E>[E(6)]) print(top(1));
  for (stepped in <Callable>[Callable(7)]) {}
  Holder().run();
  stepped += 1;
  stepped--;
  Holder.counter += 2;
  Holder.counter++;
  final holder = Holder();
  holder.step += 3;
  print((holder.step += 4) is Callable);
  print(holder.step++ is Value);

  // The write of the function promotes the variable.
  F? f;
  for (f in <Callable>[Callable(8)]) {
    print(f(1));
  }
  for (f in <Generic>[id]) {
    print('${f is Generic} ${f(1)}');
  }
}
