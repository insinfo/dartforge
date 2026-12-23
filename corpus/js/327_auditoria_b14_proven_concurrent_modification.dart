// diverge-ddc: o for…of do DDC sobre uma lista não lança ConcurrentModificationError; só vale no desenvolvimento
// prod-follows-vm: a produção compara o tamanho a cada passo e lança, como o dart2js
// Attacks: indexed for-in over proven arrays (577722bb, body.rs). Dart's
// for-in over a List uses its iterator, which throws
// ConcurrentModificationError when the length changes during the loop. An
// index loop that re-reads `length` silently visits the added elements (or
// skips after a removal), as the JS for...of of DDC does.

final List<int> top = [1, 2, 3];

class Bag {
  final List<int> items = [1, 2, 3];

  String grow() {
    var seen = 0;
    try {
      for (final x in items) {
        seen++;
        if (x == 2) items.add(99);
      }
      return 'no error $seen ${items.length}';
    } on ConcurrentModificationError {
      return 'CME $seen ${items.length}';
    }
  }
}

String run(String name, void Function() body) {
  try {
    body();
    return '$name no error';
  } on ConcurrentModificationError {
    return '$name CME';
  } on Error {
    return '$name Error';
  }
}

void main() {
  print(run('top add', () {
    for (final x in top) {
      if (x == 1) top.add(4);
    }
  }));
  print(top.length);
  print(run('top removeLast', () {
    for (final x in top) {
      if (x == 1) top.removeLast();
    }
  }));
  print(top.length);
  final local = [10, 20, 30];
  var visited = 0;
  print(run('local add', () {
    for (final _ in local) {
      visited++;
      if (visited < 10) local.add(0);
    }
  }));
  print('$visited ${local.length}');
  final b = Bag();
  print(b.grow());
  final b2 = Bag();
  print(run('other receiver', () {
    for (final x in b2.items) {
      if (x == 3) b2.items.add(4);
    }
  }));
  final same = [1, 2];
  print(run('set same length', () {
    for (final x in same) {
      same[0] = x + 10;
    }
  }));
  print(same);
}
