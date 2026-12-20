// definicoes: app.prod=true app.sabor=desktop app.nivel=2 app.rotulo=definido
// Constantes de ambiente com `-D`: valem os valores declarados, e as condições
// derivadas delas (`!`, `&&`, `==`, `static const`) decidem os ramos na
// compilação, como no `ngDevModeEnabled` do ngx_next. O caso 210 é o mesmo sem
// `-D`.
const bool desenvolvendo = !bool.fromEnvironment('app.prod');
const String sabor = String.fromEnvironment('app.sabor', defaultValue: 'web');
const int nivel = int.fromEnvironment('app.nivel', defaultValue: 1);
const bool declarado = bool.hasEnvironment('app.rotulo');

class Config {
  static const bool rastreando = bool.fromEnvironment('app.rastro');
  static const String rotulo = String.fromEnvironment('app.rotulo', defaultValue: 'padrão');
}

class Ferramentas {
  final String nome;
  Ferramentas(this.nome);
  void instalar() => print('instaladas: $nome');
}

String caminho() {
  if (desenvolvendo) return 'desenvolvimento';
  if (sabor == 'desktop' && nivel == 2) return 'desktop, nível 2';
  return 'outro';
}

void main() {
  print(desenvolvendo);
  print(sabor);
  print(nivel);
  print(declarado);
  print(Config.rastreando);
  print(Config.rotulo);
  if (desenvolvendo) Ferramentas('desenvolvimento').instalar();
  if (!desenvolvendo && sabor != 'web') Ferramentas(sabor).instalar();
  if (desenvolvendo || Config.rastreando) {
    Ferramentas('rastro').instalar();
  } else {
    print('sem rastro');
  }
  if (nivel == 2) print('nível dois');
  if (const bool.fromEnvironment('app.prod') && declarado) print('produção declarada');
  print(caminho());
}
