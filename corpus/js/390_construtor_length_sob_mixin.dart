// O construtor encaminhado por uma aplicação de mixin chamado `length`, propriedade só de leitura de toda função de classe: gravado por `dart.defineValue`, como o da própria classe. `caller`, `arguments`, `name` e os nomes de membros estáticos da superclasse já davam certo e ficam como regressão.
class C {
  final int n;
  C(this.n);
  C.length(int v) : n = v * 10;
  C.caller(int v) : n = v + 1;
  C.arguments(int v) : n = v + 2;
  C.name(int v) : n = v + 3;
}

mixin M {
  int marca = 7;
  String get tag => 'M$marca';
}

mixin N {
  String get outra => 'N';
}

class E = C with M;

class F extends C with M {
  F(int v) : super.length(v);
}

class G = C with M, N;

class S {
  static int get total => 42;
  static int contagem = 0;
  final String s;
  S(this.s);
}

class T extends S {
  T.total() : super('total');
  T.contagem() : super('contagem');
  T(String s) : super(s);
}

class U = T with M;

class V extends T with M {
  V() : super.total();
}

mixin M2 {
  String get b => 'M2';
}

mixin M3 {
  String get c => 'M3';
}

class D extends C with M {
  D.length(int v) : super.length(v);
}

class H = D with M2, M3;

class I extends D with M2, M3 {
  I() : super.length(5);
}

void main() {
  final e = E.length(2);
  print('${e.n} ${e.tag} ${e is C} ${e is M}');
  print('${E.caller(1).n} ${E.arguments(1).n} ${E.name(1).n} ${E(5).n}');
  final f = F(3);
  print('${f.n} ${f.tag}');
  final g = G.length(4);
  print('${g.n} ${g.tag} ${g.outra}');
  final fs = <C Function(int)>[E.length, G.length, E.new];
  print(fs.map((k) => k(1).n).toList());
  print('${U.total().s} ${U.contagem().s} ${U('x').s} ${U.total().tag}');
  print('${V().s} ${V().tag} ${S.total} ${S.contagem}');
  print('${H.length(1).n} ${H.length(1).tag}${H.length(1).b}${H.length(1).c} ${I().n} ${I().c}');
  print(<C Function(int)>[H.length, D.length].map((k) => k(2).n).toList());
  S.contagem = 3;
  print('${S.contagem} ${U.contagem().s}');
}
