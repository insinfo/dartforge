// The context of the value written to a promoted variable is the promoted type,
// which instantiates a generic function; its `call` tear-off goes by the
// declared type.
typedef F = int Function(int);
typedef Generic = T Function<T>(T);

T id<T>(T x) => x;

class Callable {
  int call(int x) => x + 1;
}

void declared(Object o) {
  if (o is! F) return;
  o = id;
  print('${o is Generic} ${o is F}');
}

void nullable(Object? o) {
  if (o is F) {
    o = id;
    print(o is Generic);
  }
}

void unknown(dynamic o) {
  if (o is F) {
    o = id;
    print(o is Generic);
  }
}

void variable<T>(T o) {
  if (o is F) {
    print(o(1));
  }
}

void objects(Object o) {
  if (o is! F) return;
  o = Callable();
  print(o is Callable);
}

void loops(Object o) {
  if (o is! F) return;
  for (o in <Generic>[id]) print(o is Generic);
}

void functions(Function f) {
  if (f is! F) return;
  f = id;
  print(f is Generic);
}

void conditions(Object o, bool b) {
  if (o is! F) return;
  o = b ? id : (x) => x;
  print(o is Generic);
}

void branches(Object o, F? empty, int n) {
  if (o is! F) return;
  o = empty ?? id;
  print(o is Generic);
  o = switch (n) { 0 => id, _ => (x) => x };
  print(o is Generic);
}

void parentheses(Object o) {
  if (o is! F) return;
  o = (id);
  print(o is Generic);
}

void notPromoted(Object o) {
  o = id;
  print(o is Generic);
}

void main() {
  int function(int x) => x;
  declared(function);
  nullable(function);
  unknown(function);
  variable<Object>(function);
  objects(function);
  loops(function);
  functions(function);
  conditions(function, true);
  branches(function, null, 0);
  parentheses(function);
  notPromoted(function);
}
