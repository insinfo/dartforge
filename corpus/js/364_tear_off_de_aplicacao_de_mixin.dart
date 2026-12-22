// A named mixin application (`class B = A with M;`) declares no constructor:
// it forwards each constructor of its superclass. Their tear-offs (`B.new`,
// `B.named`, `H<String>.new`, a generic `H.named`, an implicit instantiation
// in a typed context) are functions that build a `B`, equal and identical to
// themselves.
class A { final int v; A([this.v = 1]); A.named({this.v = 2}); }
mixin M { String m() => 'm'; }
class B = A with M;
class G<T> { final T v; G(this.v); G.named(this.v); }
class H<T> = G<T> with M;
void main() {
  final f = B.new;
  final b = f(5);
  print('${b.v} ${b.m()} ${f().v}');
  print([1, 2].map(B.new).map((b) => b.v).toList());
  final n = B.named;
  print('${n().v} ${n(v: 9).v} ${n is B Function({int v})}');
  print('${identical(B.new, B.new)} ${B.new == B.new}');
  final g = H<String>.new;
  print('${g('s').v} ${g('s') is H<String>} ${g is H<String> Function(String)}');
  final raw = H.named;
  final h = raw<int>(3);
  print('${h.v} ${h is H<int>} ${h.m()}');
  H<double> Function(double) inst = H.new;
  print('${inst(1.5).v} ${inst(1.5) is H<double>}');
}
