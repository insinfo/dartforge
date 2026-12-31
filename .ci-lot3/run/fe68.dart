import 'lib.dart' deferred as d;
@d.C.k
void main() {
  print(const d.C(1));
  print(const [d.C(2)]);
  print(const d.C.other(3));
}
@d.C(1)
void f([Object x = const d.C(3)]) {
  switch (x) {
    case const d.C(4): print(x);
    case d.C.k: print(x);
  }
}
