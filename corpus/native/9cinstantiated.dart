extension E on int { X g<X>(X x) { print('$this $X'); return x; } }
void main() { final int Function(int) f = 1.g; f(1); }
