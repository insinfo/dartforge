// A declared representation getter shadows a library name, and a parameter
// shadows both. An inherited representation getter is accessible through this
// while an unqualified inherited name defers to the library.
const x = 11;
extension type Base(int x) {
  int get bare => x;
  int get explicit => this.x;
  int local(int x) => x;
}
extension type Child(int y) implements Base {
  int get inherited => this.x;
  int get outer => x;
}
void main() {
  final c = Child(23);
  print(c.bare);
  print(c.explicit);
  print(c.local(37));
  print(c.inherited);
  print(c.outer);
  print(x);
}
