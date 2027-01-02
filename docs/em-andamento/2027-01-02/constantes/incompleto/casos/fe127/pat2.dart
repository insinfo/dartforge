// A constant pattern and a map pattern key give their constant no conversion: an object with a
// method `call` is compared as itself with a function, and so is a generic function that a
// variable names. Only the name of the function itself is instantiated.
typedef F = int Function(int);
T id<T>(T x) => x;
const held = id;

class C {
  const C();
  int call(int x) => x;
}

class Cg {
  const Cg();
  T call<T>(T x) => x;
}

const c = C();
const cg = Cg();

class Any {
  const Any();
  @override
  bool operator ==(Object o) => true;
  @override
  int get hashCode => 1;
}

String object(F f) => switch (f) { c => 'c', const C() => 'C()', _ => 'no' };
String generic(F f) => switch (f) { cg => 'cg', _ => 'no' };
String tearoff(F f) => switch (f) { id => 'id', _ => 'no' };
String variable(F f) => switch (f) { held => 'held', _ => 'no' };
String paren(F f) =>
    switch (f) { const (c) => 'c', const (held) => 'held', _ => 'no' };
String statement(Function f) {
  switch (f) {
    case c:
      return 'c';
    case held:
      return 'held';
  }
  return 'no';
}

String equal(Object f) =>
    switch (f) { == c => 'c', == held => 'held', _ => 'no' };
String list(List<F> f) =>
    switch (f) { [c] => 'c', [held] => 'held', _ => 'no' };
String key(Map<F, int> m) =>
    switch (m) { {c: 1} => 'c', {held: 1} => 'held', _ => 'no' };
String field(({F f}) r) =>
    switch (r) { (f: c) => 'c', (f: held) => 'held', _ => 'no' };
String ifCase(F f) {
  if (f case c) return 'c';
  if (f case held) return 'held';
  return 'no';
}

void main() {
  F call = c.call, ofGeneric = cg.call, inst = id;
  for (final f in [call, ofGeneric, inst]) {
    print([
      object(f),
      generic(f),
      tearoff(f),
      variable(f),
      paren(f),
      statement(f),
      equal(f),
      list([f]),
      key({f: 1}),
      field((f: f)),
      ifCase(f)
    ]);
  }
  print([statement(id), equal(id), equal(c), statement(held)]);
}
