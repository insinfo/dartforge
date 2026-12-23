extension type PX(int i) {
  PX.two(this.i);
  static int count() => 33;
}
extension type PG<T>(T t) {
  PG.two(this.t);
  Type get arg => T;
}
typedef PA = PX;
