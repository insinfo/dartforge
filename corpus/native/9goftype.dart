extension type OfType<T>(List<T> l) { Map<T, S> pair<S>(S s) => {l.first: s}; String types<S>() => '$T $S'; }
String nested<S>(List<S> l) => (OfType(l).types<int>)();
void main() { print(nested(['a'])); print((OfType(['a']).pair<int>)(1)); }
