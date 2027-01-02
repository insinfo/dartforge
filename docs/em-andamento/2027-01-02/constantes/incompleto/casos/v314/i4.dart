class E extends A with M { const E(); }
mixin M {}
class A { final Object? x; const A([this.x = const Q(false)]); }
class Z { static const r2 = Q(true); }
class Q { final bool b; final Object? y; const Q(this.b) : y = b ? const E() : null; }
void main() { print(Z.r2.b); }
