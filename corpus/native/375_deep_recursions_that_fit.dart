// Recursions that the VM has room for: they are deep, but no infinite ones.

int sum(int n) => n == 0 ? 0 : n + sum(n - 1);

class Node {
  Node(this.value, this.next);
  final int value;
  final Node? next;

  int total(List<String> path) {
    path.add('$value');
    final after = next;
    final rest = after == null ? 0 : after.total(path);
    return rest + value;
  }

  void visit(void Function(Node) action) {
    action(this);
    for (final child in [if (next != null) next!]) {
      child.visit((n) => action(n));
    }
  }
}

Object nested(int n) => n == 0 ? 'leaf' : [nested(n - 1)];

void main() {
  print(sum(12000));
  Node? list;
  for (var k = 0; k < 8000; k++) {
    list = Node(k, list);
  }
  final path = <String>[];
  print(list!.total(path));
  print(path.length);
  var depth = 0;
  Object value = nested(8000);
  while (value is List) {
    value = value.first as Object;
    depth++;
  }
  print('$value $depth');
  Node? short;
  for (var k = 0; k < 60; k++) {
    short = Node(k, short);
  }
  var visited = 0;
  short!.visit((n) => visited += n.value);
  print(visited);
}
