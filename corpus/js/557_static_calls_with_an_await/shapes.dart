class Shape {
  final int side;
  Shape.named(this.side);
  factory Shape.made(int side) => Shape.named(side * 2);
  static String method(int i) => 'shape $i';
}

String top(int i) => 'top $i';
String Function(int) get getter => (i) => 'getter $i';
