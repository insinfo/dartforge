augment library 'main.dart';

augment class Quadrado {
  augment Quadrado(num lado) : this.lado = lado;
  Quadrado.duplo(num l) : lado = l * 2, fator = 2;
  factory Quadrado.de(num l) => Quadrado(l);
  num get area => lado * lado * fator;
  set escala(num v) => fator = v;
  augment String descreve() => 'quadrado de $lado';
}

augment class Contador {
  int _valor;
  final int passo;
  Contador._(this._valor, {this.passo = 1}) {
    total++;
  }
  factory Contador.novo() => Contador._(0);
  factory Contador.cria(int passo) = _Rapido;
  set valor(int v) => _valor = v;
  Contador operator -() => Contador._(-_valor, passo: passo);
}

class _Rapido extends Contador {
  _Rapido(int passo) : super._(0, passo: passo);
}

augment mixin Nomeado {
  augment String saudacao() => 'oi, $nome';
  String get inicial => nome[0];
}
