// The operator of an extension gives the operand of a relational pattern no context: nothing is
// converted or refused, and the program casts the operand to the parameter. That of an
// extension type is like that of a class.
typedef F = int Function(int);

T id<T>(T x) => x;
const held = id;

class Callable {
  const Callable();
  int call(int x) => x;
}

const callable = Callable();

class Box<T> {
  const Box();
  @override
  String toString() => 'Box<$T>';
}

extension on String {
  bool operator <(F f) => f(2) == 2;
  bool operator >(String s) => length > s.length;
  bool operator <=(Box<int> b) => '$b' == 'Box<int>';
  Object operator >=(Object o) => o;
}

extension on bool {
  void operator <(Object o) {}
  int operator >(Object o) => 1;
}

extension type const Name(String text) {
  bool operator <(F f) => f(2) == 2;
  bool operator <=(Box<int> b) => '$b' == 'Box<int>';
}

void show(Object? Function() f) {
  try {
    print(f());
  } on TypeError {
    print('type error');
  }
}

void main() {
  Object s = 'abc';
  show(() => switch (s) { String() && > 'ab' => 1, _ => 2 });
  show(() => switch (s) { String() && > 'abcd' => 1, _ => 2 });
  show(() => switch (s) { String() && < id => 1, _ => 2 });
  show(() => switch ('a') { < id => 1, _ => 2 });
  show(() => switch ('a') { < held => 1, _ => 2 });
  show(() => switch ('a') { < callable => 1, _ => 2 });
  show(() => switch ('a') { > 1 => 1, _ => 2 });
  show(() => switch ('a') { <= const Box() => 1, _ => 2 });
  show(() => switch ('a') { <= const Box<int>() => 1, _ => 2 });
  show(() => switch ('a') { >= true => 1, _ => 2 });
  show(() => switch ('a') { >= false => 1, _ => 2 });
  show(() => switch ('a') { >= 1 => 1, _ => 2 });
  show(() => switch (true) { < 1 => 1, _ => 2 });
  show(() => switch (true) { > 1 => 1, _ => 2 });
  show(() => switch (const Name('a')) { < id => 1, _ => 2 });
  show(() => switch (const Name('a')) { <= const Box() => 1, _ => 2 });
}
