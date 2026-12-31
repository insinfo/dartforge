class C<X extends L<int>> {}
typedef L<T> = List<Undefined1>;
class D<X extends M> {}
typedef M<T> = List<Undefined2>;
void main() => print([C, D]);
