typedef F = int Function(int);
T id<T>(T x) => x;
const held = id;
class C { const C(); int call(int x) => x; }
const c = C();
class L { const L(); bool operator <(F f) => f(1) == 1; bool operator >(Function f) => true; }
extension on String { bool operator <(F f) => f(2) == 2; }
void main() { final Map<F, int> m = {id: 1}; print(switch (m) { <F, int>{held: 1} => 1, {const C(): 1} => 3, _ => 2 }); }
