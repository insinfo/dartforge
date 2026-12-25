extension E on int { X g<X>(X x) { print('$this $X'); return x; } }
void main() { final f = 1.g; f('x'); f<num>(1); }
