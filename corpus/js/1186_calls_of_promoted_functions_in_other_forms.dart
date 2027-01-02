// Calls of functions that the flow promotes, in the forms that may stay without a type.
T identity<T>(T x) => x;
typedef Take = void Function(int Function(int));
void show(int Function(int) f) => print(f(42));
void other(int Function(int) f) => print(-f(42));

// Assigned inside the loop: the promotion ends at each turn and starts again.
void loop(Take? take) {
  var n = 0;
  while (take != null) {
    take(identity);
    take = n++ == 0 ? other : null;
  }
}

// Written by a closure: never promoted, so the program has to write the `!`.
void captured(Take? take) {
  void write() => take = other;
  if (take != null) take!(identity);
  write();
  take!(identity);
}

// Read by a closure, and written only before it.
void readByClosure(Take? take) {
  take ??= show;
  final f = take;
  void run() => f(identity);
  run();
}

class Fields {
  Fields(this._take, this._object, this._function);
  final Take? _take;
  final Object? _object;
  final Function? _function;
  void run() {
    while (_take != null) {
      _take(identity);
      break;
    }
    if (_object is Take) _object(identity);
    if (_function != null) _function(identity);
    final object = _object;
    if (object is Take && object != show) return;
    (object as Take)(identity);
  }
}

// Without a signature: the call stays dynamic, and no argument is instantiated.
void bare(Function? f) {
  while (f != null) {
    print(f(1));
    break;
  }
  f!;
  print(Function.apply(f, [2]));
}

void toBare(Object o) {
  if (o is Function) print(o(3));
  o as Function;
  print(o(4));
  if (o is int Function(int)) print(o(5));
}

class Callable {
  int call(int x, {int by = 1}) => x * by;
}

void callable(Object o, Callable? c) {
  if (o is Callable) print(o(6, by: 2));
  while (c != null) {
    print(c(7));
    break;
  }
  c!;
  print(c(8, by: 3));
}

extension type Caller(int base) {
  int call(int x) => base + x;
}

extension type Wrapped(int Function(int) f) implements Object {
  int call(int x) => f(x) * 100;
}

extension type Same(int Function(int) f) implements Object {}

void extensionTypes(Caller? a, Wrapped? b, Object o) {
  while (a != null) {
    print(a(1));
    break;
  }
  a!;
  print(a(2));
  b!;
  print(b(3));
  if (o is Same) print(o.f(4));
  if (o is Wrapped) print(o(5));
}

extension on String {
  String call(int n) => this * n;
}

extension on int Function(int)? {
  String text(int n) => '${this == null}$n';
}

void extensions(String? s, int Function(int)? f) {
  while (s != null) {
    print(s(2));
    break;
  }
  print(f.text(1));
  f!;
  print(f.text(2));
  print(f(9));
}

void bounded<T extends int Function(int), S extends Take?>(T f, S g, Object o) {
  print(f(10));
  if (g != null) g(identity);
  if (o is T) print(o(11));
}

// The same through a field, and through `.call`.
class Bounded<S extends Take?, T extends Take> {
  Bounded(this._take, this.field);
  final S _take;
  T field;
  void run(T take) {
    if (_take != null) _take(identity);
    field(identity);
    take.call(identity);
  }
}

// The type arguments of a function that bounds a type variable, written and inferred.
typedef Report = void Function<X>(void Function(X));
typedef Receive = void Function<X>(X, X, int);
void report<X>(void Function(X) callback) => print(X);
void receive<X>(X a, X b, int c) => print('$X $b');
void takesNum(num x) {}
int mark() {
  print('evaluated');
  return 0;
}

class Typed<F extends Report, S extends Receive> {
  Typed(this.f, this.s);
  final F f;
  final S s;
  void run(F g, S t, dynamic x) {
    f<int>(takesNum);
    this.f(takesNum);
    f.call<int>(takesNum);
    g<int>(takesNum);
    g(takesNum);
    g.call(takesNum);
    s(1, x, mark());
    t(1, x, mark());
    t.call(1, 2, mark());
  }
}

// Of any other expression: as the inference leaves it, dynamic.
void computed<F extends int Function(int), S extends Receive>(
    F f, S s, dynamic x) {
  print((f)(14));
  print([f][0](15));
  F make() => f;
  print(make()(16));
  (s)<Object?>(1, x, mark());
}

// The type is that of the last write, not that of the first.
void assigned() {
  Function? f;
  f = identity;
  f = (int x) => x + 1;
  print(f(1));
  Function? g = identity;
  void write() => g = (int x) => x + 2;
  write();
  print(g!(1));
}

R typed<R>(R Function<T extends Object>(T, R)? f, R r) {
  while (f != null) {
    return f(1, r);
  }
  return r;
}

Future<void> waits(Take? take) async {
  while (take != null) {
    await null;
    take(identity);
    take = null;
  }
}

Iterable<int> gives(int Function(int)? f) sync* {
  while (f != null) {
    yield f(12);
    yield f(13);
    break;
  }
}

void late_() {
  late Take? take = show;
  take!;
  take(identity);
  late final Object o = show;
  if (o is Take) o(identity);
}

void main() async {
  loop(show);
  captured(show);
  readByClosure(null);
  Fields(show, show, (f) => print(f is Function)).run();
  bare((x) => x);
  toBare((int x) => x);
  callable(Callable(), Callable());
  extensionTypes(Caller(1), Wrapped((x) => x), (int x) => x);
  extensions('ab', (x) => x);
  bounded<int Function(int), Take?>((x) => x, show, (int x) => x);
  Bounded<Take, Take>(show, other).run(show);
  Bounded<Take, Take>(show, other).field(identity);
  Typed<Report, Receive>(report, receive).run(report, receive, 'x');
  computed<int Function(int), Receive>((x) => x, receive, 'x');
  assigned();
  print(typed<String>(<T extends Object>(a, b) => '$a$b', 'r'));
  await waits(show);
  print(gives((x) => x).toList());
  late_();
}
