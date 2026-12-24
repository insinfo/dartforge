// The type of a tear-off, of a getter and of a field seen through a receiver
// whose arguments mention the parameters of the enclosing class: `C<B, A>` and
// `C<List<A>, B>` inside `C<A, B>`.
class C<A, B> {
  void Function<R>(A, R) field = <R>(A a, R r) => print('field $A $B $R');
  String f<R>(A a, B b, R r) => '$A $B $R $a $b $r';
  R m<R>(void Function(A) f, B b, R r) => r;
  void Function<R>(A, R) get cb => <R>(A a, R r) => print('cb $A $B $R');
  void Function(A) get plain => (A a) => print('plain $a');
  void swapped(C<B, A> o, A a, B b) {
    String Function(B, A, int) t = o.f;
    print(t(b, a, 1));
    int Function(void Function(B), A, int) u = o.m;
    print(u((_) {}, a, 2));
    void Function(B, int) w = o.cb;
    print(w.runtimeType);
    w(b, 3);
    void Function(B, String) v = o.field;
    print(v.runtimeType);
    v(b, 's');
    void Function(B) p = o.plain;
    p(b);
  }

  void nested(C<List<A>, B> o, A a, B b) {
    String Function(List<A>, B, int) t = o.f;
    print(t([a], b, 1));
    void Function(List<A>, int) w = o.cb;
    print(w.runtimeType);
    void Function(List<A>, int) v = o.field;
    print(v.runtimeType);
  }
}

class D<X, Y> extends C<Y, X> {
  void sub(D<Y, X> o) {
    void Function(X, int) w = o.cb;
    print(w.runtimeType);
    void Function(X, int) v = o.field;
    print(v.runtimeType);
  }

  void sub2(D<List<X>, List<Y>> o) {
    void Function(List<Y>, int) w = o.cb;
    print(w.runtimeType);
  }
}

void main() {
  C<int, String>().swapped(C<String, int>(), 7, 'b');
  C<int, String>().nested(C<List<int>, String>(), 8, 'c');
  D<int, String>().sub(D<String, int>());
  D<int, String>().sub2(D<List<int>, List<String>>());
  final C<Object, Object> wide = C<int, String>();
  try {
    void Function(Object, int) w = wide.cb;
    print(w);
  } on TypeError {
    print('TypeError cb');
  }
  try {
    void Function(Object, int) w = wide.field;
    print(w);
  } on TypeError {
    print('TypeError field');
  }
}
