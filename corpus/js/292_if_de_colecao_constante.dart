// definicoes: app.hidratar=false app.extras=true
// `if` de coleção com condição constante: só o lado vivo é emitido, e o que só
// o lado morto criava (aqui, `Hidratacao`) sai do arquivo de produção, como no
// `main` do showcase do ngx_next (`if (hydrate) provideClientHydration()`).
const bool hidratar = bool.fromEnvironment('app.hidratar', defaultValue: true);
const bool extras = bool.fromEnvironment('app.extras');
const String perfil = String.fromEnvironment('app.perfil', defaultValue: 'web');

class Provedor {
  final String nome;
  const Provedor(this.nome);
  @override
  String toString() => 'Provedor($nome)';
}

class Hidratacao extends Provedor {
  Hidratacao() : super('hidratação');
}

List<Object> provedores() => [
      const Provedor('base'),
      if (hidratar) Hidratacao(),
      if (extras) const Provedor('extras') else const Provedor('sem extras'),
      if (!extras) ...[Hidratacao(), Hidratacao()],
      if (perfil == 'web') for (var i = 0; i < 2; i++) Provedor('web $i'),
    ];

void main() {
  print(provedores());
  print({'a', if (hidratar) 'hidratar', if (extras) 'extras'});
  print({'base': 1, if (!hidratar) 'sem hidratação': 2, if (perfil != 'web') 'outro': 3});
  var n = 0;
  final contados = [if (extras) n++, if (hidratar) n++, n];
  print(contados);
}
