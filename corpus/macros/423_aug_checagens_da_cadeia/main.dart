// experimentos: macros
// O que está dividido entre a classe e a sua augmentation vale como uma
// declaração só nas checagens que recusam um programa: campo declarado numa
// parte e inicializado na outra, membro abstrato implementado na outra, par de
// getter e setter, `factory`, construtor que redireciona, e o mesmo em mixin.
import augment 'cadeia_aug.dart';

abstract class Forma {
  num get area;
  set escala(num v);
}

class Quadrado implements Forma {
  final num lado;
  num fator = 1;
  external Quadrado(num lado);
  Quadrado.unitario() : this(1);
  num get dobro => area * 2;
  external String descreve();
}

class Contador {
  static int total = 0;
  int get valor => _valor;
  int operator -(int n) => _valor - n;
}

mixin Nomeado {
  String get nome;
  external String saudacao();
}

class Pessoa with Nomeado {
  final String nome;
  Pessoa(this.nome);
}

void main() {
  final q = Quadrado(3)..escala = 2;
  print([q.lado, q.area, q.dobro, q.descreve(), Quadrado.unitario().area]);
  print([Quadrado.duplo(2).lado, Quadrado.de(5).lado]);
  final c = Contador.novo()..valor = 7;
  print([(-c).valor, c - 2]);
  print([c.valor, c.passo, Contador.total, Contador.cria(3).passo]);
  print([Pessoa('Ana').saudacao(), Pessoa('Bia').inicial]);
}
