// @dart=3.14
class A<T> { final T x; final T? y; A(this.x, {this.y}); }
class B extends A<int> { B(super.x, {super.y}) : super.new(); }
void main() { final b = B(1, y: 2); print('${b.x} ${b.y}'); }
