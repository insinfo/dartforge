// The value that a getter `call` gives, and what the last `call` returns, are checked as
// the other members of an object seen through a supertype.
class Gives<T> {
  void Function(T) get call => (T x) => print('$T $x');
}

class Returns<T> {
  void Function(T) call() => (T x) => print('$T $x');
}

class Generic<T> {
  Map<S, void Function(T)> call<S>(S x) => {x: (T y) {}};
}

class Hold {
  Gives<Object> gives = Gives<Object>();
  Given get returns => Given();
  GivenGeneric get generic => GivenGeneric();
}

class Given {
  static Returns<Object> value = Returns<Object>();
  Returns<Object> get call => value;
}

class GivenGeneric {
  static Generic<Object> value = Generic<Object>();
  Generic<Object> get call => value;
}

void run(Object? Function() f) {
  try {
    print(f());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  final h = Hold();
  h.gives('a');
  h.returns()('b');
  print(h.generic(1).length);
  h.gives = Gives<String>();
  Given.value = Returns<String>();
  GivenGeneric.value = Generic<String>();
  run(() {
    h.gives('c');
    return 'called';
  });
  run(() => h.returns());
  run(() => h.generic(1).length);
}
