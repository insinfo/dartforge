typedef F = int Function(int);
T id<T>(T x) => x;
const held = id;
class C { const C(); int call(int x) => x; }
const c = C();
class L { const L(); bool operator <(F f) => f(1) == 1; bool operator >(Function f) => true; }
extension on String { bool operator <(F f) => f(2) == 2; }
void main() { print(switch (const L() as Object) { L() && < held => 1, _ => 2 }); }
