// An object whose static type is an extension type with a `call`, where a
// function is expected: the value is the tear-off of that `call`, not the one of
// the representation.
typedef OnInt = int Function(int);

extension type Add(int by) {
  int call(int x) => x + by;
}

extension type Id(int i) {
  X call<X>(X x) => x;
}

extension type Opt(int i) {
  int call(int x, [int y = 10]) => x + y + i;
}

extension type Named(int i) {
  int call(int x, {int y = 100, required int z}) => x + y + z + i;
}

extension type Of<T>(T value) {
  T call(T x) => identical(x, value) ? x : value;
  List<T> get list => [value];
}

extension type GenericOf<T>(List<T> value) {
  Map<T, X> call<X>(X x) => {for (final v in value) v: x};
}

extension type Inherits(int i) implements Add {}

extension type Redeclares(int i) implements Add {
  int call(int x) => x * i;
}

extension type Over(Callable c) {
  int call(int x) => c(x) * 100;
}

extension type Shown(Callable c) implements Callable {}

class Callable {
  int call(int x) => x + 1;
}

OnInt returned(Add a) => a;
OnInt parenthesized(Add a) => (a);
Future<OnInt> inAsync(Add a) async => a;
OnInt bound<T extends Add>(T a) => a;
Function function(Add a) => a;
Object? unchanged(Add a) => a;
int apply(OnInt f, {OnInt? g}) => f(1) + (g == null ? 0 : g(2));
OnInt orElse(Add? a, Add b) => a ?? b;
OnInt same(bool c, Add a, Add b) => c ? a : b;

class Holder {
  OnInt field = Add(7);
  OnInt get getter => Redeclares(8);
  final OnInt byDefault;
  Holder([Add? f]) : byDefault = f ?? Add(9);
}

int f(int x) => -x;

void show(String name, Object? f) =>
    print('$name ${f.runtimeType} ${f is OnInt}');

void main() async {
  show('returned', returned(Add(1)));
  show('parenthesized', parenthesized(Add(1)));
  show('async', await inAsync(Add(1)));
  show('bound', bound(Add(1)));
  show('function', function(Add(1)));
  show('unchanged', unchanged(Add(1)));
  OnInt local = Id(1);
  show('generic', local);
  print(local(5));
  local = Opt(1);
  show('optional', local);
  print(local(5));
  int Function(int, [int]) optional = Opt(1);
  print([optional(5), optional(5, 6)]);
  int Function(int, {required int z}) named = Named(1);
  show('named', named);
  print(named(5, z: 6));
  int Function(int, {required int z, int y}) namedWhole = Named(1);
  print(namedWhole(5, z: 6, y: 7));
  String Function(String) text = Of('a');
  show('generic type', text);
  print(text('b'));
  num Function(int) wider = Of<num>(1.5);
  show('wider', wider);
  print(wider(2));
  Map<String, int> Function(int) both = GenericOf(['k']);
  show('generic in generic', both);
  print(both(3));
  X Function<X>(X) kept = Id(2);
  print([kept is X Function<X>(X), kept(3), kept('s')]);
  local = Inherits(3);
  print(local(5));
  local = Redeclares(3);
  print(local(5));
  final Add upcast = Redeclares(3);
  local = upcast;
  print(local(5));
  local = Over(Callable());
  print(local(5));
  local = Shown(Callable());
  print(local(5));
  print(apply(Add(1), g: Opt(2)));
  print(orElse(null, Add(4))(1));
  print(orElse(Add(5), Add(4))(1));
  print([same(true, Add(1), Add(2))(1), same(false, Add(1), Add(2))(1)]);
  final List<OnInt> list = [
    Add(1),
    Id(1),
    Redeclares(3),
    f,
    ...[Add(2)].map((a) => a.call)
  ];
  print([for (final f in list) f(10)]);
  final Map<String, OnInt> map = {
    'a': Add(1),
    if (list.isNotEmpty) 'b': Add(2)
  };
  print([for (final f in map.values) f(10)]);
  final (OnInt, {OnInt g}) record = (Add(1), g: Add(2));
  print([record.$1(1), record.g(1)]);
  final h = Holder(Add(3));
  print([h.field(1), h.getter(2), h.byDefault(1), Holder().byDefault(1)]);
  h.field = Add(20);
  print(h.field(1));
  print([3, 1, 2].map(Add(5)).toList());
  print(returned(Add(1)) == returned(Add(1)));
}
