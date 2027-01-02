// Operators in the constructor of a constant.
class Ops {
  final Object? a, b, c, d, e, f, g, h;
  const Ops(num n, int i, Object? o)
      : a = -n,
        b = i << 3,
        c = i >> 1,
        d = ~i,
        e = i ~/ 3,
        f = i % 5,
        g = o is int,
        h = identical(n, 0) || n == 0;
}

class Text {
  final int length;
  final bool zero;
  final String join;
  const Text(num n)
      : length = "$n".length,
        zero = "$n" == "0",
        join = "$n" + "|" + "${n * 2}|${-n}";
}

const big = 1152921504606846976;

class Field {
  final String s = "$big";
  final String t;
  final int n = "${-0.0}".length;
  const Field(num n) : t = "$n";
}

extension type const X(String s) {
  const X.of(num n) : this("x$n");
  const X.also(num n) : s = "y$n";
}

class Y {
  final X x;
  const Y(this.x);
}

class Base<T extends Object?> {
  final T value;
  final String label;
  const Base(this.value, {String? label}) : label = label ?? "v$value";
}

class Mixed = Base<num> with M;

mixin M {}

abstract class Shape {
  const factory Shape(num n) = Square;
}

class Square implements Shape {
  final String s;
  const Square(num n) : s = "s$n";
}

class Huge {
  final String s;
  const Huge(Object? n) : s = "$n";
}

void main() {
  const o = Ops(-0.0, 1152921504606846976, 1.0);
  print([o.a, o.b, o.c, o.d, o.e, o.f, o.g, o.h]);
  const p = Ops(3, -7, 1.5);
  print([p.a, p.b, p.c, p.d, p.e, p.f, p.g, p.h]);
  const t = Text(-0.0), u = Text(1152921504606846976);
  print([t.length, t.zero, t.join]);
  print([u.length, u.zero, u.join]);
  const f = Field(-0.0);
  print([f.s, f.t, f.n]);
  final g = Field(-0.0);
  print([g.s, g.t, g.n]);
  const x = X.of(-0.0), y = X.also(1152921504606846976);
  print([x.s, y.s, const Y(X.of(-0.0)).x.s]);
  print([X.of(-0.0).s, X.also(1152921504606846976).s]);
  const m = Mixed(-0.0), b = Base(1152921504606846976);
  print([m.label, b.label]);
  const Shape s = Shape(-0.0);
  print((s as Square).s);
  print(const Huge(1e21).s);
  print(const Huge(1e22).s);
  print(const Huge(-1e21).s);
  print(const Huge(1.7976931348623157e308).s);
  print(const Huge(123456789012345680000.0).s);
  print([const Huge(1e-7).s, const Huge(1.5).s, const Huge(double.nan).s, const Huge(double.infinity).s]);
  print([const Huge(null).s, const Huge(true).s, const Huge("a").s, const Huge(1.0).s]);
  print({const Huge(-0.0): 1, const Huge(1): 2}.length);
}
