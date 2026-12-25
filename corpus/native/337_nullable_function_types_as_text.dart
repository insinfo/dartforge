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

void f([void Function()? k, List<int Function()?>? l]) {}

void main() {
  for (final t in [N, Nested, G<void Function()>, G<int Function()?>, R, Plain]) {
    print(t);
  }
  print(Box<N>());
  print(Box<Future<int Function()?>?>());
  print(f.runtimeType);
  print(<N>[].runtimeType);
  print('${int.parse}');
  dynamic d = 1;
  try {
    print(d as N);
  } catch (e) {
    print(e);
  }
}
