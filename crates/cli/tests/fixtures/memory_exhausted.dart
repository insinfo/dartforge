// Memory that runs out a little at a time is an OutOfMemoryError that the program
// catches, and it goes on. The test gives the program a small heap.
class Node {
  final Node? next;
  final int a, b;
  Node(this.next, this.a, this.b);
}

class Tree {
  final Tree? left, right;
  Tree(this.left, this.right);
}

Tree grow(int depth) =>
    depth == 0 ? Tree(null, null) : Tree(grow(depth - 1), grow(depth - 1));

Iterable<List<int>> endless() sync* {
  for (var i = 0; ; i++) {
    yield [i];
  }
}

int unwound = 0;

void exhaust(String name, void Function() fill) {
  try {
    try {
      fill();
      print('$name: done');
    } finally {
      unwound++;
    }
  } on OutOfMemoryError catch (e) {
    print('$name: $e');
  } catch (e) {
    print('$name: other ${e.runtimeType}');
  }
}

Future<void> main() async {
  exhaust('objects', () {
    Node? n;
    for (var i = 0; ; i++) n = Node(n, i, i);
  });
  exhaust('objects in a counted loop', () {
    Node? n;
    for (var i = 0; i < 1 << 40; i++) n = Node(n, i, i);
    print(n);
  });
  exhaust('lists in a counted loop', () {
    final l = <Object>[];
    for (var i = 0; i < 1 << 40; i++) l.add([i]);
    print(l.length);
  });
  exhaust('objects of a closure in a counted loop', () {
    Node? n;
    final make = [(int i) => n = Node(n, i, i)];
    for (var i = 0; i < 1 << 40; i++) make[i & 0](i);
  });
  exhaust('recursion without a loop', () => print(grow(60)));
  exhaust('list of null', () {
    final l = <Object?>[];
    while (true) l.add(null);
  });
  exhaust('a + b', () {
    var s = 'abcd';
    while (true) s = s + s;
  });
  exhaust('interpolation', () {
    var s = 'abcd';
    while (true) s = '$s-$s';
  });
  exhaust('short texts', () {
    final l = <String>[];
    for (var i = 0; ; i++) l.add('text $i');
  });
  exhaust('StringBuffer', () {
    final b = StringBuffer();
    while (true) b.write('some text that is written');
  });
  exhaust('map', () {
    final m = <int, int>{};
    for (var i = 0; ; i++) m[i] = i;
  });
  exhaust('set of doubles', () {
    final s = <double>{};
    for (var i = 0; ; i++) s.add(i + 0.5);
  });
  exhaust('join', () {
    final l = ['a' * 1000];
    while (true) l.add(l.join());
  });
  exhaust('closures', () {
    Object Function()? f;
    while (true) {
      final g = f;
      f = () => g!;
    }
  });
  exhaust('sync*', () => print(endless().toList().length));
  exhaust('do while', () {
    final l = <Object>[];
    do {
      l.add(Object());
    } while (true);
  });
  print('unwound: $unwound');

  // The program still holds everything when it catches the error.
  final kept = <Object>[];
  for (var round = 0; round < 3; round++) {
    try {
      while (true) kept.add([kept.length]);
    } on OutOfMemoryError catch (e) {
      print('kept: $e ${kept.length > 1000} ${e.stackTrace == null}');
    }
  }
  kept.clear();

  Future<void> fill() async {
    final l = <Object>[];
    while (true) {
      l.add(List.filled(100, l.length));
      if (l.length % 10000 == 0) await null;
    }
  }

  try {
    await fill();
  } on OutOfMemoryError catch (e) {
    print('async: $e');
  }
  final after = List.generate(1000, (i) => '$i');
  print(after.length);
}
