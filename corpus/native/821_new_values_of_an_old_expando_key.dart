// A key and an expando that have been alive for long, with values that are new: the
// expando keeps the value that only it holds, and lets go of the one it replaces.
void main() {
  final x = Expando<List<int>>();
  final old = Object();
  x[old] = [0];
  final keep = <Object>[];
  for (var i = 0; i < 200; i++) {
    keep.add([i]);
  }
  var sum = 0;
  for (var i = 1; i <= 50; i++) {
    x[old] = [i];
    keep.add([i]);
    final young = Object();
    x[young] = x[old];
    x[old] = null;
    keep.add([i, i]);
    keep.add([i, i, i]);
    sum += x[young]!.single;
    x[old] = [sum];
    keep.add([x[old]!.single]);
  }
  print('$sum ${x[old]} ${keep.length}');
}
