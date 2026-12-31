// `x % n` of a variable that a `for` inside a list, set or map literal assigns or shadows: the
// production compiler leaves out the correction of a negative remainder only where the variable is
// never negative.
List<int> assigned(List<int> l) {
  var x = 1;
  final o = [for (x in l) x % 4];
  return [...o, x % 4];
}

List<int> shadowed(List<int> l) {
  var x = 1;
  final o = [for (var x in l) x % 4];
  return [...o, x % 4];
}

List<int> counted() {
  var x = 1;
  final o = [for (var x = -3; x < 0; x++) x % 4];
  return [...o, x % 4];
}

Set<int> nested(List<int> l) {
  var x = 1;
  return {
    if (x > 0)
      for (x in l) ...[x % 4, x % 7],
    x % 3
  };
}

Map<int, int> map(List<int> l) {
  var x = 1;
  return {for (x in l) x: x % 5, 9: x % 3};
}

List<int> counter(List<int> l) {
  final v = [1, 2, 3];
  final o = <int>[];
  for (var i = 0; i < v.length; i++) {
    o.addAll([for (i in l) i % 3]);
    o.add(i % 3);
    if (o.length > 6) break;
  }
  return o;
}

int indexed(List<int> l) {
  final v = List<int>.filled(4, 1);
  var c = 0;
  for (var i = 0; i < v.length; i++) {
    c += v[i];
    [for (i in l) c += i];
    if (c > 400) return -1;
  }
  return c;
}

Future<List<int>> waiting(List<int> l) async {
  var x = 1;
  final o = [await for (x in Stream.fromIterable(l)) x % 4];
  return [...o, x % 4];
}

Future<void> main() async {
  final n = [-5, -3, 7, -1];
  print(assigned(n));
  print(shadowed(n));
  print(counted());
  print(nested(n));
  print(map(n));
  print(counter(n));
  print(indexed([1, 5]));
  print(await waiting(n));
}
