// Chains of mixin applications (`class C2 = C1 with B;`): a constructor called
// directly, torn off or by `super(…)` of a subclass creates the class that was
// asked for, and initializes the fields of every mixin of the chain, once and in
// the same order.
final List<String> log = [];

T note<T>(String what, T value) {
  log.add(what);
  return value;
}

class Root<T> {
  final T value;
  final int size = note('Root.size', 1);
  final String how;
  Root(this.value) : how = note('Root', 'unnamed');
  Root.optional(this.value, [int n = 2, String? s])
      : how = note('Root.optional', 'optional $n $s');
  Root.named(this.value, {int n = 3, required String s})
      : how = note('Root.named', 'named $n $s');
  Root._private(this.value, {int n = 4})
      : how = note('Root._private', 'private $n');
  Root.redirecting(T value) : this.optional(value, 5, 'r');
}

mixin A {
  final int a = note('A.a', 10);
  late final int lateA = note('A.lateA', a + 1);
}
mixin B {
  String b = note('B.b', 'b');
  final List<int> listB = note('B.listB', [20]);
}
mixin C<E> {
  final List<E> c = note('C.c', <E>[]);
  int? unset;
}

class R1 = Root<int> with A;
class R2 = R1 with B;
class R3 = R2 with C<String>;
class G1<T> = Root<T> with A;
class G2<T> = G1<List<T>> with B;
class G3<T> = G2<T> with C<T>;
class Joined = Root<int> with A, B, C<int>;
class JoinedAgain = Joined with M;

mixin M {
  final int m = note('M.m', 30);
}

class Sub2 extends R2 {
  final int own = note('Sub2.own', 40);
  Sub2(super.value);
  Sub2.optional(super.value, [super.n, super.s]) : super.optional();
  Sub2.named(super.value, {super.n, required super.s}) : super.named();
  Sub2.private(int value) : super._private(value, n: 6);
  Sub2.redirecting(super.value) : super.redirecting();
}

class Sub3 extends R3 with M {
  Sub3(super.value);
  Sub3.optional(int value) : super.optional(value, 7);
  Sub3.named(int value) : super.named(value, s: 'sub');
  Sub3.private(super.value) : super._private();
}

class SubG<T> extends G3<T> {
  SubG(super.value);
  SubG.named(super.value) : super.named(s: 'generic');
  SubG.private(super.value) : super._private(n: 8);
}

class Constant<T> {
  final T value;
  final Object? other;
  const Constant(this.value) : other = null;
  const Constant.optional(this.value, [this.other = 'default']);
  const Constant.named(this.value, {this.other = const [1]});
  const Constant._private(this.value) : other = 'private';
}

mixin X {
  String get x => 'x of $runtimeType';
}
mixin Y {
  String get y => 'y of $runtimeType';
}
mixin Z {
  String get z => 'z of $runtimeType';
}
class K1 = Constant<int> with X;
class K2 = K1 with Y;
class K3 = K2 with Z;
class KG1<T> = Constant<T> with X;
class KG2<T> = KG1<T> with Y;

abstract class Face<T> {
  const factory Face(T value) = KFace<T>;
  const factory Face.named(T value, {Object? other}) = KFace<T>.named;
  const factory Face.closed(int value) = KClosed;
  const factory Face.alias(int value) = KAlias;
}
class KFace<T> = KG1<T> with Y implements Face<T>;
class KClosed = Constant<int> with X implements Face<Never>;
typedef KAlias = KClosed;

class SubK extends K3 {
  const SubK(super.value);
  const SubK.optional(super.value, [super.other]) : super.optional();
  const SubK.named(super.value, {super.other}) : super.named();
  const SubK.private(super.value) : super._private();
}

