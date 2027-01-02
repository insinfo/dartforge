// `o.f(…)`, where the getter `call` of the value of `f`, of an extension or of an extension
// type, gives the function itself: a member of the class of `o` is read after the arguments.
class C {}
extension on C {
  int Function(int) get call { print('call'); return (x) => x; }
}
extension type X(int i) {
  int Function(int) get call { print('xcall'); return (x) => x + i; }
}
class H {
  C get f { print('f'); return C(); }
  X get x { print('x'); return X(10); }
  C? get n { print('n'); return C(); }
  void inside() { print(f(arg())); print(x(arg())); }
}
C get top { print('top'); return C(); }
X get xtop { print('xtop'); return X(20); }
int arg() { print('arg'); return 1; }
void main() {
  print(H().f(arg()));
  print(H().x(arg()));
  print((H().f)(arg()));
  print(H().n!(arg()));
  H().inside();
  print(top(arg()));
  print(xtop(arg()));
  H? h = [H(), null].first;
  print(h?.f(arg()));
  print(h?.x(arg()));
}
