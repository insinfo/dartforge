// A recursion that goes through 'forEach' has several frames for each level, and the
// VM has room for these; the stack limit that a child process gets is the system's.

import 'dart:io';
import 'dart:isolate';

int each(int n) {
  var sum = 0;
  [n].forEach((e) => sum += e == 0 ? 0 : each(e - 1) + 1);
  return sum;
}

T generic<T>(T value, int n) {
  final list = <T>[value];
  return n == 0 ? list.first : generic<T>(list.first, n - 1);
}

class Tree {
  Tree(this.children);
  final List<Tree> children;
  int get depth => children.fold(0, (d, c) => c.depth >= d ? c.depth + 1 : d);
}

String limit() {
  if (Platform.isWindows) return 'none';
  return Process.runSync('sh', ['-c', 'ulimit -s']).stdout.toString().trim();
}

String deep() {
  var tree = Tree([]);
  for (var k = 0; k < 14; k++) {
    tree = Tree([tree]);
  }
  return '${each(3000)} ${generic('value', 5000)} ${tree.depth}';
}

void main() async {
  final before = limit();
  print(before);
  print(deep());
  print(await Isolate.run(deep));
  final after = await Isolate.run(limit);
  print(after == before);
}
