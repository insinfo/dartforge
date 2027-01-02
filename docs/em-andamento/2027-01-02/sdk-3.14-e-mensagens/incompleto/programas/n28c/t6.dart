// @dart=2.16
enum E { a(() { @A<int>() var x = 1; }) }
void main() { print(E.a); }
