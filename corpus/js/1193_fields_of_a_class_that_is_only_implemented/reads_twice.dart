// A getter read as many times as it is written.
class Box {
  final int? held;
  Box(this.held);
}

abstract class Reader implements Box {
  void show() {
    print(this.held);
    print(this.held);
  }
}

class Counter extends Reader {
  int calls = 0;

  @override
  int get held => ++calls;
}

void run() {
  final c = Counter();
  c.show();
  print(c.calls);
}
