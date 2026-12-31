// Keeps about 350 MB alive, in objects and in lists: more than the 256 MB that the
// tests give a program unless they ask for more.
class Node {
  final Node? next;
  final int a, b, c;
  Node(this.next, this.a, this.b, this.c);
}

void main() {
  Node? n;
  for (var i = 0; i < 6000000; i++) {
    n = Node(n, i, i + 1, i + 2);
  }
  final lists = [for (var i = 0; i < 400; i++) List<int>.filled(16 * 1024, i)];
  var sum = 0, count = 0;
  for (var p = n; p != null; p = p.next) {
    sum += p.a ^ p.b ^ p.c;
    count++;
  }
  for (final l in lists) sum += l.length + l[7];
  print('$count $sum');
}
