// The `call` of an object whose static type is a type variable, promoted or not,
// is that of its bound: where a function is expected, the value is the tear-off.
class Callable {
  int call(int x) => x + 1;
}

class Generic {
  X call<X>(X x) => x;
}

class Of<T> {
  T call(T x) => x;
}

typedef OnInt = int Function(int);

OnInt bound<T extends Callable>(T c) => c;
OnInt genericBound<T extends Generic>(T c) => c;
OnInt boundOfBound<S extends Callable, T extends S>(T c) => c;
Function function<T extends Callable>(T c) => c;
Object unchanged<T extends Callable>(T c) => c;
OnInt instantiated<T extends Generic>(T c) => c<int>;
X Function(X) deep<X, T extends Of<X>, S extends T>(S c) => c;
int twice<T extends Callable>(T c) => c(c(1));
Object id(OnInt f) => f;

OnInt? promoted<T>(T c) {
  if (c is Callable) return c;
  return null;
}

OnInt? promotedGeneric<T>(T c) {
  if (c is Generic) return c;
  return null;
}

void show(Object? f) =>
    print('${f is OnInt} ${f is Callable} ${f is Generic} ${f.runtimeType}');

void main() {
  final c = Callable(), g = Generic();
  show(bound(c));
  show(genericBound(g));
  show(boundOfBound(c));
  show(function(c));
  show(unchanged(c).runtimeType == Callable);
  show(instantiated(g));
  print(deep<String, Of<String>, Of<String>>(Of<String>()).runtimeType);
  print([twice(c), bound(c)(1), genericBound(g)(1), instantiated(g)(4)]);
  show(promoted(c));
  show(promoted(1));
  show(promotedGeneric(g));
  show(promotedGeneric(''));
  print(id(c) == id(c));
  print(id(c) == (c.call as Object));
  print(bound(c) == bound(c));
}
