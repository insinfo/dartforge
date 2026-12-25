extension type T(int i) { X g<X>(X x) { print('$i $X'); return x; } }
void main() { final f = T(1).g; f('x'); f<num>(1); }
