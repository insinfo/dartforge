// @dart=2.16
enum E { a(() { var (q, w) = 1; }) }
void main() { print(E.a); }
