int value = 5;
int twice(int x) => x * 2;

class Point {
  static int made = 0;
  final int x;
  Point(this.x) {
    made++;
  }
}
