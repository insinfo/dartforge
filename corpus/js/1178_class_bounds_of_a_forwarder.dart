// The type arguments that a dynamic call omits are the bounds, with the type
// arguments of the object, also in a method that only `noSuchMethod` answers.
class Real<E> {
  Type g<T extends E>() => T;
  Type h<T extends List<E>>() => T;
}

class Forwards<E> {
  Type g<T extends E>();
  Type h<T extends List<E>>();

  @override
  dynamic noSuchMethod(Invocation i) => i.typeArguments.first;
}

abstract class Takes<E> {
  void of<S extends E>(S x);
}

class TakesString implements Takes<String> {
  @override
  dynamic noSuchMethod(Invocation i) {
    print([i.typeArguments, i.positionalArguments]);
    return null;
  }
}

void show(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final dynamic m in [Real<int>(), Forwards<int>(), Forwards<String>()]) {
    show(() => m.g());
    show(() => m.h());
    show(() => m.g<int>());
    show(() => m.g<String>());
    final f = m.g;
    show(() => f());
  }
  (TakesString() as dynamic).of('a');
}
