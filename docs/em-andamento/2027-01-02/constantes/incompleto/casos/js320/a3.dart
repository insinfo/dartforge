class C {
  final String s;
  const C(num d) : s = "$d";
}

const zero = C(-0.0), plain = C(0), big = C(1152921504606846976);

String label(Object o) => switch (o) {
      const C(0) => 'zero',
      big => 'big',
      _ => 'other',
    };

void main() {
  print(identical(zero, plain));
  print([label(zero), label(plain), label(big), label(C(0))]);
  const set = {zero, big};
  print([set.contains(plain), set.contains(const C(1152921504606846976))]);
  const C('1' == '1' ? 1 : 2);
  const check = A(-0.0);
  print(check.ok);
}

class A {
  final bool ok;
  const A(num n) : assert("$n" == "0"), ok = "$n" == "0";
}
