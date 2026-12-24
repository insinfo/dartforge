// ddc-wrong: dartdevc 3.6.2 leaves out the stub that checks a covariant argument of an inherited method with a named parameter, and of a private method when a class of another library in between declares the same name; the VM checks both.
// Covariance of private members with the same name in two libraries: a member of
// the other library neither makes a parameter of this one covariant nor hides
// the check that it needs.
import 'other.dart';

String tried(String Function() f) {
  try {
    return f();
  } on TypeError {
    return 'TypeError';
  }
}

abstract class Taker<T> {
  String _m(T x);
  String _n(T x, {T? y});
  String _k(covariant num x);
  set _s(T x);
}

/// None of its parameters is covariant.
class Plain {
  String _m(num x) => 'main.m$x';
  String _n(num x, {num? y}) => 'main.n$x,$y';
  String _k(num x) => 'main.k$x';
  num _s = 0;
}

/// The check is that of this library, and the implementation too.
class Direct extends Plain implements Taker<num> {}

/// Between the implementation and the interface, a class of the other library
/// with the same names.
class Between extends OtherOverPlain implements Taker<num> {}

/// A class with a stub for each library.
class Both extends OtherOverPlain implements Taker<num>, OtherTaker<int> {}

/// The mixin of the other library is not the implementation.
class Mixed extends Plain with OtherMixin implements Taker<num> {}

/// It overrides nothing: its parameters are not covariant.
class Apart extends OtherGeneric<int> {
  String _m(int x) => 'apart.m$x';
  String _n(int x, {int? y}) => 'apart.n$x,$y';
  String _k(int x) => 'apart.k$x';
  int _s = 1;
  String _g<X extends num>(X x) => 'apart.g$x';
}

/// And here they are.
class Joined extends Generic<int> {
  @override
  String _m(int x) => 'joined.m$x';
}

class Generic<T> {
  String _m(T x) => 'generic.m$x';
}

@pragma('dart2js:never-inline')
String taken(Taker<Object> t, Object x) => [
      tried(() => t._m(x)),
      tried(() => t._n(1, y: x)),
      tried(() => t._n(x)),
      tried(() {
        t._s = x;
        return 'set';
      }),
    ].join(' ');

@pragma('dart2js:never-inline')
String wide(Taker<num> t, dynamic x) => tried(() => t._k(x));

@pragma('dart2js:never-inline')
String kinds(Object? f) => '${f is String Function(num)} ${f is String Function(int)} ${f is String Function(Object?)}';

void main() {
  for (final t in <Taker<num>>[Direct(), Between(), Both(), Mixed()]) {
    print([taken(t, 1), taken(t, 'x'), wide(t, 2), wide(t, 'y')]);
  }
  final b = Both();
  print([takenOther(b, 3), takenOther(b, 'z'), b._m(1.5), b._s]);
  print([takenOther(Fixed(), 3), takenOther(Fixed(), 'z')]);
  final a = Apart();
  print([a._m(1), a._n(2, y: 3), a._k(4), a._s, a._g(5), otherOf(a, 6), tried(() => otherOf(a, 'w'))]);
  a._s = 7;
  print([a._s, kinds(a._m), kinds(a._k), kinds(Joined()._m), kinds(Plain()._m), kinds(Direct()._m), kinds(b._m)]);
  final Generic<Object> g = Joined();
  print([g._m(1), tried(() => g._m('v'))]);
}

/// The interface of the other library over a class of the other library; the
/// class that puts them together is here.
class Fixed extends OtherPlain implements OtherTaker<int> {}
