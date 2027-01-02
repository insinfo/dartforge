// The operand of a relational pattern takes the parameter of the operator of the class as its
// context, also when it is a pattern before it that gave the value its type: the name of a
// generic function is instantiated.
typedef F = int Function(int);

T id<T>(T x) => x;
const held = id;

class L {
  const L();
  bool operator <(F f) => f(1) == 1;
  bool operator >(Object? o) => o == held;
  bool operator >=(num n) => n == 1;
}

void main() {
  Object l = const L();
  print(switch (l) { L() && < id => 1, _ => 2 });
  print(switch (l) { L() && < held => 1, _ => 2 });
  print(switch (l) { L() && > id => 1, _ => 2 });
  print(switch (l) { final L x && >= 1 when x == l => 1, _ => 2 });
  print(switch (const L()) { < id => 1, _ => 2 });
  print(switch (const L()) { < held => 1, _ => 2 });
  if (l case L() && < id) print('if');
  final [first, ...] = [
    for (final Object o in [l, 2]) switch (o) { L() && < held => 3, _ => 4 }
  ];
  print(first);
}
