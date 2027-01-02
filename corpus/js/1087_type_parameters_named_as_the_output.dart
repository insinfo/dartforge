// The constructor of an extension type as a value: the names of its type parameters
// are also names of the output.
extension type E<v>(List<v> l) {
  int get n => l.length;
}

extension type M<K, v>.of(Map<K, v> m) {
  M.first(K k, v value) : this.of({k: value});
  v? at(K k) => m[k];
}

extension type const Two<v, T>(T value) {
  Type get first => v;
}

void main() {
  final f = E<int>.new;
  print(f([1, 2]).n);
  final R Function<R>(List<R>) generic = <R>(l) => E<R>.new(l).l.first;
  print(generic(['a']));
  print(M<String, int>.of({'a': 1}).at('a'));
  final of = M<String, int>.of, first = M<String, int>.first;
  print(of({'b': 2}).at('b'));
  print(first('c', 3).at('c'));
  print(Function.apply(Two<bool, int>.new, [4]));
  print([5, 6].map(Two<String, int>.new).map((t) => t.value).toList());
  print(const Two<int, String>('7').first);
}
