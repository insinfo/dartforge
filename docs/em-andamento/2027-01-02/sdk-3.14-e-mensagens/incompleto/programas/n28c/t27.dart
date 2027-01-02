// @dart=2.16
enum E { a(() { return; break; continue; yield 1; }) }
void main() { print(E.a); }
