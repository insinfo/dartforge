// `super` in a closure of an `async` body, of a generator and of a constructor, and in
// the initializer of a `late` local.
class A {
  int field = 3;
  int get g => 4;
  int m() => 5;
  int operator +(int x) => x;
  int operator [](int i) => i * 2;
}

class B extends A {
  final int value;
  int get g => -1;
  int m() => -1;
  int operator +(int x) => -x;
  int operator [](int i) => -1;

  B() : value = 0 {
    final read = () => super.g + super.m();
    print(read());
  }

  Future<int> suspended() async {
    await null;
    final read = () => super.g + super.m() + super.field + (super + 1);
    final write = () => super.field += super[4];
    write();
    return read();
  }

  Future<int> lateLocal() async {
    late final v = super.g + super.m();
    await null;
    return v;
  }

  Iterable<int> each() sync* {
    for (final i in [1, 2]) {
      int twice() => (() => super[i] + super.g)();
      yield twice();
    }
  }

  Stream<int> events() async* {
    yield [1, 2].map((i) => super[i]).reduce((a, b) => a + b);
  }
}

void main() async {
  final b = B();
  print(await b.suspended());
  print(await b.lateLocal());
  print(b.each().toList());
  print(await b.events().toList());
}
