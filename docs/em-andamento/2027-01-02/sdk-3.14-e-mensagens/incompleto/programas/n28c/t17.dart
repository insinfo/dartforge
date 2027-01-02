// @dart=2.16
enum E { a(() async { await x; }) }
void main() { print(E.a); }
