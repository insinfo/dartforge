// The `call` of an object whose static type is a type variable is that of its
// bound: where a function is expected, the value is the tear-off, not the
// object.
X top<X>(X x) => x;

typedef OnInt = int Function(int);

class Callable {
  int call(int x) => x + 1;
}

class Derived extends Callable {}

class Generic {
  X call<X>(X x) => x;
}

OnInt ofBound<T extends Callable>(T c) => c;
OnInt ofGenericBound<T extends Generic>(T c) => (c);
OnInt ofBoundOfBound<S extends Callable, T extends S>(T c) => c;
Function function<T extends Callable>(T c) => c;
Object unchanged<T extends Callable>(T c) => c;
Future<OnInt> inAsync<T extends Callable>(T c) async => c;

OnInt promoted<T>(T c) {
  if (c is Callable) return c;
  return top;
}

Function promotedToFunction<T>(T c) => c is Callable ? c : (throw 'no');
OnInt promotedInParentheses<T>(T c) => c is Callable ? (c) : (throw 'no');
OnInt promotedGeneric<T>(T c) {
  if (c is! Generic) return top;
  return ((c));
}

Future<OnInt> promotedInAsync<T>(T c) async {
  if (c is! Callable) return top;
  return (c);
}

// The other ways to promote a type variable.
OnInt notNull<T extends Callable?>(T c) {
  if (c != null) return c;
  return top;
}

OnInt asserted<T extends Callable?>(T c) => c!;
OnInt ifCase<T>(T c) {
  if (c case Callable()) return c;
  return top;
}

OnInt switchStatement<T>(T c) {
  switch (c) {
    case Callable():
      return c;
    default:
      return top;
  }
}

OnInt switchNull<T extends Callable?>(T? c) {
  switch (c) {
    case null:
      return top;
    case _:
      return c;
  }
}

OnInt twice<T>(T c) {
  if (c is Callable && c is Derived) return c;
  return top;
}

OnInt afterCast<T>(T c) {
  c as Callable;
  return c;
}

OnInt afterCopy<T>(T c) {
  final d = c;
  if (d is Callable) {
    final e = d;
    return e;
  }
  return top;
}

OnInt assigned<T>(T c) {
  OnInt f = top;
  if (c is Callable) f = c;
  return f;
}

List<OnInt> inList<T>(T c) =>
    [if (c is Callable) c, if (c case Callable()) c, if (c is! Callable) top];
Map<String, OnInt> inMap<T>(T c) => {if (c is Callable) 'c': c};
(OnInt, {Function f})? inRecord<T>(T c) => c is Callable ? (c, f: c) : null;
int asArgument<T>(T c) => c is Callable ? pass(c)(1) : 0;

T kept<T>(T c) {
  if (c is Callable) return c;
  return c;
}

class Holder<T extends Callable> {
  final T value;
  Holder(this.value);
  OnInt get getter => value;
  OnInt method([T? other]) => other ?? value;
  OnInt local() {
    final OnInt f = value;
    return f;
  }

  List<OnInt> list() => [value];
  OnInt argument() => pass(value);
}

OnInt pass(OnInt f) => f;

void show(String name, Object f) =>
    print('$name ${f is OnInt} ${f is Callable} ${f is Generic}');

void main() async {
  final callable = Callable(), holder = Holder(callable);
  show('bound', ofBound(callable));
  show('generic bound', ofGenericBound(Generic()));
  show('bound of bound', ofBoundOfBound(callable));
  show('Function', function(callable));
  show('unchanged', unchanged(callable));
  show('async', await inAsync(callable));
  show('promoted', promoted(callable));
  show('not promoted', promoted(1));
  show('promoted, Function', promotedToFunction(callable));
  show('promoted in parentheses', promotedInParentheses(callable));
  show('promoted generic', promotedGeneric(Generic()));
  show('promoted async', await promotedInAsync(callable));
  show('not null', notNull(callable));
  show('null', notNull<Callable?>(null));
  show('asserted', asserted(callable));
  show('if case', ifCase(callable));
  show('switch', switchStatement(callable));
  show('switch null', switchNull(callable));
  show('twice', twice(Derived()));
  show('after a cast', afterCast(callable));
  show('after a copy', afterCopy(callable));
  show('assigned', assigned(callable));
  for (final f in inList(callable)) show('in a list', f);
  show('in a map', inMap(callable)['c']!);
  final (first, f: second) = inRecord(callable)!;
  show('in a record', first);
  show('in a record, Function', second);
  print(asArgument(callable));
  show('kept', kept(callable));
  show('getter', holder.getter);
  show('method', holder.method());
  show('method with an argument', holder.method(callable));
  show('local', holder.local());
  show('list', holder.list().single);
  show('argument', holder.argument());
  print([ofBound(callable)(1), ofGenericBound(Generic())(1), holder.getter(1)]);
}
