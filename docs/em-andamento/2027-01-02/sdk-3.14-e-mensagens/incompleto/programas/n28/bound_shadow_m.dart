// @dart=2.13
typedef F = void Function<T>(T);
class B<F> { X identity<X extends F>(X x) => x; }
class Child extends B<num> {}
void main() { print(Child().identity<int>(42)); }
