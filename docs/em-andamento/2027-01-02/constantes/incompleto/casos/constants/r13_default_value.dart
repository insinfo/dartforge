const base = <int>[1, 2];
const alias = base;
List<int> f([List<int> v = const <int>[...alias]]) => v;
class K {
  final v = const <int>[...alias];
}
void main() {
  print(f());
  print(identical(f(), base));
  print(identical(K().v, base));
}
