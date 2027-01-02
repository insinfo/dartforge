// A list that is not an array.
import 'dart:collection';

class Bag {
  final List<int> items = [];
}

class Loud extends ListBase<int> {
  final inner = <int>[];
  int adds = 0;
  @override
  int get length => inner.length;
  @override
  set length(int n) => inner.length = n;
  @override
  int operator [](int i) => inner[i];
  @override
  void operator []=(int i, int v) => inner[i] = v;
  @override
  void add(int v) {
    adds++;
    inner.add(v);
  }
}

abstract class Filler implements Bag {
  void fill() {
    items.add(1);
    this.items.add(2);
    for (var i = 0; i < items.length; i++) {
      print(items[i]);
    }
  }
}

class Mine extends Filler {
  @override
  final Loud items = Loud();
}

void run() {
  final m = Mine();
  try {
    m.fill();
  } catch (e) {
    print('error ${e.runtimeType}');
  }
  print('${m.items.adds} ${m.items}');
}
