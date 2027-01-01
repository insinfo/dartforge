// The function of a call is read before the arguments, also when one of them has an `await`.
int Function(int) top = (x) => x + 1;
dynamic loose = (int x) => x + 2;
int Function(int)? maybe = (x) => x + 3;
T Function<T>(T) generic = <T>(T x) => x;

class Holder {
  static int Function(int) shared = (x) => x + 4;
  static int plain(int x) => x + 5;
  int Function(int) fn = (x) => x + 6;
  final List<int Function(int)> list = [(x) => x + 7];
  int Function(int) operator [](int i) => list[i];

  Future<List<int>> run() async => [
        fn(await swap(1, () => fn = (x) => -1)),
        this.fn(await swap(1, () => fn = (x) => -2)),
      ];
}

Future<T> swap<T>(T v, void Function() change) async {
  await null;
  change();
  return v;
}

Future<void> main() async {
  print(top(await swap(1, () => top = (x) => -1)));
  print(top(await swap(1, () => top = (x) => -2)));
  print(loose(await swap(1, () => loose = (int x) => -1)));
  print(maybe!(await swap(1, () => maybe = null)));
  generic = <T>(T x) => x;
  print(generic(await swap(1, () => generic = <T>(T x) => throw 'late')));
  print(Holder.shared(await swap(1, () => Holder.shared = (x) => -1)));
  print(Holder.plain(await swap(1, () {})));
  final h = Holder();
  print(h.fn(await swap(1, () => h.fn = (x) => -1)));
  print(h.list[0](await swap(1, () => h.list[0] = (x) => -1)));
  print(h[0](await swap(1, () => h.list[0] = (x) => -2)));
  final list = [(int x) => x * 10];
  print(list[0](await swap(1, () => list[0] = (x) => -1)));
  final map = {'k': (int x) => x * 11};
  print(map['k']!(await swap(1, () => map['k'] = (x) => -1)));
  final record = (f: (int x) => x * 12, 3);
  print(record.f(await swap(1, () {})));
  var local = (int x) => x * 13;
  print(local(await swap(1, () => local = (x) => -1)));
  print(await h.run());
  print((await swap(top, () {}))(await swap(1, () => top = (x) => -3)));
}
