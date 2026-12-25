// Where a compound assignment, `++` or `--` writes a function, the result of
// the operator becomes one: an object by its `call`, a generic function by its
// instantiation. The value of the assignment is the function; that of `x++`,
// what was read.
typedef F = int Function(int);
typedef Generic = T Function<T>(T);

T id<T>(T x) => x;

class Callable {
  final int n;
  Callable(this.n);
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
  GenericCallable operator *(int i) => GenericCallable();
  E operator %(int i) => E(i);
  dynamic operator ~/(int i) => id<int>;
}

class Table {
  Value operator [](int i) => Value();
  void operator []=(int i, F f) => print('[$i] = ${f is Generic} ${f(10)}');

  void run() {
    this[0] += 1;
    this[1] -= 1;
  }
}

class Sub extends Table {
  @override
  void run() {
    super[0] += 2;
    super[1] -= 2;
    super[2]++;
  }
}

class Functions {
  Value operator [](int i) => Value();
  void operator []=(int i, Function f) => print(f is Callable);
}

extension Indexed on int {
  Value operator [](int i) => Value();
  void operator []=(int i, F f) => print('$this[$i] = ${f(10)}');
}

extension type Wrapped(int w) {
  Value operator [](int i) => Value();
  void operator []=(int i, F f) => print('w$w[$i] = ${f(10)}');
}

extension Steps on F {
  Callable operator +(int i) => Callable(i);
  Generic operator -(int i) => id;
}

extension NullableSteps on F? {
  Callable operator *(int i) => Callable(i);
}

F top = id;

class Holder {
  F field = id;
  static F shared = id;
}

void main() {
  final table = Table();
  table[0] += 1;
  table[1] -= 1;
  table[2] *= 1;
  table[3] %= 3;
  table[4]++;
  table[5]--;
  ++table[6];
  --table[7];
  table.run();
  Sub().run();

  print((table[0] += 1) is Callable);
  print((table[0] -= 1) is Generic);
  F f = table[0] += 5;
  print(f(1));
  print(table[0]++ is Value);
  print(++table[0] is Callable);
  F g = --table[0];
  print('${g is Generic} ${g(2)}');

  Table? nullable = table;
  nullable?[0] += 1;
  nullable?[0]--;
  table
    ..[0] += 1
    ..[1] -= 1;

  Functions()[0] += 1;
  3[0] += 1;
  Indexed(3)[1] -= 1;
  3[2]++;
  Wrapped(4)[0] += 1;
  Wrapped(4)[1] %= 2;
  Wrapped(4)[2]--;

  // A `dynamic` result is cast, and is not converted.
  table[0] ~/= 1;

  F local = (x) => x;
  local += 7;
  print(local(1));
  local -= 1;
  print('${local is Generic} ${local(1)}');
  print('${(local++)(1)} ${local(1)}');
  print('${(--local)(1)} ${local(1)}');
  F? empty;
  empty *= 3;
  print(empty(1));

  top += 1;
  print(top(1));
  top--;
  print('${top is Generic} ${top(1)}');
  final holder = Holder();
  holder.field += 2;
  print(holder.field(1));
  holder.field--;
  print(holder.field is Generic);
  Holder.shared += 3;
  print(Holder.shared(1));
  final functions = <F>[(x) => x];
  functions[0] += 4;
  print(functions[0](1));
  functions[0]--;
  print(functions[0] is Generic);
}
