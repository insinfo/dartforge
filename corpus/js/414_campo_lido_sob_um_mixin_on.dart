// `mixin M on Node` is a subtype of `Node` that does not inherit its fields: no
// object has the mixin as its class, so a field of `Node` read through the type
// `Node` is still the one of every object.
class Node {
  int value = 1;
  bool live = false;
  final List<int> seen = [];
}

mixin Counted on Node {
  int count = 0;
  int bump() => count += value;
  int read(Node? other) => other == null ? value : other.value + count;
}

abstract class Base extends Node {
  int get twice => value * 2;
}

class Leaf extends Node with Counted {}

class Deep extends Base with Counted {
  @override
  bool live = true;
}

@pragma('dart2js:never-inline')
int valueOf(Node? active, int n) {
  if (active == null) return n;
  if (active.live) n++;
  active.seen.add(n);
  return active.value + n;
}

@pragma('dart2js:never-inline')
int total(List<Node> nodes) {
  var sum = 0;
  for (var i = 0; i < nodes.length; i++) {
    final node = nodes[i];
    node.value += i;
    sum += node.value * 10 + node.seen.length;
  }
  return sum;
}

@pragma('dart2js:never-inline')
String mixedIn(Counted c, Node n) => '${c.value} ${c.bump()} ${c.read(n)} ${c.read(null)} ${c.live}';

void main() {
  final node = Node(), leaf = Leaf()..value = 4, deep = Deep()..value = 6;
  print([valueOf(node, 1), valueOf(leaf, 2), valueOf(deep, 3), valueOf(null, 5)]);
  print(total([node, leaf, deep, leaf]));
  print([mixedIn(leaf, deep), mixedIn(deep, node), deep.twice]);
  print([node.seen, leaf.seen, deep.seen]);
}
