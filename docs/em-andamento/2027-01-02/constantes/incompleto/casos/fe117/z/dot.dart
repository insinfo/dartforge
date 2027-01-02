enum E { a, b; static E sv = a; static E get sg => a; static E sm() => a; static const sc = b; }
class C { const C([this.v = 0]); C.plain() : v = 0; const C.named(this.v); factory C.f() => C(); final int v; static C sv = C(); static C sm() => C(); }
const dynamic d = 'a';
const E a1 = true ? .a : .b;
const E a2 = true ? .a : .sv;
const E a3 = true ? .a : .sg;
const E a4 = true ? .a : .sm();
const E a5 = true ? .a : .sc;
const C b1 = true ? .named(1) : .new();
const C b2 = true ? .named(1) : .plain();
const C b3 = true ? .named(1) : .f();
const C b4 = true ? .named(1) : .sv;
const C b5 = true ? .named(1) : .sm();
const C b6 = true ? .named(1) : .named(d);
const C b7 = true ? .named(1) : const .plain();
void c1([C x = true ? const .named(1) : .named(1)]) {}
void c2([C x = true ? const .named(1) : const .named(1)]) {}
void c3([C x = true ? const .named(1) : .sv]) {}
class F { const F(); final C x = true ? const .named(1) : .named(1); }
class G { const G(); final C x = .named(1); }
class H { const H(int p) : x = true ? const .named(1) : .named(p); final C x; }
void main() {}
