// A variable declared `Object` and promoted to a function type is the context of what
// is assigned to it: the name of a generic function is instantiated, and a value that
// holds one is not, since the variable takes any object.
typedef Same = T Function<T>(T);
typedef OnInt = int Function(int);

T id<T>(T x) => x;
T other<T>(T x) => x;

class Held {
  Same field = id;
  Same? nullable = id;
  Same make() => id;
  T method<T>(T x) => x;
}

void step(String name, Object Function(Object) write) {
  final r = write((int x) => x);
  print('$name ${r is OnInt} ${r is Same} ${r is OnInt ? r(3) : (r as Same)(4)}');
}

void main() {
  final Same g = id;
  final Same? f = [null, id].last;
  final h = Held();
  final b = f != null;
  step('variable', (p) {
    if (p is OnInt) p = g;
    return p;
  });
  step('variable!', (p) {
    if (p is OnInt) p = f!;
    return p;
  });
  step('name', (p) {
    if (p is OnInt) p = id;
    return p;
  });
  step('name!', (p) {
    if (p is OnInt) p = id!;
    return p;
  });
  step('name in parentheses', (p) {
    if (p is OnInt) p = (id);
    return p;
  });
  step('conditional of names', (p) {
    if (p is OnInt) p = b ? id : other;
    return p;
  });
  step('conditional of names!', (p) {
    if (p is OnInt) p = (b ? id : other)!;
    return p;
  });
  step('conditional of variables', (p) {
    if (p is OnInt) p = b ? g : g;
    return p;
  });
  step('??', (p) {
    if (p is OnInt) p = f ?? id;
    return p;
  });
  step('??!', (p) {
    if (p is OnInt) p = (f ?? id)!;
    return p;
  });
  step('field', (p) {
    if (p is OnInt) p = h.field;
    return p;
  });
  step('field!', (p) {
    if (p is OnInt) p = h.nullable!;
    return p;
  });
  step('result', (p) {
    if (p is OnInt) p = h.make();
    return p;
  });
  step('method', (p) {
    if (p is OnInt) p = h.method;
    return p;
  });
  step('method!', (p) {
    if (p is OnInt) p = h.method!;
    return p;
  });
  step('literal', (p) {
    if (p is OnInt) p = <T>(T x) => x;
    return p;
  });
  step('switch of names', (p) {
    if (p is OnInt) p = switch (b) { true => id, _ => other };
    return p;
  });
  step('switch of variables', (p) {
    if (p is OnInt) p = switch (b) { true => g, _ => g };
    return p;
  });
  step('as', (p) {
    if (p is OnInt) p = (g as Object) as Same;
    return p;
  });
  step('index', (p) {
    if (p is OnInt) p = [g][0];
    return p;
  });
  step('cascade', (p) {
    if (p is OnInt) p = g..toString();
    return p;
  });
}
