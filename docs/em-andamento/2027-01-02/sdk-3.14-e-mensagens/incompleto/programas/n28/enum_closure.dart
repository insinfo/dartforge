// @dart=2.16
enum E { a(() { int x = "a"; return y; }) }
void main() { print(E.a); }