void show(Root<Object?> r) {
  final parts = <Object?>[
    r.runtimeType,
    r.value,
    r.size,
    r.how,
    if (r is A) ...[(r as A).a, (r as A).lateA],
    if (r is B) ...[(r as B).b, (r as B).listB],
    if (r is C) ...[(r as C).c is List<int>, (r as C).unset],
    if (r is M) (r as M).m,
    if (r is Sub2) r.own,
  ];
  print(parts.join(' '));
  print('  ${log.join(' ')}');
  log.clear();
}

void showConstant(Constant<Object?> k) {
  print([
    k.runtimeType,
    k.value,
    k.other,
    if (k is X) (k as X).x,
    if (k is Y) (k as Y).y,
    if (k is Z) (k as Z).z,
  ].join(', '));
}

void main() {
  print('-- one mixin');
  show(R1(1));
  show(R1.optional(1, 0));
  show((R1.named)(1, s: 't'));

  print('-- two mixins');
  show(R2(1));
  show(R2.optional(1, 0, 's'));
  show(R2.named(1, s: 's', n: 9));
  show(R2._private(1, n: 9));
  show(R2.redirecting(1));
  show((R2.new)(2));
  show((R2.optional)(2));
  show((R2.named)(2, s: 't'));
  show((R2._private)(2));
  show((R2.redirecting)(2));

  print('-- three mixins');
  show(R3(1));
  show(R3.optional(1));
  show(R3.named(1, s: 's'));
  show(R3._private(1));
  show(R3.redirecting(1));
  show((R3.new)(2));
  show((R3.optional)(2, 0, 't'));
  show((R3.named)(2, n: 0, s: 't'));
  show((R3._private)(2, n: 0));
  show((R3.redirecting)(2));

  print('-- three mixins at once');
  show(Joined.named(1, s: 's'));
  show((Joined._private)(2));
  show(JoinedAgain.named(1, s: 's'));
  show((JoinedAgain._private)(2));

  print('-- generic');
  show(G2<int>.named([1], s: 's'));
  show(G2._private(['inferred']));
  show(G3<int>.optional([1]));
  show(G3<String>._private(['s'], n: 9));
  show((G3<int>.new)([2]));
  show((G3<int>.named)([2], s: 't'));
  final G3<bool> Function(List<bool>) contextual = G3._private;
  show(contextual([true]));

  print('-- superclass of a class');
  show(Sub2(1));
  show(Sub2.optional(1));
  show(Sub2.optional(1, 0, 's'));
  show(Sub2.named(1, s: 's'));
  show(Sub2.private(1));
  show(Sub2.redirecting(1));
  show(Sub3(1));
  show(Sub3.optional(1));
  show(Sub3.named(1));
  show(Sub3.private(1));
  show((Sub3.private)(2));
  show(SubG<int>([1]));
  show(SubG<int>.named([1]));
  show((SubG<String>.private)(['s']));

  print('-- constants');
  showConstant(const K2(1));
  showConstant(const K2.optional(1));
  showConstant(const K2.named(1, other: 'o'));
  showConstant(const K2._private(1));
  showConstant(const K3(1));
  showConstant(const K3.optional(1, 'o'));
  showConstant(const K3.named(1));
  showConstant(K3._private(1));
  showConstant((K3.named)(2));
  showConstant((K3._private)(2));
  showConstant(const KG2<int>.named(1));
  showConstant((KG2<String>._private)('s'));
  showConstant(const SubK(1));
  showConstant(const SubK.optional(1));
  showConstant(const SubK.named(1));
  showConstant(const SubK.private(1));
  showConstant(const Face<int>(1) as Constant<Object?>);
  showConstant(const Face<int>.named(1, other: 2) as Constant<Object?>);
  showConstant(const Face<Never>.closed(1) as Constant<Object?>);
  showConstant(const Face<Never>.alias(1) as Constant<Object?>);
  print(identical(const Face<int>(1), const KFace<int>(1)));
  print(identical(const K3.optional(1), const K3.optional(1, 'default')));
  print(identical(const K3.optional(1), const K2.optional(1)));
  print(identical(const KG2<int>(1), const KG2<num>(1)));
}
