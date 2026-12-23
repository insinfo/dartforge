// Constants the CFE evaluates and the analyzer refuses: `a!`, `a?.length` of a
// null constant, the representation of a creation (`X(4).i`), the tear-off of
// an extension type's constructor.
const int? n = 4;
const String? s = null;
const String? s2 = 'abc';
const int? nul = null;
extension type const X(int i) {
  const X.two(int a) : i = a * 2;
  X.other(this.i);
}
extension type const G<T>(T v) {}
typedef AX = X;

class H {
  final int a;
  final int? b;
  final int? c;
  const H(int? p, String? q)
      : a = p!,
        b = q?.length,
        c = q?.length;
}

class Def {
  final int v;
  const Def([this.v = n!]);
}

const top = X(4).i;
const viaTwo = X.two(5).i;
const alias = AX(6).i;
const g = G<String>('q').v;
const t = X.new;
const tg = G<int>.new;
const ta = AX.new;
const t2 = X.two;
void main() {
  const a = n!;
  const b = s?.length;
  const c = s2?.length;
  const d = X(4).i + 1;
  print('$a $b $c $d $top $viaTwo $alias $g');
  print('${t(3).i} ${tg(8).v} ${ta(9).i} ${t2(4).i} ${identical(t, X.new)} ${identical(t, ta)}');
  const h = H(3, null);
  const h2 = H(5, 'four');
  print('${h.a} ${h.b} ${h2.a} ${h2.b} ${h2.c}');
  print('${const Def().v} ${Def().v} ${const [n!, X(2).i]} ${const {
    'k': X(7)
  }} ${identical(const H(3, null), h)}');
  print(switch (4) { n! => 'four', _ => 'no' });
}
