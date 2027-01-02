// A `late` field that a constructor reads through a getter.
class Box {
  final int? held;
  Box(this.held);
}

abstract class Reader implements Box {
  late int? ready;

  Reader() {
    print(this.held);
    ready = 42;
  }
}

class Concrete extends Reader {
  @override
  int? get held => ready;
}

void run() {
  try {
    Concrete();
    print('constructed');
  } catch (e) {
    print('error');
  }
}
