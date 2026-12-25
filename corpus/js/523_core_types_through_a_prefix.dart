// `dart:core` exports `dynamic` and `Never` like its classes: through a prefix they are
// types, type literals and constants.
import 'dart:core';
import 'dart:core' as c;

typedef Any = c.dynamic;
typedef Bottom = c.Never;

const literal = c.dynamic;
const literals = {c.dynamic: 1, c.Never: 2, c.int: 3};

class Box<T> {
  final T value;
  final Object type;
  const Box(this.value, [this.type = c.dynamic]);
  const Box.of(this.value, bool never) : type = never ? c.Never : dynamic;
}

c.Never fail() => throw 'fail';

void main() {
  print(c.dynamic);
  print(c.Never);
  print(c.dynamic is c.Type);
  print(c.dynamic.toString());
  print([c.dynamic, c.Never, c.int]);
  print(identical(literal, dynamic));
  print(literals[dynamic]);
  print(literals[Never]);
  print(literals[int]);
  print(Any);
  print(Bottom);
  print(const Box(1).type);
  print(const Box.of(1, true).type);
  print(const Box.of(1, false).type);
  print(Box<c.dynamic>(1).runtimeType);
  c.dynamic x = 1;
  print(x.isEven);
  print(x is c.dynamic);
  print(x is c.Never);
  c.List<c.dynamic> list = [1, 'a'];
  print(list);
  final (c.dynamic a, c.int b) = (1, 2);
  print(a + b);
  c.dynamic local(c.dynamic y) => y;
  print(local(3));
  switch (literal as Object) {
    case c.Never:
      print('Never');
    case c.dynamic:
      print('dynamic');
  }
  try {
    fail();
  } on c.dynamic catch (e) {
    print(e);
  }
}
