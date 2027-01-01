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

int Function(int, {int a}) make() =>
    log('make', (int x, {int a = 0}) => x + a);

void main() {
  print(getter(a: log('a', 1), log('x', 2)));
  print(K.getter(a: log('a', 1), log('x', 2)));
  print(make()(a: log('a', 1), log('x', 2)));
  print(getter(log('x', 2), a: log('a', 1)));
}
