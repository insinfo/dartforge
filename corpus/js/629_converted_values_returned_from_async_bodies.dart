// The value that an `async` body returns is converted to the type of the value
// of the future also in parentheses.
X top<X>(X x) => x;

typedef OnInt = int Function(int);

class Callable {
  int call(int x) => x + 1;
}

class Generic {
  X call<X>(X x) => x;
}

Future<OnInt> inParentheses(Callable c) async => (c);
Future<OnInt> inBlock(Callable c) async {
  return ((c));
}

Future<OnInt> generic(Generic c) async => (c);
Future<OnInt> instantiated(X Function<X>(X) f) async => (f);
Future<Function> function(Callable c) async => (c);
Future<Object> unchanged(Callable c) async => (c);

void show(String name, Object f) =>
    print('$name ${f is OnInt} ${f is Callable} ${f is Generic}');

void main() async {
  final callable = Callable();
  show('in parentheses', await inParentheses(callable));
  show('in a block', await inBlock(callable));
  show('generic', await generic(Generic()));
  show('instantiated', await instantiated(top));
  show('Function', await function(callable));
  show('unchanged', await unchanged(callable));
  print((await inParentheses(callable))(1));
}
