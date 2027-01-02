// @dart=2.16
enum E { a(() { extension type X(int i) {} }) }
void main() { print(E.a); }
