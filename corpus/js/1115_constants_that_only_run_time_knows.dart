// A constant that the front end leaves to the back end (`fromEnvironment`) has only a static
// type: as the argument of a constant constructor it may still have the right value.
class C {
  final int v;
  const C(this.v);
}

class S {
  const S(int v) : w = v + 1;
  final Object w;
}

extension type const P(int v) {}

const bool other = bool.fromEnvironment('not.defined');
const dynamic d = other ? (1 as Object) : (2 as Object);
const dynamic n = other ? (1 as num) : (2 as num);
const dynamic q = other ? 1 : null;
const Object? a = P(d);
const Object? b = C(d);
const Object? c = C(n);
const Object? e = S(d);
const int f = d as int;
const Object? g = C(q ?? 3);
const List<Object?> l = [C(d), P(d), d];

// What each target knows about its numbers.
const Object nan = identical(double.nan, double.nan) ? 'same' : 'other';
const Object one = identical(1, 1.0) ? (5 as Object) : (5 as Object);
const Object? h = C(one as dynamic);

void main() {
  print('$a ${(b as C).v} ${(c as C).v} ${(e as S).w} $f ${(g as C).v}');
  print('${l.length} ${(l[0] as C).v} ${l[1]} ${l[2]} ${(h as C).v}');
  print(nan == (identical(double.nan, double.nan) ? 'same' : 'other'));
  print(identical(a, d));
  print(identical(b, l[0]));
}
