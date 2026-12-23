// O que a parte pulada por um atalho de nulo promove ou atribui não vale depois dele: `?.m(arg)`, `?.x = v`, `?[i] = v`, `??=`, `??`, `op=`, `++` e uma cascata dentro de outra.
class A {
  A(this.f, [this.next]);
  int f;
  int? n;
  A? next;
  void m(int x) => f += x;
  int? r(int x) => null;
  int operator [](int i) => f + i;
  void operator []=(int i, int v) => f = v;
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

int chamada(A? q, A? r) {
  q?.m(r!.f);
  return r!.f;
}

int escrita(A? q, A? r) {
  q?.f = r!.f;
  return r!.f;
}

int escritaComposta(A? q, A? r) {
  q?.f += r!.f;
  return r!.f;
}

int indice(A? q, A? r) {
  q?[r!.f] = 3;
  return r!.f;
}

int indiceValor(A? q, A? r) {
  q?[0] = r!.f;
  return r!.f;
}

int indiceComposto(A? q, A? r) {
  q?[r!.f] += 1;
  return r!.f;
}

int leituraIndice(A? q, A? r) {
  q?[r!.f];
  return r!.f;
}

int atribuiNulo(int? v, A? r) {
  v ??= r!.f;
  return v + r!.f;
}

int atribuiNuloCampo(A q, A? r) {
  q.n ??= r!.f;
  return r!.f;
}

int atribuiNuloGuardado(A? q, A? r) {
  q?.n ??= r!.f;
  return r!.f;
}

int seNulo(int? v, A? r) {
  final x = v ?? r!.f;
  return x + r!.f;
}

int cascataNaCascata(A? q, A? r, A? s) {
  q
    ?..next?.m(r!.f)
    ..next?.next = (s!..f += 1);
  return r!.f + s!.f;
}

int cascataDentro(A? q, A? r, A? s) {
  q?..m((r?..m(s!.f)) == null ? 1 : 2);
  return s!.f;
}

int cadeiaLonga(A? q, A? r, A? s) {
  q?.next?.next?.m(r!.f + (s!.f));
  return r!.f + s!.f;
}

String atribui(A? q, A? w, int? a, int? b, int? c, int? d) {
  q?.m(a = 1);
  q?.f = (b = 2);
  q?[c = 3] = (d = 4);
  w?.next?.m(a = 5);
  return '${a == null} ${b == null} ${c == null} ${d == null} $a $b $c $d';
}

int depromove(A? q, int? v) {
  if (v == null) return -1;
  q?.m((v = null) ?? 1);
  return v ?? -2;
}

int teste(A? q, Object o) {
  q?.m((o as int));
  return (o as int) + 1;
}

int logico(A? q, A? r) {
  if (q != null && r!.f > 0) return r!.f;
  return r!.f;
}

int guardaECascata(A? q, A? r) {
  q?.next?..m(r!.f);
  return r!.f;
}

void main() {
  A? a(int i) => i & 1 == 0 ? null : A(10, i & 2 == 0 ? null : A(20, A(30)));
  for (var i = 0; i < 4; i++) {
    for (var j = 0; j < 2; j++) {
      A? q() => a(i);
      A? r() => a(j);
      print('$i $j');
      print([
        t(() => chamada(q(), r())), t(() => escrita(q(), r())), t(() => escritaComposta(q(), r())), t(() => indice(q(), r())), //
        t(() => indiceValor(q(), r())), t(() => indiceComposto(q(), r())), t(() => leituraIndice(q(), r())), t(() => atribuiNulo(q()?.f, r())),
        t(() => atribuiNuloCampo(A(1)..n = q()?.f, r())), t(() => atribuiNuloGuardado(q(), r())), t(() => seNulo(q()?.f, r())),
      ]);
      print([
        t(() => cascataNaCascata(q(), r(), r())), t(() => cascataDentro(q(), q(), r())), t(() => cascataDentro(A(0), q(), r())),
        t(() => cadeiaLonga(q(), r(), A(1))), t(() => cadeiaLonga(q(), A(1), r())), atribui(q(), r(), null, null, null, null), //
        depromove(q(), 5), t(() => teste(q(), j == 0 ? 1 : 'x')), t(() => logico(q(), r())), t(() => guardaECascata(q(), r())),
      ]);
    }
  }
}
