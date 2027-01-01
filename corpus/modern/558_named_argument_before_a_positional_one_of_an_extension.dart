// requer-dart: 3.13
// The named argument of an extension member, written before a positional one
// that changes the variable it reads. The tools of 3.6.2 read the new value.
extension X on int {
  String show(Object? p, {Object? a}) => '$this $p a=$a';
}

void main() {
  var x = 1;
  int change() {
    x = 2;
    return 20;
  }

  print(5.show(a: x, change()));
  x = 1;
  print(x.show(a: x, change()));
  x = 1;
  print(X(x).show(a: x, change()));
  x = 1;
  print(x.show(change(), a: x));
}
