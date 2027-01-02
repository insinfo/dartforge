// @dart=2.19
typedef F = int Function(int);
T id<T>(T x) => x;
const held = id;
class C { const C(); int call(int x) => x; }
const c = C();
void main() {
  F f = id;
  switch (f) { case c: print(1); break; default: print(0); }
  switch (f) { case held: print(1); break; default: print(0); }
  switch (f) { case id: print(1); break; default: print(0); }
}
