// `late` fields that every constructor sets before the object can be seen
// become plain fields in production (`late_once.rs`). Each class below
// either meets the conditions (the reads give the written value) or breaks
// one of them, and then the `LateError` of the VM must still happen: a read
// by a method called from the constructor before the write, a write in a
// conditional branch, a second write (in a method and in the constructor), a
// closure that escapes before the write, a subclass that reads in the
// superclass constructor, `this` escaping before an exception, a constructor
// that does not write, and the field read in its own value.

String erro(Object? Function() f) {
  try {
    return '${f()}';
  } on Error {
    return 'LateError';
  }
}

final List<Object> registro = [];
Object? guardado;

void escapa(Object? Function() f) => print('escapa: ${erro(f)}');

// Meets the conditions: written once at the top level of the body.
class Simples {
  late final int simplesA;
  late int simplesB;
  late final String? simplesC;
  Simples(int x) {
    simplesA = x;
    simplesB = x + 1;
    this.simplesC = null;
  }
  void muda() => simplesB += 10;
  String le() => '$simplesA $simplesB $simplesC';
}

class SubSimples extends Simples {
  SubSimples() : super(7);
}

// A plain field written before, and a superclass without `this`.
class Base0 {
  int k;
  Base0(this.k);
}

class Sub0 extends Base0 {
  int n = 0;
  late final int sub0A;
  Sub0(int x) : super(x) {
    n = x;
    sub0A = x * 3;
  }
}

// Initializer list, field parameter, redirection.
class Lista {
  late final int listaA;
  late final int listaB;
  Lista(this.listaA, int y) : listaB = y * 2;
  Lista.dois() : this(2, 3);
}

class Generico<T> {
  late final T genericoV;
  Generico(T x) {
    genericoV = x;
  }
}

// A method called before the write reads the field.
class MetodoAntes {
  late final int metodoAntesA;
  MetodoAntes() {
    _mostra();
    metodoAntesA = 1;
  }
  void _mostra() => print('metodo antes: ${erro(() => metodoAntesA)}');
}

// Written only in one branch.
class Ramo {
  late final int ramoA;
  Ramo(bool f) {
    if (f) ramoA = 1;
  }
}

// A second write in ramoA method, and two writes in the constructor.
class Dupla {
  late final int duplaA;
  Dupla() {
    duplaA = 1;
  }
  void outra() => duplaA = 2;
}

class DuplaNoConstrutor {
  late final int duplaNoConstrutorA;
  DuplaNoConstrutor() {
    duplaNoConstrutorA = 1;
    duplaNoConstrutorA = 2;
  }
}

// A closure escapes before the write and is called.
class Fecho {
  late final int fechoA;
  Fecho() {
    escapa(() => fechoA);
    fechoA = 1;
  }
}

// The superclass constructor calls fechoA method the subclass overrides.
class SuperChama {
  SuperChama() {
    inicia();
  }
  void inicia() {}
}

class SubLe extends SuperChama {
  late final int subLeA;
  SubLe() {
    subLeA = 5;
  }
  @override
  void inicia() => print('super chama: ${erro(() => subLeA)}');
}

// The superclass constructor lets `this` out to subLeA global.
class SuperRegistra {
  SuperRegistra() {
    registro.add(this);
    leRegistro();
  }
}

class SubRegistrada extends SuperRegistra {
  late final int subRegistradaA;
  SubRegistrada() {
    subRegistradaA = 6;
  }
}

void leRegistro() {
  final o = registro.last;
  if (o is SubRegistrada) print('registro: ${erro(() => o.subRegistradaA)}');
}

// `this` escapes, then an exception before the write; and the write before
// the escape and the exception.
class Excecao {
  late final int excecaoA;
  Excecao(bool falha) {
    guardado = this;
    if (falha) throw StateError('falha');
    excecaoA = 1;
  }
}

class ExcecaoDepois {
  late final int excecaoDepoisA;
  ExcecaoDepois() {
    excecaoDepoisA = 9;
    guardado = this;
    throw StateError('depois');
  }
}

// A constructor that does not write.
class SemEscrita {
  late final int semEscritaA;
  SemEscrita() {
    semEscritaA = 1;
  }
  SemEscrita.vazio();
}

// The field read in its own value.
class Propria {
  late int propriaA;
  Propria() {
    propriaA = propriaA + 1;
  }
}

// Plain fields read before the write: allowed when nothing overrides them
// and they are not `late`; a subclass getter over the read field, a `late`
// field whose initializer reads, and a field that holds `this` are not.
class Leitura {
  final int base;
  int extra = 2;
  late final int leituraA;
  Leitura(this.base) {
    extra = base + extra;
    leituraA = base * extra;
  }
}

