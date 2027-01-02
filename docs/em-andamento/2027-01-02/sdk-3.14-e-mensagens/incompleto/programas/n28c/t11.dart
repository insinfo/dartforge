// @dart=2.16
enum E { a({...?x, for (;;) 1: 2}) }
void main() { print(E.a); }
