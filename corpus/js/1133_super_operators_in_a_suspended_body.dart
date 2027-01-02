// `super[i]`, `super[i] = v` and the compound forms in an `async` body, a generator
// and a constructor: the operators of the superclass, on this object.
class A {
  final list = [1, 2, 3];
  int field = 5;
  int operator [](int i) => list[i];
  void operator []=(int i, int v) => list[i] = v;
}

class B extends A {
  B();

  B.changed() {
    super[0] = 7;
    super[1]++;
    print(super[1]);
  }

  int operator [](int i) => -1;
  void operator []=(int i, int v) => throw 'B';

  Future<int> read(int i) async {
    await null;
    return super[i];
  }

  Future<void> write(int i) async {
    await null;
    super[i] = 9;
  }

  Future<int> compound(int i) async {
    await null;
    super[i] += 4;
    super.field += 2;
    return ++super[i] + super.field;
  }

  Iterable<int> each() sync* {
    for (var i = 0; i < 3; i++) yield super[i];
  }

  Stream<int> last() async* {
    super[2]--;
    yield super[2];
  }
}

void main() async {
  final b = B();
  print(await b.read(1));
  await b.write(1);
  print(b.list);
  print(await b.compound(2));
  print(b.list);
  print(b.each().toList());
  print(await b.last().toList());
  print(B.changed().list);
}
