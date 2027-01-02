mixin Compares on Object {
  bool differs(Object other) => super != other;
}

class Point with Compares {}

void main() {
  final p = Point();
  print(p.differs(p));
  print(p.differs(1));
}
