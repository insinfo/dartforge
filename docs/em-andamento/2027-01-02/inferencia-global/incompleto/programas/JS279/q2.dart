// A tear-off of a generic function that a constant of an enum gives to its constructor.
T first<T extends num>(T a, T b) => a > b ? a : b;
enum E { a(first); const E(this.run); final int Function(int, int) run; }
void main() { print(E.a.run(3, 4)); }
