// A nullable function type is written in parentheses: `(() => int)?` is not
// `() => int?`.
typedef N = void Function()?;
typedef Nested = int Function()? Function(int Function(int)?, {String Function()? z, void Function() a});
typedef G<T> = T? Function(T?);
typedef R = (void Function()?, {int Function()? x})?;
typedef Plain = int? Function();

class Box<T> {
  @override
  String toString() => '$T';
}

Type type<T>() => T;
T? generic<T>(T? x, [T? Function(T?)? y]) => x;
void f([void Function()? k, List<int Function()?>? l]) {}

void main() {
  for (final t in [N, Nested, G<void Function()>, G<int Function()?>, R, Plain]) {
    print(t);
  }
  print(Box<N>());
  print(Box<Future<int Function()?>?>());
  print(f.runtimeType);
  print(<N>[].runtimeType);
  print('${int.tryParse}');
  print(generic.runtimeType);
  print(type<X? Function<X extends N>(X)?>());
  dynamic d = 1;
  try {
    print(d as N);
  } catch (e) {
    print(e);
  }
}
