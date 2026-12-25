// The bounds and the parameters of a generic function type take part in the inference of the
// type arguments of a call.
void f<T>(void Function<X extends T>() g) => print(T);
void g<X extends num>() {}
void h<T>(T Function<X>(X) g) => print(T);
Y k<Y>(Y y) => y;
Y kn<Y extends num>(Y y) => y;
void hn<T>(T Function<X extends num>(X) g) => print(T);
List<Y> kl<Y>(Y y) => [y];
void hp<T>(void Function<X>(X, T) g) => print(T);
void kp<Y>(Y y, Y z) {}
void ki<Y>(Y y, int z) {}
void hb<T, S>(T Function<X extends S>(S) g) => print('$T $S');
int kb<Y extends String>(String s) => 1;
void hv<T>(void Function<X extends T>(X) g) => print(T);
void kv<Y extends List<int>>(Y y) {}
void hf<T>(void Function<X extends Comparable<X>>(T) g) => print(T);
void kf<Y extends Comparable<Y>>(int y) {}
void main() {
  f(g);
  h(k);
  hn(kn);
  h(kl);
  hp(kp);
  hp(ki);
  hb(kb);
}
