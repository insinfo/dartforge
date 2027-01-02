class Item {
  final double price;
  final int quantity;
  final String name;
  Item(this.price, this.quantity, this.name);
}

int cmpItem(Item a, Item b) {
  final c = a.quantity.compareTo(b.quantity);
  return c != 0 ? c : b.price.compareTo(a.price);
}

int cmpName(Item a, Item b) => a.name.compareTo(b.name);
int cmpInt(int a, int b) => b - a;

void main() {
  var seed = 12345;
  int next() => seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  final items = [for (var i = 0; i < 20000; i++) Item((next() % 1000) / 7, next() % 100, 'item ${next() % 100000}')];
  final ints = [for (var i = 0; i < 20000; i++) next()];
  var sum = 0;
  void time(String name, int Function() body) {
    body();
    var best = 1 << 60;
    for (var i = 0; i < 9; i++) {
      final w = Stopwatch()..start();
      sum += body();
      if (w.elapsedMicroseconds < best) best = w.elapsedMicroseconds;
    }
    print('$name $best us');
  }

  time('item', () => (List.of(items)..sort(cmpItem))[7].quantity);
  time('name', () => (List.of(items)..sort(cmpName))[7].quantity);
  time('int', () => (List.of(ints)..sort(cmpInt))[7]);
  time('closure', () => (List.of(ints)..sort((a, b) => b - a))[7]);
  time('plain', () => (List.of(ints)..sort())[7]);
  print(sum);
}
