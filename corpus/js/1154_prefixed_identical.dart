// `identical` with the prefix of an import is the same constant expression.
import 'dart:core';
import 'dart:core' as core;

class Checked {
  const Checked(bool b) : assert(b);
}

class One {
  final bool value;
  const One(Object? x) : value = core.identical(x, 1);
}

const yes = core.identical(1, 1);
const map = {1: 'a', if (core.identical(1, 2)) 1: 'b'};

void main() {
  print([yes, map, const One(1).value, const One('1').value]);
  print(const Checked(core.identical('a', 'a')) == const Checked(true));
}
