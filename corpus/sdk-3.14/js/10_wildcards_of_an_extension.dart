// An extension may have two type parameters named `_` (Dart 3.7), and its member one more:
// each is a parameter of the function of the member, and two cannot share a name.
extension X<_, _> on int {
  int get next => this + 1;
  set shown(int v) => print(this + v);
  Type kind<_, T, _>(T t) => T;
  int operator [](int i) => this * i;
  static int same<_, _>(int a) => a;
}
extension Y<_, T> on List<T> {
  Type element<_>() => T;
}
void main() {
  print(1.next);
  1.shown = 2;
  print(1.kind<int, String, bool>('a'));
  print(3[4]);
  print(X.same<int, int>(2));
  print([1.5].element<int>());
  print(X<int, String>(5).next);
  final kind = 1.kind<int, double, bool>;
  print(kind(2));
  final element = <String>[].element;
  print(element<int>());
}
