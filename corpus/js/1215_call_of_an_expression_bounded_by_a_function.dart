// A call whose target is an expression of a type that is a type variable bounded by
// a function: the call is that of the bound, as by name.
T identity<T>(T x) => x;
typedef Take = void Function(int Function(int));
typedef Report = void Function<X>(void Function(X));
typedef Receive = void Function<X>(X, X, int);

void show(int Function(int) f) => print(f(42));
void report<X>(void Function(X) callback) => print(X);
void acceptsNum(num x) {}
void receive<X>(X a, X b, int c) => print('$X $b');
int named(int a, {int b = 1}) => a + b;
int mark(String where) {
  print(where);
  return 0;
}

extension on int {
  String tag() => 'int $this';
}

// The result has the type of the bound, and the argument its context.
void plain<F extends int Function(int), S extends Take, N extends Take?>(
    F f, S s, N n) {
  print((f)(1).tag());
  print([f][0](2).tag());
  F make() => f;
  print(make()(3).tag());
  int y = (f)(4);
  print(y);
  print([(f)(5)] is List<int>);
  (s)(identity);
  [s][0](identity);
  if (n != null) (n)(identity);
  n!(identity);
  (s as Take)(identity);
  F? none;
  print((none ?? f)(6).tag());
  print((1 > 0 ? f : make())(7).tag());
  print((f..toString())(8).tag());
}

// The type arguments, written and inferred, and the order of the evaluation.
void generic<F extends Report, S extends Receive>(F f, S s, dynamic x) {
  f<int>(acceptsNum);
  (f)<int>(acceptsNum);
  [f][0]<int>(acceptsNum);
  f.call<int>(acceptsNum);
  f(acceptsNum);
  (f)(acceptsNum);
  [f][0](acceptsNum);
  f.call(acceptsNum);
  (f).call(acceptsNum);
  s(1, x, mark('name'));
  s.call(1, x, mark('call'));
  (s)(1, x, mark('parentheses'));
  [s][0](1, x, mark('index'));
  s(1, 2, mark('two'));
  (s)(1, 2.5, mark('num'));
}

class Box<F extends Report, S extends Receive,
    N extends int Function(int, {int b})> {
  Box(this.f, this.s, this.n);
  final F f;
  final S s;
  final N n;
  F get read => f;
  F make() => f;
  void run() {
    f(acceptsNum);
    this.f(acceptsNum);
    (this.f)(acceptsNum);
    read(acceptsNum);
    make()(acceptsNum);
    make()<int>(acceptsNum);
    s(1, 'a', 2);
    (s)('a', 'b', 2);
    print(n(1).tag());
    print((n)(1, b: 2).tag());
    print([n].first(1, b: 3).tag());
  }
}

// A bound that is a variable itself.
void nested<F extends int Function(int), G extends F>(G g, List<G> all) {
  print((g)(1).tag());
  print(all[0](2).tag());
  for (final G each in all) {
    print((each)(3).tag());
  }
}

void main() {
  plain<int Function(int), Take, Take?>((x) => x + 1, show, show);
  generic<Report, Receive>(report, receive, 'hello');
  Box<Report, Receive, int Function(int, {int b})>(report, receive, named)
      .run();
  nested<int Function(int), int Function(int)>((x) => x * 2, [(x) => x * 3]);
}
