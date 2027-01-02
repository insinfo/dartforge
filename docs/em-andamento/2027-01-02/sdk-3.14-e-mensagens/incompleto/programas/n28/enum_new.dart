// @dart=2.14
class C {}
enum E { a(C.new) }
void main() { print(E.a); }
