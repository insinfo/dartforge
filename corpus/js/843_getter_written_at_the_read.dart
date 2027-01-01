// A small getter written in place of its read reads the object once: a getter it uses may assign the
// variable that held the object.
class Node {
  final int id;
  final int Function() probe;
  Node(this.id, this.probe);

  int get a => probe();

  bool get same => a == id;
  bool get less => a < id;
  int get mask => a & id;
  bool get other => id != a;
  bool get twice => (mask == id) == same;
  bool get plain => id == id;
  bool get flags => (key == key) == yes;
  Key get key => Key(probe);
  bool get yes => id > 50;
}

class Key {
  final int Function() probe;
  Key(this.probe);
  @override
  bool operator ==(Object other) {
    probe();
    return true;
  }

  @override
  int get hashCode => 0;
}

class User {
  final Key left = Key(() {
    user = User(false);
    return 0;
  });
  final bool on;
  User(this.on);
  bool get check => (left == left) == on;
}

User user = User(true);
Node top = Node(1, () => 1);

Node replacing(int id, int answer, void Function(Node) assign) => Node(id, () {
      assign(Node(99, () => 99));
      return answer;
    });

void main() {
  var node = replacing(7, 99, (n) {});
  void set(Node n) => node = n;
  node = replacing(7, 99, set);
  print('${node.same} ${node.id}');
  node = replacing(7, 50, set);
  print('${node.less} ${node.id}');
  node = replacing(7, 99, set);
  print('${node.mask} ${node.id}');
  node = replacing(7, 99, set);
  print('${node.other} ${node.id}');
  node = replacing(7, 7, set);
  print('${node.twice} ${node.id}');
  node = replacing(7, 7, set);
  print('${node.flags} ${node.id}');
  print('${node.plain} ${node.same}');
  top = replacing(7, 99, (n) => top = n);
  print('${top.same} ${top.id}');
  print('${user.check} ${user.on}');
}
