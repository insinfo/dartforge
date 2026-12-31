import 'lib.dart' deferred as d;
import 'lib.dart' as p;
@d.C(1)
@d.C.other(1)
@d.X(1)
@d.X.two()
@d.TC(1)
@d.G<int>(1)
@d.G<int>.named(1)
@d.En.a
@d.X.k
@d.c
@p.C(1)
class A<
  @d.c T> {
  @d.C(1)
  int f = 0;
  void m(
    @d.C.k int p) {}
}
void f([Object x = const d.C(3),
  Object y = d.C(1),
  Object z = d.C.k]) {
  @d.c
  var v = 1;
  switch (x) {
    case const d.C(4): print(v);
    case d.C.k: print(v);
  }
}
void main() {
  print(const d.X(1));
  print(const [d.TC(1)]);
  f();
}
