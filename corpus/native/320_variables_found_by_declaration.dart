// A captured variable, the initializer of a `late` local and a local constant
// are found by declaration: another variable of the same name in scope where
// the closure is called or the initializer runs is not the one they use.
int direct() {
  int x = 1;
  int f() => x;
  {
    int x = 2;
    int g() => f() + x;
    return g();
  }
}

int written() {
  int x = 1;
  void up() => x++;
  {
    int x = 10;
    up();
    x += 1;
    up();
    print('inner $x');
  }
  return x;
}

int lateCaptured() {
  int y = 42;
  late int x = y + 1;
  int Function(int) f = (int y) => x + y;
  return f(10);
}

int lateSameScope() {
  int y = 5;
  late final int x = y * 2;
  {
    int y = 100;
    return x + y;
  }
}

int lateOfLate() {
  int a = 1;
  late int b = a + 1;
  late int c = b + a;
  int g(int a, int b) => c + a + b;
  return g(100, 1000);
}

int recursive(int n) {
  int x = n;
  int f(int n) => n == 0 ? x : f(n - 1);
  return n == 0 ? f(3) : f(2) + recursive(n - 1);
}

Future<int> later() async {
  int x = 7;
  late int z = x + 1;
  await null;
  int f() => x + z;
  {
    int x = 70, z = 700;
    await null;
    return f() + x + z;
  }
}

Iterable<int> generated() sync* {
  int x = 1;
  int f() => x;
  for (var i = 0; i < 3; i++) {
    int x = i * 10;
    yield f() + x;
  }
}

List<Object> constants() {
  const x = 1;
  final r = <Object>[];
  {
    const x = 2;
    r.add(const [x]);
  }
  r.add(const [x]);
  for (const x = 3; r.length < 3;) {
    r.add(const [x]);
  }
  Object f() {
    const x = 4;
    return const [x];
  }

  r.add(f());
  r.add(const [x]);
  switch (0) {
    case 0:
      const x = 5;
      r.add(const {x: x});
  }
  r.add(const [x, '$x']);
  return r;
}

void main() async {
  print(direct());
  print(written());
  print(lateCaptured());
  print(lateSameScope());
  print(lateOfLate());
  print(recursive(3));
  print(await later());
  print(generated().toList());
  print(constants());
}
