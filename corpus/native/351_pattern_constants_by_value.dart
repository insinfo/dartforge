// The constants of patterns are compared by value: two cases with the same
// constant call its `==` once, whatever the names of the constant are.
class V {
  final Object? n;
  const V(this.n);
  @override
  bool operator ==(Object other) {
    print('==');
    return other is V && other.n == n;
  }
  @override
  int get hashCode => 0;
}

class D {
  final double d;
  const D(this.d);
  @override
  bool operator ==(Object other) {
    print('D==');
    return false;
  }
  @override
  int get hashCode => 0;
}

const one = V(1);
const alsoOne = one;
const nested = V(one);
const list = [one];
const double ten = 10;
const double? tenOrNull = 10;
const Object tenObject = 10;
const num tenNum = 10;
const dynamic yes = true;

class S {
  static const one = V(1);
  static const other = V(2);
}

bool no() => false;

int plain(Object? o) {
  switch (o) {
    case one when no():
      return 0;
    case S.one when no():
      return 1;
    case alsoOne when no():
      return 2;
    case const V(1) when no():
      return 3;
    case == one when no():
      return 4;
    case S.other when no():
      return 5;
    case const V(2) when no():
      return 6;
  }
  return -1;
}

int inside(Object? o) {
  switch (o) {
    case nested when no():
      return 0;
    case const V(one) when no():
      return 1;
    case const V(V(1)) when no():
      return 2;
    case const V(S.one) when no():
      return 3;
    case const V([one]) when no():
      return 4;
    case const V(list) when no():
      return 5;
    case const V([V(1)]) when no():
      return 6;
  }
  return -1;
}

int numbers(Object? o) {
  switch (o) {
    case const D(ten) when no():
      return 0;
    case const D(10) when no():
      return 1;
    case const D(10.0) when no():
      return 2;
    case const V(ten) when no():
      return 3;
    case const V(10) when no():
      return 4;
    case const V(tenOrNull) when no():
      return 5;
    case const V(tenObject) when no():
      return 6;
    case const V(tenNum) when no():
      return 7;
    case const V(yes) when no():
      return 8;
    case const V(true) when no():
      return 9;
  }
  return -1;
}

int local(Object? o) {
  const here = V(1);
  const alias = here;
  switch (o) {
    case here when no():
      return 0;
    case alias when no():
      return 1;
    case one when no():
      return 2;
    case const V(here) when no():
      return 3;
    case nested when no():
      return 4;
  }
  return -1;
}

int records(Object? o) {
  switch (o) {
    case (one, _) when no():
      return 0;
    case (alsoOne, 5) when no():
      return 1;
    case (const V(1), 6) when no():
      return 2;
    case (_, == alsoOne) when no():
      return 3;
    case (_, == const V(1)) when no():
      return 4;
  }
  return -1;
}

int negatives(Object? o) {
  const minus = -3;
  switch (o) {
    case const V(minus) when no():
      return 0;
    case const V(-3) when no():
      return 1;
    case const V(-3.0) when no():
      return 2;
    case const D(-3) when no():
      return 3;
    case const D(-3.0) when no():
      return 4;
  }
  return -1;
}

int shadowed(Object? o) {
  const a = V(1);
  {
    const b = V(a);
    {
      const a = V(b);
      switch (o) {
        case a when no():
          return 0;
        case b when no():
          return 1;
        case const V(b) when no():
          return 2;
        case const V(V(V(1))) when no():
          return 3;
        case const V(V(1)) when no():
          return 4;
      }
    }
  }
  return -1;
}

void main() {
  print(shadowed(const V(9)));
  print(records((const V(3), const V(4))));
  print(negatives(const V(3)));
  print(plain(const V(3)));
  print(inside(const V(3)));
  print(numbers(const V(3)));
  print(numbers(const D(3)));
  print(local(const V(3)));
  print([
    identical(one, alsoOne),
    identical(const V(one), const V(V(1))),
    identical(nested, const V(S.one)),
    identical(const V(list), const V([one])),
    identical(const V(ten), const V(10.0)),
    identical(const V(ten), const V(10)),
    identical(const V(tenOrNull), const V(ten)),
    identical(const V(tenObject), const V(10)),
    identical(const V(yes), const V(true)),
    identical(const [one], list),
  ]);
}
