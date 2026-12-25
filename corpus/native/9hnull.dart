extension E on int { int m(int x) => x + this; }
void main() async { int? maybe = 1; final some = maybe?.m; maybe = null; print([some?.call(1), maybe?.m]); final later = (await Future.value(7)).m; print([later(1), later(2)]); print([1, 2, 3].map(10.m).toList()); }
