// erro-de-compilacao
// The instances of a class with this annotation are shared by the isolates of
// a program: a field that can change is an error of the VM's front end.
@pragma('vm:deeply-immutable')
final class Point {
  int x;
  Point(this.x);
}

void main() {
  print(Point(1).x);
}
