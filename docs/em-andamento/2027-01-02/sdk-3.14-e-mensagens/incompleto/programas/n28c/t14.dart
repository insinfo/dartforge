// @dart=2.16
enum E { a(#a.b), b(x?.y ?? z!, [1][0]) }
void main() { print(E.a); }
