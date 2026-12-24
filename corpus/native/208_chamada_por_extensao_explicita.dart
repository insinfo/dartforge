// Chamada implícita `Ext(x)(…)`: argumentos de tipo, ordem de avaliação e getter `call`
// (que o analyzer recusa e o CFE aceita).
extension G<T> on List<T> { T call(int i) => this[i]; }
extension Gg<T> on Set<T> { bool Function(Object?) get call { print('get $T'); return (o) => o is T; } }
extension H<T, U> on Map<T, U> { String call<V>(V v, {int n = 1}) => '$T $U $V $v $n'; }
extension N on int? { String call() => 'N$this'; }
int a(int x) { print('arg $x'); return x; }
List<int> l() { print('recv'); return [1, 2]; }
void main() {
  print(G(l())(a(1)));
  print(G<num>(<int>[3, 4])(0));
  print(Gg(<int>{1})(a(2)));
  print(Gg<Object>(<int>{1})('s'));
  print(H({1: 'a'})(2.5, n: 3));
  print(H<num, Object>({1: 'a'})<Object>(2.5));
  print(N(null)());
  print(N(3)());
  int? q;
  print(q());
  var x = <int, String>{1: 'x'}('v', n: 2);
  print(x);
  dynamic d = [7, 8];
  print(G(d)(1));
  try { print(G<int>(d as dynamic)('0' as dynamic)); } catch (e) { print(e.runtimeType); }
}
