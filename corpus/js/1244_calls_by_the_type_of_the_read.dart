// A function is called by the type that the flow gives its variable, its field or
// the representation of its extension type, also where a generic one calls itself
// and where a variable held another function before.
T identity<T>(T x) => x;
void show(int Function(int) f) => print(f(42));
typedef Take = void Function(int Function(int));

// The promoted representation of an extension type.
extension type W(void Function(int Function(int))? _take) {
  void run() {
    if (_take != null) _take(identity);
  }

  void loop() {
    while (_take != null) {
      _take(identity);
      this._take(identity);
      break;
    }
  }
}

extension type X<S extends Take?>(S _f) {
  void run() {
    if (_f != null) _f(identity);
    if (_f is Take) _f(identity);
  }
}

extension type Y(Object _o) {
  void run() {
    if (_o is Take) _o(identity);
  }
}

class Held<S extends Take?> {
  Held(this._f, this._o);
  final S _f;
  final Object? _o;
  void run() {
    if (_f != null) _f(identity);
    if (_f is Take) _f(identity);
    if (_o is Take) this._o(identity);
  }
}

void extensionTypes() {
  final w = W(show);
  w.run();
  w.loop();
  if (w._take != null) w._take(identity);
  X<Take?>(show).run();
  Y(show).run();
  Held<Take?>(show, show).run();
}

// The argument is not generic any more.
void stale(void Function(int Function(int))? take) {
  Function? f;
  f = identity;
  f = (int x) => x + 1;
  while (f is int Function(int)) {
    while (take != null) {
      take(f);
      break;
    }
    break;
  }
}

// A function that only `Function` describes.
int total = 0;
void add({required int n}) {
  total += n;
}

// The type of a function in its own body keeps its parameters.
void recursive() {
  void visit<T>(T value, dynamic next, bool again) {
    if (again) {
      visit<int>(next, null, false);
      visit(next, null, false);
      visit<List<T>>([value], null, false);
    } else {
      print('$value $T');
    }
  }

  visit<String>('outer', 42, true);
}

int inc(int x) => x + 1;
int add2(int a, [int b = 5]) => a + b;
String text(String s) => '$s!';

void assigned() {
  Function? f;
  f = add;
  for (var i = 0; i < 3; i++) {
    f(n: 1);
  }
  print(total);
  f = inc;
  print(f(1));
  f = add2;
  print('${f(1)} ${f(1, 2)}');
  f = text;
  print(f('a'));
  f = identity;
  print('${f(1)} ${f<String>('b')}');
  Object? o;
  o = identity;
  o = (int x) => x + 1;
  while (o is int Function(int)) {
    print(o(10));
    break;
  }
}

void main() {
  extensionTypes();
  stale(show);
  recursive();
  assigned();
}
