// The type parameters of a function literal that its own context instantiates, in the
// types that its body writes.
T id<T>(T x) => x;
void take(void Function(int) f) => f(8);

extension type Id(int i) {
  int next() => i + 1;
}

Future<void Function(int)> arrow() async =>
    <S>(S x) => print('${<S>[x] is List<int>} $S');

Future<void Function(int)> block(bool b) async {
  if (b) return <S>(S x) => print('${<S>[x] is List<int>} $S');
  return <S extends Object>(x) => print('${[x] is List<Object>} $S');
}

void main() async {
  take(<S>(S x) => print('${<S>[x] is List<int>} ${[x] is List<int>} $S'));
  final void Function(int) a = <S>(S x) => print(<S>[x] is List<int>);
  a(1);
  final b = <S>(S x) => print(<S>[x] is List<int>);
  b(1);
  b<num>(1);
  final void Function(int) c = b;
  c(2);
  void d<S>(S x) => print(<S>[x] is List<int>);
  take(d);
  take(<S>(S x) {
    S y = x;
    final Object o = (S z) => z;
    print('${o is int Function(int)} ${y is int} ${(x, 1) is (int, int)}');
    print({x: 1} is Map<int, int>);
    void e<U>(U u) => print('${<S>[x] is List<int>} ${<U>[u] is List<int>}');
    take(e);
    take(<V>(V v) => print('${<S>[x] is List<int>} ${<V>[v] is List<int>}'));
  });
  final Iterable<Object> Function(int) each = <S>(S x) sync* {
    yield <S>[x] is List<int>;
    yield S;
  };
  print(each(1).toList());
  final Future<Object> Function(int) later = <S>(S x) async => [x] is List<int>;
  print(await later(1));
  final List<Object> Function(int, String) two = <A, B>(A a, B b) => [
        (a, b) is (int, String),
        <B>[b] is List<String>,
        A,
        B
      ];
  print(two(1, 'a'));
  final void Function(int) unwritten = <S>(x) => print(<S>[] is List<int>);
  unwritten(1);
  final Id Function(Id, String) ids = <S>(Id i, S x) {
    print('${<S>[x] is List<String>} ${[i] is List<int>} ${i.next()}');
    return i;
  };
  print(ids(Id(3), 'a').next());
  final Object Function(Id) wide = <S>(S x) => <S>[x];
  print('${wide(Id(4)) is List<int>} ${wide(Id(5))}');
  await later(2);
  (await arrow())(8);
  (await block(true))(9);
  (await block(false))(10);
}
