// A class that implements the interface of a class of another library has none
// of its private members: an access throws, even when the member is small
// enough to be written in place of the call.
import 'other.dart';

class A {
  A(this.own);
  int own;
  bool get _big => own > 2;
  set _own(int v) => own = v;
  int get _own => own;
  int _add(int n) => own + n;
  void _nothing() {}
  final List<int> _list = [1, 2];
  int _x = 5;
  final int _y = 6;
  bool _is(A o) => identical(this, o);
}

/// The classes that implement this one declare the same names, or answer to all.
class Other {
  Other(this.own);
  int own;
  bool get _big => own > 2;
  int _x = 5;
  final List<int> _list = [1, 2];
}

/// In this library it does have them.
class Near implements Other {
  @override
  int own = 40;
  @override
  bool get _big => false;
  @override
  int _x = 42;
  @override
  final List<int> _list = [3];
}

@pragma('dart2js:never-inline')
String tried(Object? Function() f) {
  try {
    return '${f()}';
  } on NoSuchMethodError {
    return 'none';
  }
}

@pragma('dart2js:never-inline')
String all(A a) => [
      tried(() => a._big),
      tried(() => a._own),
      tried(() => a._own = 3),
      tried(() => a._own += 2),
      tried(() => a._add(1)),
      tried(() {
        a._nothing();
        return 'done';
      }),
      tried(() => a._list.length),
      tried(() {
        a._list.add(9);
        return a._list;
      }),
      tried(() => a._x),
      tried(() => a._x = 8),
      tried(() => a._y),
      tried(() => a._is(a)),
      '${a.own}',
    ].join(' ');

@pragma('dart2js:never-inline')
String others(Other o) => [tried(() => o._big), tried(() => o._x), tried(() => o._x = 8), tried(() => o._list.length), '${o.own}'].join(' ');

/// The access throws where it is written, not where its value is used.
@pragma('dart2js:never-inline')
String order(A a, List<String> out) {
  try {
    out.add('before');
    final x = a._x, y = a._y;
    out.add('read');
    for (final e in a._list) {
      out.add('$e');
    }
    out.add('${x + y}');
  } on NoSuchMethodError {
    out.add('none');
  }
  return out.join(' ');
}

void main() {
  for (final a in [A(1), Far(7), Below(9)]) {
    print(all(a));
    print(order(a, []));
  }
  for (final o in [Other(1), Near(), Named(8), Answers(10)]) {
    print(others(o));
  }
  print(Named(3).text());
}
