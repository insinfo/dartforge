// Três atalhos de execução da produção, com as respostas da VM:
// * a instanciação de uma função genérica com um argumento de tipo (`id<int>`)
//   chama a função sem montar um vetor a cada chamada, com qualquer número de
//   argumentos, por `Function.apply` e por chamada dinâmica; a igualdade das
//   instanciações continua a do Dart;
// * a leitura de um `static const` de classe e de um valor de enum fica numa
//   variável do módulo depois da primeira vez, também num `case`;
// * um campo `late` sem inicializador guarda `null` e se distingue do campo
//   nunca escrito.

T id<T>(Object? v) => v as T;
T pick<T>(T a, [T? b, T? c, T? d]) => d ?? c ?? b ?? a;
T none<T>() => 'nada' as T;
R two<R, S>(S s) => s as R;

T Function(Object?) caster<T>(List<T> source) => id<T>;

enum Modo { global, alvo, nenhum }

class Constantes {
  static const int limite = 3;
  static const List<String> nomes = ['a', 'b'];
  static const Modo padrao = Modo.alvo;
}

String descreve(Modo m) {
  switch (m) {
    case Modo.global:
      return 'global';
    case Constantes.padrao:
      return 'padrão';
    case Modo.nenhum:
      return 'nenhum';
  }
}

class Celula {
  late int? valor;
  late final String nome;
  late Object? vazio;
}

void nada() {}

void main() {
  final c = caster(<int>[]);
  print(c(41) + 1);
  final p = pick<String>;
  print('${p('a')} ${p('a', 'b')} ${p('a', null, 'c')} ${p('a', null, null, 'd')}');
  final Function f = p;
  print(Function.apply(f, ['x', 'y', 'z']));
  print((f as dynamic)('w'));
  final n = none<String>;
  print(n());
  print(caster(<int>[]) == caster(<int>[]));
  print(caster(<int>[]) == caster(<String>[]));
  print(identical(id<int>, id<int>));
  final t = two<int, String>;
  try {
    print(t('z'));
  } on TypeError {
    print('conversão recusada');
  }
  try {
    print((c as dynamic)());
  } on NoSuchMethodError {
    print('sem argumento');
  }
  print(c.runtimeType);

  var soma = 0;
  for (var i = 0; i < Constantes.limite; i++) {
    soma += Constantes.nomes[i % 2].length;
    print(descreve(i == 0 ? Modo.global : i == 1 ? Constantes.padrao : Modo.nenhum));
  }
  print(soma);
  print(identical(Constantes.nomes, const ['a', 'b']));
  print(identical(Modo.global, Modo.values.first));
  print('${Modo.values} ${Constantes.padrao == Modo.alvo} ${Modo.alvo.index}');

  final cel = Celula();
  try {
    print(cel.valor);
  } on Error catch (e) {
    print('não iniciado: ${e.runtimeType}');
  }
  cel.valor = null;
  print('valor ${cel.valor}');
  cel.nome = 'x';
  try {
    cel.nome = 'y';
  } on Error catch (e) {
    print('já iniciado: ${e.runtimeType}');
  }
  print(cel.nome);
  cel.vazio = nada as Object?;
  print(cel.vazio == nada);
}
