extension OfList<T> on List<T> { T head() => first; void put(T x) => add(x); Map<T, S> pair<S>(S s) => {first: s}; String types<S>() => '$T $S'; }
String nested<S>(List<S> l) => (l.types<int>)();
void main() { print(['a'].head()); final l = ['a']; (l..add('c')).put('d'); final p = l.put; p('e'); print(l); final h = l.head; print(h()); print(nested(['a'])); Map<String, int> Function(int) q = l.pair; print(q(1)); }
