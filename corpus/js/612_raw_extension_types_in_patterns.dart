// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// An object pattern of an extension type (or of an alias) without type
// arguments takes them from the type of the matched value, and its bounds when
// that type says nothing.
extension type E<T>(Object? l) { Type get t => T; }
extension type B<T extends num>(Object? l) { Type get t => T; }
extension type L<T>(List<T> l) { Type get t => T; }
extension type S<T>(L<T> l) implements L<T> { Type get u => T; }
extension type I<T>(List<T> l) implements List<T> { Type get u => T; }
extension type P<A, Z extends List<A>>(Object? l) { Type get a => A; Type get z => Z; }
T id<T>(T x) => x;
void main() {
  Object? o = 1; dynamic d = 1; List<int> li = [1]; num n = 1;
  switch (o) { case E(:var t): print('obj $t'); }
  switch (d) { case E(:var t): print('dyn $t'); }
  switch (o) { case B(:var t): print('B obj $t'); }
  switch (li) { case E(:var t): print('list E $t'); }
  switch (li) { case B(:var t): print('list B $t'); }
  switch (li) { case L(:var t): print('list L $t'); }
  switch (L<int>(li)) { case S(:var t, :var u): print('L as S $t $u'); }
  switch (S<int>(L<int>(li))) { case L(:var t): print('S as L $t'); }
  switch (li) { case I(:var u): print('list I $u'); }
  switch (I<int>(li)) { case I(:var u, :var first): print('I I $u ${id(first).runtimeType}'); }
  switch (I<int>(li)) { case List(:var first): var x = [first]; print('I list ${x.runtimeType}'); }
  switch (I<int>(li)) { case L(:var t): print('I as L $t'); }
  switch (P<int, List<int>>(1)) { case P(:var a, :var z): print('P $a $z'); }
  switch (o) { case P(:var a, :var z): print('Po $a $z'); }
  if (o case E<Object?>(:var t) && E(t: var q)) print('and $t $q');
  if (E<int>(1) case E() && var w) print('w ${w.t}');
  if (L<int>(li) case L(l: var w)) { var y = [w]; print('rep ${y.runtimeType}'); }
  E<int>? en = E<int>(1);
  if (en case E(:var t)) print('nul $t');
  if (en case E(:var t)?) print('nul2 $t');
}
