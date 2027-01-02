// A dynamic call without type arguments takes the bounds, which a class or a function
// around may give a type: a record field or a named parameter in one has any name.
class Real<E> {
  Type field<T extends ({E hasM})>() => T;
  Type parameter<T extends void Function({required E M1})>() => T;
  List<T> list<T extends ({E P0, int M0})>() => <T>[];
  Type pair<A extends ({E M}), B extends List<A>>() => B;
}

class Forwards<E> {
  Type field<T extends ({E hasM})>();

  @override
  dynamic noSuchMethod(Invocation i) => i.typeArguments.first;
}

typedef Field<E> = ({E hasM});
typedef Parameter<E> = void Function({required E M1});
typedef Two<E> = ({E P0, int M0});
typedef One<E> = ({E M});
typedef HasP<E> = ({E hasP});

Type closure<X>() {
  Type f<T extends ({X hasP})>() => T;
  return (f as dynamic)() as Type;
}

void main() {
  final dynamic real = Real<int>();
  print(real.field() == Field<int>);
  print(real.parameter() == Parameter<int>);
  print(real.list() is List<Two<int>>);
  print(real.pair() == List<One<int>>);
  final dynamic forwards = Forwards<String>();
  print(forwards.field() == Field<String>);
  print(closure<bool>() == HasP<bool>);
}
