// Implicit `call` of an extension type.
int n = 0;
int tick(String s) {
  print(s);
  return ++n;
}

class CallRep {
  String call(int x) => 'rep $x';
}

extension type Fn(int Function(int) f) {
  int call(int x) => f(x) + 1000;
}
extension type Impl(CallRep r) implements CallRep {}
extension type Over(CallRep r) implements CallRep {
  String call(int x) => 'over ${r(x)}';
}
extension type Get(int i) {
  int Function(int) get call => (x) => x * i;
}
extension type Gen<T>(List<T> l) {
  T call([int i = 0]) => l[i];
  R named<R>(R Function(T) f, {int at = 0}) => f(l[at]);
  Gen<T> self() => this;
  T first() => this();
  T Function([int]) tear() => call;
}
extension type Sub<E>(List<E> l) implements Gen<E> {
  E twice() => this(1);
}
extension type Opt._(int? v) {
  bool call() => v == null;
}
Fn make(int k) {
  print('make');
  return Fn((x) => x * k);
}

String bounded<T extends Gen<int>>(T t) => '${t()} ${t(1)}';
void main() {
  final f = Fn((x) => x * 2);
  print(make(tick('k'))(tick('a')));
  print([f(1), f.call(2), f.f(3), Impl(CallRep())(4), Over(CallRep())(5), Get(6)(7)]);
  final g = Gen([1, 2]);
  print('${g()} ${g(1)} ${g.self()()} ${g.first()} ${g.tear()(1)} ${g.named((x) => 'v$x', at: 1)}');
  final s = Sub(['a', 'b']);
  print('${s()} ${s(1)} ${s.twice()} ${s.self()()}');
  print(bounded(Gen([3, 4])));
  print(bounded(Sub([5, 6])));
  final fs = [for (var i = 0; i < 3; i++) Fn((x) => x + i)];
  print(fs.map((e) => e(1)).toList());
  void inner() {
    final h = () => f(9) + g(0);
    print(h());
  }

  inner();
  Gen<int>? q = n > 100 ? null : g;
  print(q?.self()());
  print(q!(1));
  print('${Opt._(null)()} ${Opt._(3)()}');
  final Function t = f.call;
  print(t(1));
  final r = (g, f);
  print('${r.$1()} ${r.$2(3)}');
  switch (g) {
    case final z:
      print(z());
  }
  print((() async => f(1))() is Future<int>);
}
