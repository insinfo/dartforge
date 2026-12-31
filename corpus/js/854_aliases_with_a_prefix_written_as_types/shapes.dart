class Pair<A, B> {
  final A first;
  Pair(this.first);
  Pair.named(this.first);
}

typedef Same<T> = Pair<T, T>;
typedef Turned<A, B> = Pair<B, A>;
typedef Call<T> = T Function(T);
typedef Record<T> = (T, {List<T> all});

extension type Items<T>(List<T> value) {}

typedef Wrapped<T> = Items<T>;

T same<T>(T value) => value;
