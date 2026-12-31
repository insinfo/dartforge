import 'lib.dart' deferred as delayed;
@delayed.C.other(4)
@delayed.c
void main() {
  const a = delayed.C(1);
  print(a);
  print(const [delayed.C.other(2)]);
}
void f([Object x = delayed.C(1), Object y = delayed.C.k]) {}
