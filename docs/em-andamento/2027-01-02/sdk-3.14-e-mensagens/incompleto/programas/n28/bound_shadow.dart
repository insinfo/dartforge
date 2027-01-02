// @dart=2.13
typedef F = void Function<T>(T);
class C<F, X extends F> {}
void main() { print(C<num, int>() is C<num, int>); }
