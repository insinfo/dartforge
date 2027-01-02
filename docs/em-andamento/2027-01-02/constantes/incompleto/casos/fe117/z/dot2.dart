class C { const C([this.v = 0]); C.plain() : v = 0; const C.named(this.v); final int v; static C sm(int a) => C(); }
int fn(int x) => x;
void c1([C x = .named(1)]) {}
void c2([C x = true ? const .named(1) : .plain()]) {}
void c3([C x = true ? const .named(1) : .sm(1)]) {}
void c4([C x = true ? const .named(1) : .sm(fn(1))]) {}
void c5([C x = .plain()]) {}
class G { const G(); final C x = .named(1); }
class I { const I(); final C x = .named(1); }
const i = I();
class J { const J(); final C x = .plain(); }
class K { const K(int p) : x = .named(p); final C x; }
class L { const L(int p) : x = .named(p); final C x; }
const l = L(1);
class M { const M(int p) : x = .plain(); final C x; }
void main() {}
