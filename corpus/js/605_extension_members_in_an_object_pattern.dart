// Object patterns read the selected declaration, including inherited getters, a
// representation field, a torn-off method, and an ordinary extension getter. A
// getter collides with String.length and has an observable effect even when its
// result is discarded.
int reads = 0;
extension type Base<T>(String data) {
  int get length {
    reads++;
    return 9;
  }

  Type get type => T;
  T? method() => null;
}
extension type Child(String value) implements Base<num> {}

extension Added<T> on Base<T> {
  Type get added => T;
}

void main() {
  var Child(:length) = Child('hi');
  print(length);
  var Child(:data) = Child('word');
  print(data);
  if (Child('a') case Child(length: 9, type: var t)) print(t);
  var Base<int>(:method) = Base<int>('');
  print(method is int? Function());
  var Base<int>(:added) = Base<int>('');
  print(added);
  var Child(length: _) = Child('');
  print(reads);
}
