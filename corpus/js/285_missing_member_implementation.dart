// erro-de-compilacao
abstract class Shape {
  double area();
}

class Square extends Shape {}

void main() {
  print(Square());
}
