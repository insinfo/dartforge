const big = 1152921504606846976;

class Plain {
  final String s = "$big";
  final int n = "${-0.0}".length;
}

class Const {
  final String s = "$big";
  final int n = "${-0.0}".length;
  final bool b = "$big" == "1152921504606846976";
  const Const();
}

class Params {
  final String s = "$big";
  final String t;
  const Params(num n) : t = "${-0.0}|$n|${big * 2}|${1e21}";
}

void main() {
  print("$big");
  print("${-0.0}");
  print("${-0.0}".length);
  final p = Plain();
  print([p.s, p.n]);
  final c = Const();
  print([c.s, c.n, c.b]);
  const d = Const();
  print([d.s, d.n, d.b]);
  final e = Params(-0.0);
  print([e.s, e.t]);
  const f = Params(-0.0);
  print([f.s, f.t]);
}
