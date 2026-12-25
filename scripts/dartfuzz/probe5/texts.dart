import 'dart:math';

class A {}

void main() {
  Object o = A();
  print('$o ${[1, 2.5]} ${Random(1)}');
  try {
    (null as dynamic).x;
  } catch (e) {
    print(e);
  }
}
