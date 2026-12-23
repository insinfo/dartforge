// O que uma seção de `?..` promove ou atribui só vale depois da cascata se a cascata rodou: com o alvo nulo, as seções não rodam.
class A {
  A(this.f);
  int f;
  int k = 1;
  int? n;
  A? next;
  void m(int x) => f += x;
  static int lidos = 0;
}

String tenta(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

int mesmoAlvo(A? q) {
  q?..f = (q!.k)..n = 3;
  return q!.f;
}

int outro(A? q, A? r) {
  q?..m(r!.k)..f += 2;
  return r!.f;
}

int comTeste(A? q, Object? o) {
  q?..m((o as int) + 1);
  return (o as int) + 1;
}

String atribui(A? q, int? v) {
  q?..f = (v = 5);
  return v == null ? 'nulo' : 'valor $v';
}

int definida(A? q, int? v) {
  if (v == null) {
    q?..f = (v = 7)..m(v);
  }
  return v ?? -1;
}

int naCadeia(A? q, A? r) {
  q?.next
    ?..m(r!.k)
    ..next = r;
  return r!.k;
}

void main() {
  for (var i = 0; i < 2; i++) {
    final a = i == 0 ? A(10) : null, b = i == 0 ? null : A(20);
    print(tenta(() => mesmoAlvo(a)));
    print(tenta(() => outro(a, a)));
    print(tenta(() => outro(b, a)));
    print(tenta(() => outro(null, b)));
    print(tenta(() => comTeste(a, i == 0 ? 1 : 'x')));
    print('${atribui(a, null)} ${atribui(b, null)} ${definida(a, null)} ${definida(b, 2)}');
    print(tenta(() => naCadeia(a?..next = A(1), a)));
    print(tenta(() => naCadeia(b, a)));
  }
}
