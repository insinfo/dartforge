typedef F = int Function(int);
T id<T>(T x) => x;
const held = id;
class L {
  const L();
  bool operator <(F f) => f(1) == 1;
  bool operator >(Object? o) => true;
  bool operator >=(double d) => d is double && '$d' == '1.0';
}
extension on String {
  bool operator <(F f) => f(2) == 2;
  bool operator >(String s) => length > s.length;
}
void main() {
  Object l = const L();
  Object s = 'abc';
  print(switch (l) { L() && < id => 1, _ => 2 });
  print(switch (l) { L() && < held => 1, _ => 2 });
  print(switch (l) { L() && > id => 1, _ => 2 });
  print(switch (l) { L() && >= 1 => 1, _ => 2 });
  print(switch (const L()) { < id => 1, _ => 2 });
  print(switch (const L()) { < held => 1, _ => 2 });
  print(switch (const L()) { >= 1 => 1, _ => 2 });
  print(switch (s) { String() && > 'ab' => 1, _ => 2 });
  print(switch (s) { String() && > 'abcd' => 1, _ => 2 });
  print(switch (s) { final String x && > 'ab' => x, _ => 2 });
}
