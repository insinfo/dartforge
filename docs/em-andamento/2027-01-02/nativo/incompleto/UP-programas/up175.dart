import 'dart:async';
void main() {
  const Object x = (1, 2);
  const a = x is FutureOr<(int, int)>;
  const b = x is (int, int);
  print('$a $b');
}
