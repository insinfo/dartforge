// Checks that tear-off creation evaluates and captures a receiver once per
// closure, even at a repeated site. Calls exercise omitted and supplied
// positional and named arguments, plus a generic method instantiation.
int reads = 0;
int next() => ++reads;

extension Methods on int {
  int add([int value = 5]) => this + value;
  int named({int value = 7}) => this + value;
  String generic<T>(T value) => '$this/$T/$value';
}

void main() {
  final add = next().add;
  print(reads);
  print(add());
  print(add(20));
  var n = 4;
  final named = n.named;
  n++;
  print(named());
  print(named(value: n));
  final functions = [for (var i = 0; i < 3; i++) i.add];
  print(functions.map((f) => f(0)).join(','));
  final generic = Methods(n).generic;
  print(generic<num>(1));
}
