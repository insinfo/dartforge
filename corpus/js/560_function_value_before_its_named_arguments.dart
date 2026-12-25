// sdk-wrong: UP40, language specification, "Actual Argument List Evaluation" and "Function Expression Invocation": the function of a call is evaluated first and then the arguments, in the order they appear in the program. When a named argument comes before a positional one, the front end evaluates it ahead of the function: VM, dart2js and dartdevc, 3.6.2 and 3.14.5.
T log<T>(String text, T value) {
  print(text);
  return value;
}

int Function(int, {int a}) get getter =>
    log('getter', (int x, {int a = 0}) => x + a);

class K {
  static int Function(int, {int a}) get getter =>
      log('static getter', (int x, {int a = 0}) => x + a);
}

int Function(int, {int a}) make() => log('make', (int x, {int a = 0}) => x + a);

void main() {
  print(getter(a: log('a', 1), log('x', 2)));
  print(K.getter(a: log('a', 1), log('x', 2)));
  print(make()(a: log('a', 1), log('x', 2)));
  print(getter(log('x', 2), a: log('a', 1)));
}
