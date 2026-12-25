// Parentheses around a function type before `?`, at every place of a type.
class Box<T> {
  Type get type => T;
  Type get nullable => _type<T?>();
  Type get list => List<T?>;
}

Type _type<T>() => T;
typedef F = void Function();
typedef G = int Function(String)?;

T? h<T>(T? x, [T? Function(T?)? y]) => x;
void k({required F? a, G b}) {}

void main() {
  for (final b in [Box<F>(), Box<F?>(), Box<G>(), Box<(F?, {G g})>(), Box<int>(), Box<Null>()]) {
    print('${b.type} ${b.nullable} ${b.list} ${b.runtimeType}');
  }
  print(h.runtimeType);
  print(h<F>.runtimeType);
  print(h<int?>.runtimeType);
  print(k.runtimeType);
  print(_type<F? Function(G Function()?)?>());
  print(_type<Future<F?>?>());
  print(_type<X? Function<X extends F?>(X)?>());
  for (final Object? v in [1, null, main, () => 1]) {
    try {
      print(v as G);
    } catch (e) {
      print('$e'.contains('((String) => int)?'));
    }
  }
}
