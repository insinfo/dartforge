class C<X extends L<int>> {}
typedef L<T> = List<Undefined>;
class D<X extends M> {}
typedef M<T> = List<Undefined4>;
void main() => print([C, D]);
