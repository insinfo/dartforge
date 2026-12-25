// A nullable generic function in the context of a function type is instantiated
// only when it is not `null`: `null` stays `null`, whatever gives it.
X top<X>(X x) => x;

class Holder {
  final X Function<X>(X)? field;
  final X Function<X>(X) sure;
  Holder(this.field, this.sure);
  static X same<X>(X x) => x;
}

const X Function<X>(X)? none = null;
const int Function(int)? constant = none;
X Function<X>(X)? variable;
int Function(int)? initialized = variable;

int Function(int)? parameter(X Function<X>(X)? f) => f;
int length(int Function(int)? f) => f == null ? 0 : f(7);
int Function(int)? withDefault([int Function(int)? f = none]) => f;
T Function(T)? generic<T>(X Function<X>(X)? f) => f;

Future<int Function(int)?> later(X Function<X>(X)? f) async => f;
Iterable<int Function(int)?> all(X Function<X>(X)? f) sync* {
  yield f;
  yield top;
}

int calls = 0;
Holder? counted(Holder? h) {
  calls++;
  return h;
}

void show(String name, Object? f) =>
    print('$name ${f == null} ${f is int Function(int)}');

void main() async {
  final some = Holder(top, top), empty = Holder(null, top);
  final Holder? absent = calls == 0 ? null : some;
  for (final h in [some, empty]) {
    show('parameter', parameter(h.field));
    final int Function(int)? local = h.field;
    show('field', local);
    show('type variable', generic<int>(h.field));
    show('async', await later(h.field));
    show('list', <int Function(int)?>[h.field][0]);
    print('argument ${length(h.field)}');
  }
  for (final h in [some, absent]) {
    final int Function(int)? shorted = h?.sure, call = counted(h)?.sure;
    show('?.', shorted);
    show('call', call);
    int Function(int)? assigned;
    assigned = h?.field;
    show('assigned', assigned);
  }
  print(calls);
  show('constant', constant);
  show('default', withDefault());
  show('top level', initialized);
  variable = top;
  show('top level', initialized);
  print(all(null).map((f) => f == null));
  final X Function<X>(X)? promoted = some.field;
  if (promoted != null) {
    final int Function(int) f = promoted;
    print(f(3));
  }
}
