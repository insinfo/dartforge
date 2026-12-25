// The implicit instantiation of a nullable generic function: `null` stays
// `null` and compares equal to it; a function takes the type arguments.
X top<X>(X x) => x;

class Holder {
  final X Function<X>(X)? field;
  final X Function<X>(X) sure;
  Holder(this.field, this.sure);
  X method<X>(X x) => x;
}

const X Function<X>(X)? none = null;
const int Function(int)? constant = none;
int calls = 0;

Holder? counted(Holder? h) {
  calls++;
  return h;
}

int Function(int)? parameter(X Function<X>(X)? f) => f;
T Function(T)? generic<T>(X Function<X>(X)? f) => f;
int apply(int Function(int)? f) => f == null ? -1 : f(7);
Future<int Function(int)?> later(X Function<X>(X)? f) async => f;

void show(String name, Object? f) =>
    print('$name ${f == null} ${f is int Function(int)} ${f is Function}');

void main() async {
  final some = Holder(top, top);
  final Holder? absent = calls == 0 ? null : some;
  for (final f in <X Function<X>(X)?>[null, top]) {
    show('parameter', parameter(f));
    show('type variable', generic<int>(f));
    show('async', await later(f));
    print('argument ${apply(f)} ${parameter(f)?.call(3)}');
  }
  for (final h in [some, absent]) {
    final int Function(int)? field = h?.sure;
    final int Function(int)? method = counted(h)?.method;
    show('field', field);
    show('method', method);
  }
  print(calls);
  show('constant', constant);
  print(identical(constant, null));
}
