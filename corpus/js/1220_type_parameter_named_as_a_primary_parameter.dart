// A type parameter of an extension type called `v`, as the parameter that the emitter gave the
// primary constructor (JS332): the whole program had a syntax error.
extension type Box<v>(v value) {
  Type get argument => v;
}

extension type Pair<v, v$>.of(v value) {
  Type get first => v;
  Type get second => v$;
}

void main() {
  final make = Box<int>.new;
  final box = make(42);
  print(box.value);
  print(box.argument);
  final pair = Pair<int, String>.of;
  print(pair(7).value);
  print(pair(7).first);
  print(pair(7).second);
  print([1, 2].map(Box<int>.new).map((b) => b.value + 1).toList());
}
