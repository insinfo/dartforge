int value = 5;
int twice(int x) => x * 2;

class Box<T> {
  final T x;
  Box(this.x);
  Box.named(this.x);
  static int count<U>(U x) => x == 1 ? 7 : 8;
}

class Point {
  static int made = 0;
  final int x;
  Point(this.x) {
    made++;
  }
}
