class C {
  final String s;
  const C(num d) : s = "$d";
}

class F {
  final num d;
  final String s;
  const F(this.d) : s = "<$d>";
}

class Base {
  final String text;
  const Base(Object o) : text = "b$o";
}

class Sub extends Base {
  const Sub(num n) : super(n);
  const Sub.twice(num n) : super("$n/$n");
}

class Sup extends Base {
  const Sup(super.o);
}

class Redirect {
  final String s;
  const Redirect(this.s);
  const Redirect.of(num n) : this("r$n");
}

class Default {
  final String s;
  const Default([num n = 1152921504606846976]) : s = "$n";
  const Default.named({num n = -0.0}) : s = "$n";
}

enum E {
  big(1152921504606846976),
  zero(-0.0);

  final String s;
  const E(num n) : s = "$n";
}

class L {
  final Object o;
  const L(num n) : o = n > 0 ? "p$n" : "n$n";
}

class G<T> {
  final String s;
  const G(T t) : s = "$t";
}

class Outer {
  final C c;
  final String t;
  const Outer(this.c, num n) : t = "$n";
}

const big = C(1152921504606846976), zero = C(-0.0);

num runtime(num n) => n;

void main() {
  print([big.s, zero.s]);
  print([const F(1152921504606846976).s, const F(-0.0).s]);
  print([const Sub(1152921504606846976).text, const Sub(-0.0).text]);
  print([const Sub.twice(1152921504606846976).text, const Sub.twice(-0.0).text]);
  print([const Sup(1152921504606846976).text, const Sup(-0.0).text]);
  print([const Redirect.of(1152921504606846976).s, const Redirect.of(-0.0).s]);
  print([const Default().s, const Default.named().s]);
  print([for (final e in E.values) e.s]);
  print([const L(1152921504606846976).o, const L(-0.0).o]);
  print([const G<num>(1152921504606846976).s, const G<double>(-0.0).s]);
  print([const Outer(big, 1152921504606846976).t, const Outer(zero, -0.0).t]);
  print([C(runtime(1152921504606846976)).s, C(runtime(-0.0)).s]);
  print([Default().s, Default.named().s]);
  print(identical(const C(-0.0), zero));
  print(identical(const C(0), zero));
}
