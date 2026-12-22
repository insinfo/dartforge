// A list field written only with fresh literals through a forwarding setter
// (`set _xs(List<int>? v) => _d.xs = v;`) and read through a forwarding
// getter (`List<int>? get _xs => _d.xs;`) is a JS array in production:
// `length`, the index and `add` are native. The proof needs every write of
// the setter's name to be fresh, the setter to be the only declaration of
// its name, and the setter's parameter and the getter's type to be the
// field's. Each adversarial case breaks one condition, and must keep the
// Dart behaviour: `add` on a fixed list throws, and so does adding a `double`
// to a `List<int>` seen as a `List<num>`.

class Dados {
  List<int>? xs;
  List<int>? fixa;
  List<int>? estreita;
  List<int>? lida;
  List<int>? sobrescrita;
}

class Vista {
  final Dados _d = Dados();

  // Proven: every write of `_xs` is a fresh literal or null.
  List<int>? get _xs => _d.xs;
  set _xs(List<int>? v) => _d.xs = v;

  // A write of `_fixa` stores a fixed-length list.
  List<int>? get _fixa => _d.fixa;
  set _fixa(List<int>? v) => _d.fixa = v;

  // The getter's type is wider than the field's.
  List<num>? get _lidaLarga => _d.lida;
  set _lida(List<int>? v) => _d.lida = v;

  // Overridden by a subclass.
  List<int>? get _sobrescrita => _d.sobrescrita;
  set _sobrescrita(List<int>? v) => _d.sobrescrita = v;

  void adiciona(int v) => (_xs ??= []).add(v);

  int soma() {
    final xs = _xs;
    if (xs == null) return -1;
    var s = 0;
    for (var i = 0; i < xs.length; i++) {
      s += xs[i];
    }
    return s + xs!.length;
  }

  void limpa() => _xs = null;

  String fixa() {
    _fixa ??= [];
    _fixa!.add(1);
    _fixa = List<int>.filled(1, 0);
    try {
      _fixa!.add(2);
      return 'add ${_fixa!.length}';
    } on UnsupportedError {
      return 'UnsupportedError';
    }
  }

  String lida() {
    _lida = [];
    final l = _lidaLarga;
    try {
      l!.add(1.5);
      return 'add ${l.length}';
    } on TypeError {
      return 'TypeError';
    }
  }

  String sobrescrita() {
    _sobrescrita = [];
    final s = _sobrescrita;
    try {
      s!.add(1);
      return 'add ${s.length}';
    } on UnsupportedError {
      return 'UnsupportedError';
    }
  }
}

class SubVista extends Vista {
  @override
  List<int>? get _sobrescrita => const [9];
}

// The setter's parameter is narrower than the field's type: a literal
// written through it is a `List<int>` in a `List<num>` field.
class Estreita {
  List<num>? ns;
  List<num>? get _nsLido => ns;
  set _ns(List<int>? v) => ns = v;

  String testa() {
    _ns = [];
    final n = _nsLido;
    try {
      n!.add(1.5);
      return 'add ${n.length}';
    } on TypeError {
      return 'TypeError';
    }
  }
}

// Two declarations of the setter's name: the write through the interface
// has the interface's parameter type as context.
abstract interface class ComLista {
  set lista(List<num>? v);
}

class Implementa implements ComLista {
  List<num>? itens;
  List<num>? get lista => itens;
  @override
  set lista(covariant List<num>? v) => itens = v;
}

void main() {
  final v = Vista();
  print(v.soma());
  v.adiciona(1);
  v.adiciona(2);
  v.adiciona(3);
  print(v.soma());
  v.limpa();
  print(v.soma());
  v.adiciona(5);
  print(v.soma());

  print(v.fixa());
  print(v.lida());
  print(Vista().sobrescrita());
  print(SubVista().sobrescrita());
  print(Estreita().testa());

  final i = Implementa();
  ComLista c = i;
  c.lista = [];
  i.lista!.add(2.5);
  print('${i.lista}');
}
