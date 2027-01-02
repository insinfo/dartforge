enum A<T> { a<int>(); final Object? v = 1 is T; }
enum B<T> { a<int>(); const B(); final Object? v = 1 is T; }
enum C<T> { a<int>.n(); const C.n(); final Object? v = 1 is T; }
enum D { a; final Object? v = 1 ~/ 0; }
enum E { a; const E(); final Object? v = 1 ~/ 0; }
enum F { a(1); const F(int x); final Object? v = 1 ~/ 0; }
mixin M {}
enum G with M { a; final Object? v = 1 ~/ 0; }
class H { const H(); final Object? v = 1 ~/ 0; }
void main() {}
