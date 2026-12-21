// Attacks: `identical` as `===` (d3921f55). Every comparison here has both
// sides potentially nullable (type parameters instantiated with nullable
// types, typedef aliases, FutureOr, bounds, dynamic, Object?, nullable
// function and record types), one side carrying `undefined` (a hole of a
// grown List<T?>) and the other `null`: Dart answers true for each. A
// misclassified side makes it `undefined === null`, false. Also checks the
// cases where one side is truly non-nullable (sound: should stay correct).
import 'dart:async';

typedef MaybeInt = int?;
typedef MaybeFn = void Function()?;
typedef MaybeRec = (int, int)?;

bool sameT<T>(T a, T b) => identical(a, b);
bool sameBounded<T extends Object?>(T a, T b) => identical(a, b);
bool sameNumQ<T extends num?>(T a, T b) => identical(a, b);
bool sameFo<T>(FutureOr<T> a, FutureOr<T> b) => identical(a, b);
bool sameNonNull<T extends Object>(T a, T? b) => identical(a, b);

class Cell<T> {
  final T value;
  Cell(this.value);
  bool sameAs(T other) => identical(value, other);
  bool sameAsPromoted(Object? other) {
    if (other is T) {
      return identical(value, other);
    }
    return false;
  }
}

List<T?> holes<T>() {
  final l = <T?>[];
  l.length = 2;
  return l;
}

void main() {
  final u = holes<int>()[0];
  print(sameT<int?>(u, null));
  print(sameBounded<int?>(u, null));
  print(sameNumQ<int?>(u, null));
  print(sameFo<int?>(u, null));
  print(sameT<Object?>(holes<Object>()[1], null));
  print(sameT<dynamic>(u, null));
  final MaybeInt a = u;
  final MaybeInt b = null;
  print(identical(a, b));
  final MaybeFn fu = holes<void Function()>()[0];
  final MaybeFn fn = null;
  print(identical(fu, fn));
  final MaybeRec ru = holes<(int, int)>()[0];
  print(identical(ru, null as MaybeRec));
  print(Cell<int?>(u).sameAs(null));
  print(Cell<int?>(null).sameAs(u));
  print(Cell<int?>(u).sameAsPromoted(null));
  print(Cell<String?>(holes<String>()[1]).sameAsPromoted(null));
  final FutureOr<int?> fo = u;
  print(identical(fo, null as FutureOr<int?>));
  final Object? ou = u;
  print(identical(ou, null as Object?));
  final dynamic du = u;
  print(identical(du, null as dynamic));

  // Sound non-null side.
  print(sameNonNull<int>(1, u));
  print(sameNonNull<int>(1, 1));
  final s = 'ab';
  print(identical(s, s));
  final r = (1, 2);
  print(identical(r, r));
  void f() {}
  print(identical(f, f));
  print(identical(main, main));
  final o = Object();
  print(identical(o, Object()));
  print(identical(o, o));
}
