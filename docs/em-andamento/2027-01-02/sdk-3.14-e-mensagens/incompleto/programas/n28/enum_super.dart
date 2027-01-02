// @dart=2.16
enum E { a(switch (1) { _ => 2 }) }
void main() { print(E.a); }
