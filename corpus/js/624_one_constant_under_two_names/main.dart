// One constant that two places of the program create under different names: the
// function itself and a constant that holds it, in two libraries, inside
// another constant, through a type alias, in an annotation. Each group has a
// type argument of its own, so nothing else in the program is equal to it. The
// last group has constants that one place alone creates.
import 'other.dart' as other;
import 'shapes.dart';

const copy = top;
const same = copy;
const make = Box.new;

const (K Function(K), int) pairOfK = (copy, 1);

final variable = top;

@Holder<F>(top)
class Annotated {}

String compare(Object? a, Object? b) => '${a == b} ${identical(a, b)}';

int Function(int) one() => top;
A Function(A) byName() => copy;
B Function(B) byChain() => same;
Box<C> Function(C) constructor() => make;
D Function(D) inHolder() => const Holder<D>(copy).function;
E Function(E) inList() => const <E Function(E)>[same][0];
F Function(F) likeTheAnnotation() => copy;
Box<G> Function(G) alias() => Boxes.new;
Two<H> Function(H) otherAlias() => TwoOfH.new;
I Function(I) inParentheses() => (same);
J Function(J) ofTheClass() => Shapes.keep;
K Function(K) inRecord() => pairOfK.$1;
L? Function(L?) nullable() => copy;
M Function(M) byVariable() => variable;

void main() {
  print('name ${compare(byName(), other.byName())}');
  print('chain ${compare(byChain(), other.byChain())}');
  print('constructor ${compare(constructor(), other.constructor())}');
  print('holder ${compare(inHolder(), other.inHolder())}');
  print('holders ${compare(const Holder<D>(copy), other.holder)}');
  print('list ${compare(inList(), other.inList())}');
  print(
      'annotation ${compare(likeTheAnnotation(), other.likeTheAnnotation())}');
  print('alias ${compare(alias(), other.alias())}');
  print('another alias ${compare(otherAlias(), other.otherAlias())}');
  print('parentheses ${compare(inParentheses(), other.inParentheses())}');
  print('class ${compare(ofTheClass(), other.ofTheClass())}');
  print('record ${compare(inRecord(), other.inRecord())}');
  print('nullable ${compare(nullable(), other.nullable())}');
  print('variable ${compare(byVariable(), other.byVariable())}');
  print('key ${other.names[byName()]} ${other.names[constructor()]}');
  print('set ${other.some.contains(byChain())} ${other.some.contains(one())}');
  switch (constructor()) {
    case other.makeC:
      print('case');
    case _:
      print('no case');
  }

  final functions = [for (var i = 0; i < 3; i++) one()];
  print('one place ${compare(functions[0], functions[2])} ${functions[1](4)}');
  final boxes = [for (var i = 0; i < 2; i++) Box<N>.new];
  print('one place ${compare(boxes[0], boxes[1])}');
  print('two types ${compare(byName(), byChain())}');
}
