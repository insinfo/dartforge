// One part only reads a static of the class, the other makes it.
int ofUp() => 1;
int ofChainMixin() => 2;
int ofStatic() => 3;
int ofAlone() => 4;

class Up {
  int up() => ofUp();
}

mixin Chained {
  int chained() => ofChainMixin();
}

class Chain extends Up with Chained {
  static int s() => 10;
  static int alone() => ofAlone();
  static int v = 11;
  static final List<int> lazy = [ofStatic()];
  static const List<int> fixed = [12];
}

enum Level {
  low,
  high;

  int get twice => index * 2;
  static Level start = low;
}
