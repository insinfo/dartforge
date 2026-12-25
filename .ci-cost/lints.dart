import 'dart:math';
import 'dart:async' show Timer;
int unusedTop = 1;
void _unused() {}
class A { final int x; A(this.x); @override int foo() => 1; }
void main() {
  int? n = 3;
  var unusedLocal = 1;
  if (n != null && n != null) print(n!);
  print(n?.isEven);
  Object o = 1;
  print(o as Object);
  dynamic Foo_bar = 1;
  print((o is Object));
  Future.value(1);
  return;
  print('dead');
}
