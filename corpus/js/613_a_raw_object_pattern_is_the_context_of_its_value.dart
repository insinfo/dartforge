// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// The raw type of an object pattern is instantiated to bounds as the context of
// the initializer, for classes, extension types and aliases; then its arguments
// come from the type of the value.
class C<T> { final T x; C(this.x); Type get t => T; }
class Bd<T extends num> { final T x; Bd(this.x); Type get t => T; }
extension type E<T>(T x) { Type get t => T; }
extension type Bx<T extends num>(T x) { Type get t => T; }
typedef AC<T> = C<T>;
typedef AE<T> = E<T>;
E<T> mk<T>(T x) => E<T>(x);
List<T> ml<T>(T x) => <T>[x];
void main() {
  { var C(:t, :x) = C(1); print('C $t ${[x].runtimeType}'); }
  { var Bd(:t, :x) = Bd(1); print('Bd $t ${[x].runtimeType}'); }
  { var E(:t, :x) = E(1); print('E $t ${[x].runtimeType}'); }
  { var Bx(:t, :x) = Bx(1); print('Bx $t ${[x].runtimeType}'); }
  { var AC(:t, :x) = C(1); print('AC $t ${[x].runtimeType}'); }
  { var AE(:t, :x) = E(1); print('AE $t ${[x].runtimeType}'); }
  { var E(:t, :x) = E<int>(1); print('E<int> $t ${[x].runtimeType}'); }
  { var E(:t, :x) = mk(1); print('mk $t ${[x].runtimeType}'); }
  { final e = E(1); var E(:t, :x) = e; print('e $t ${[x].runtimeType}'); }
  { var List(:first) = [1]; print('List ${[first].runtimeType}'); }
  { var List(:first) = ml(1); print('ml ${[first].runtimeType}'); }
  { var (E(:t), C(t: u)) = (E(1), C(1)); print('rec $t $u'); }
  { var [E(:t)] = [E(1)]; print('list $t'); }
  for (final E(:t, :x) in [E(1)]) print('for $t ${[x].runtimeType}');
  for (final C(:t, :x) in [C(1)]) print('forC $t ${[x].runtimeType}');
  switch (E(1)) { case E(:var t): print('sw $t'); }
  if (E(1) case E(:var t)) print('if $t');
  int t; E(t: _, x: t) = E(1); print(t);
}
