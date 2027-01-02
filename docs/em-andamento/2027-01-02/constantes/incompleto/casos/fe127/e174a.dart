// The operator of an extension gives its operand no context and checks nothing (FE174).
typedef F = int Function(int);
T id<T>(T x) => x;
class C { const C(); int call(int x) => x; }
const c = C();
extension on String { bool operator <(F f) => true; int operator >(String s) => 1; }
void main() {
  print(switch ('a') { < c => 1, < id => 2, > 1 => 3, _ => 4 });
}
