// A constant factory that redirects to the primary constructor of an extension type: the value is
// the argument, seen with the type arguments of the redirection.
extension type const Wide.raw(Object? value) {
  const factory Wide.wrap(Object? value) = Wide.raw;
  const factory Wide.twice(Object? value) = Wide.wrap;
}

extension type const P(int? value) {}

extension type const E<T>(T value) {
  const E.pass(dynamic x) : this(x);
  const factory E.make(dynamic x) = E<T>.pass;
  const factory E.direct(T x) = E<T>;
  const factory E.same(T x) = E;
  const factory E.named(T x) = E.new;
}

extension type const Two<A, B>.of(Map<A, B> m) {
  const factory Two.again(Map<A, B> x) = Two<A, B>.of;
}

const dynamic nothing = Wide.wrap(null);
const Object? a = P(nothing);
const Object? w = Wide.wrap('x');
const String t = w as String;
const String u = (Wide.twice('y') as Object?) as String;
const Object? b = E<int>.make(1);
const Object? c = E<int>.direct(2);
const Object? d = E<int>.same(3);
const Object? e = E<String>.named('4');
const Object? g = Two<String, int>.again(<String, int>{'a': 1});
const Set<Object?> all = {Wide.wrap(1), E<int>.direct(2), Wide.twice('1')};

void main() {
  print('$a $w $t $u $b $c $d $e $g');
  print(all);
  print(identical(w, 'x'));
  print(identical(g, const <String, int>{'a': 1}));
}
