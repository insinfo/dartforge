// `super` of a mixin over a class that declares the field.
class View {
  int? get held => null;
}

class Box implements View {
  @override
  int? held;
}

mixin Read on View {
  int? read() => super.held;
}

class Concrete extends Box with Read {}

void run() {
  final c = Concrete();
  c.held = 42;
  print(c.held);
  print(c.read());
}
