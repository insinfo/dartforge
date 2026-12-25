import 'shapes.dart';

const byAnotherName = top;
const box = Box.new;
const Box<C> Function(C) makeC = box;
const holder = Holder<D>(top);

A Function(A) byName() => top;
B Function(B) byChain() => byAnotherName;
Box<C> Function(C) constructor() => Box.new;
D Function(D) inHolder() => holder.function;
E Function(E) inList() => top;
F Function(F) likeTheAnnotation() => top;
Box<G> Function(G) alias() => Box<G>.new;
Two<H> Function(H) otherAlias() => Two<H>.new;
I Function(I) inParentheses() => top<I>;
J Function(J) ofTheClass() => kept;
K Function(K) inRecord() => top;
L? Function(L?) nullable() => top;
M Function(M) byVariable() => top;

const names = {byName_: 'A', makeC: 'C'};
const A Function(A) byName_ = byAnotherName;
const some = <Object>{top<B>};
