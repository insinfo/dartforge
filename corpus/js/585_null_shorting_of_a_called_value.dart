// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// A `?.` or `?[` skips the call of the value it reaches, with its arguments.
class C {
  List<int Function(int)> list = [(x) => x + 1];
  int Function(int) getFn() => (x) => x + 1;
  int Function(int)? maybeFn = (x) => x + 2;
  int Function(int) get g => (x) => x + 3;
  int Function(int) fld = (x) => x + 4;
  T Function<T>(T) gen = <T>(T x) => x;
  C2 c2 = C2();
  C2? n2;
  C2 mk() => C2();
}
class C2 { int call(int x) => x * 10; C2 get self => this; C2 operator [](int i) => this; C2 m() => this; int v = 5; }
extension on C2 { C2 ext() => this; int Function(int) get eg => (x) => x + 6; }
int arg([int n = 1]) { print('arg $n'); return n; }
List<T> t<T>(T x) => <T>[x];
void go(C? c, List<int Function(int)>? fs, Map<String, C?>? m) {
  print(c?.getFn()(arg()));
  print(c?.list[0](arg()));
  print(c?.maybeFn!(arg()));
  print(c?.g(arg()));
  print(c?.fld(arg()));
  print((c?.fld)?.call(arg()));
  print(c?.gen<int>(arg()));
  print(c?.c2(arg()));
  print(c?.c2.self(arg()));
  print(c?.c2.self[arg(0)](arg()));
  print(c?.mk()(arg()));
  print(c?.mk().m()(arg()));
  print(c?.mk().ext()(arg()));
  print(c?.mk().eg(arg()));
  print(c?.mk().self.v);
  print(c?.n2?.self(arg()));
  print(c?.n2!.self.v);
  print(fs?[0](arg()));
  print(fs?[arg(0)](arg()).isEven);
  print(m?['a']?.getFn()(arg()));
  print(t(c?.getFn()(arg())).runtimeType);
  print(t(fs?[0](arg())).runtimeType);
  print(c?.getFn()(arg()) ?? -1);
  c?..getFn()(arg())..list[0](arg());
}
void main() {
  go(null, null, null);
  var c = C()..n2 = C2();
  go(c, c.list, {'a': c});
}