class Virtual {
  int v0 = 1;
  late final int virtualA;
  Virtual() {
    virtualA = v0;
  }
}

class SubVirtual extends Virtual {
  @override
  int get v0 => virtualA;
}

class Inicializa {
  late int ini = _le();
  late final int inicializaA;
  Inicializa() {
    final x = ini;
    inicializaA = x;
  }
  int _le() => inicializaA;
}

class Guarda {
  Object? proprio;
  late final int guardaA;
  Guarda() {
    proprio = this;
    lePelaGuarda(this);
    guardaA = 1;
  }
}

void lePelaGuarda(Guarda g) {
  final s = g.proprio;
  if (s is Guarda) print('guarda: ${erro(() => s.guardaA)}');
}

// Control flow before the write: a `return` skips it; a loop that ends
// still reaches it; a write inside `try`/`finally` or a nested block is not
// at the top level.
class Retorno {
  late final int retornoA;
  Retorno(bool c) {
    if (c) return;
    retornoA = 1;
  }
}

class Laco {
  late final int lacoA;
  Laco(int n) {
    var s = 0;
    for (var i = 0; i < n; i++) {
      if (i == 5) break;
      s += i;
    }
    lacoA = s;
  }
}

class Tentativa {
  late final int tentativaA;
  late final int blocoA;
  Tentativa(bool falha) {
    try {
      if (falha) throw StateError('t');
      tentativaA = 1;
    } catch (_) {
    } finally {
      {
        blocoA = 2;
      }
    }
  }
}

// Compound writes read before writing.
class Composta {
  late int compostaA;
  late int compostaB;
  Composta(bool primeiro) {
    if (primeiro) {
      compostaA ??= 1;
    } else {
      compostaA += 1;
    }
    compostaB = 3;
  }
}

class CompostaDepois {
  late int compostaDepoisA;
  CompostaDepois() {
    compostaDepoisA += 1;
    compostaDepoisA = 2;
  }
}

// The same public name written by another class.
class Nome1 {
  late final int valor;
  Nome1() {
    valor = 1;
  }
}

class Nome2 {
  int valor = 0;
  void f() => valor = 3;
}

void main() {
  final s = Simples(1);
  print(s.le());
  s.muda();
  print(s.le());
  print(SubSimples().le());
  final s0 = Sub0(2);
  print('${s0.k} ${s0.n} ${s0.sub0A}');
  final l = Lista(4, 5);
  final l2 = Lista.dois();
  print('${l.listaA} ${l.listaB} ${l2.listaA} ${l2.listaB}');
  print('${Generico<int?>(null).genericoV} ${Generico<String>('g').genericoV}');

  MetodoAntes();
  print('ramo: ${Ramo(true).ramoA} ${erro(() => Ramo(false).ramoA)}');
  final d = Dupla();
  print('dupla: ${erro(() {
    d.outra();
    return d.duplaA;
  })} ${d.duplaA}');
  print('dupla no construtor: ${erro(() => DuplaNoConstrutor().duplaNoConstrutorA)}');
  print('fecho: ${Fecho().fechoA}');
  print('sub: ${SubLe().subLeA}');
  print('registrada: ${SubRegistrada().subRegistradaA}');
  print('excecao: ${erro(() => Excecao(true))}');
  final g = guardado;
  if (g is Excecao) print('guardado: ${erro(() => g.excecaoA)}');
  print('excecao sem falha: ${Excecao(false).excecaoA}');
  print('excecao depois: ${erro(() => ExcecaoDepois())}');
  final g2 = guardado;
  if (g2 is ExcecaoDepois) print('guardado depois: ${g2.excecaoDepoisA}');
  print('sem escrita: ${SemEscrita().semEscritaA} ${erro(() => SemEscrita.vazio().semEscritaA)}');
  print('propria: ${erro(() => Propria().propriaA)}');
  final le = Leitura(3);
  print('leitura: ${le.extra} ${le.leituraA}');
  print('virtual: ${Virtual().virtualA} ${erro(() => SubVirtual().virtualA)}');
  print('inicializa: ${erro(() => Inicializa().inicializaA)}');
  print('guarda: ${Guarda().guardaA}');
  print('retorno: ${Retorno(false).retornoA} ${erro(() => Retorno(true).retornoA)}');
  print('laco: ${Laco(10).lacoA}');
  final t = Tentativa(true);
  print('tentativa: ${erro(() => t.tentativaA)} ${t.blocoA} ${Tentativa(false).tentativaA}');
  print('composta: ${erro(() => Composta(true).compostaA)} ${erro(() => Composta(false).compostaA)}');
  print('composta depois: ${erro(() => CompostaDepois().compostaDepoisA)}');
  final n2 = Nome2()..f();
  print('nomes: ${Nome1().valor} ${n2.valor}');
}
