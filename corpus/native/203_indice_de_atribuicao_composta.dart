// O índice `dynamic` de `a[i] op= v`: convertido ao tipo que `[]` pede e ao que
// `[]=` pede. Quando ninguém lê o valor da atribuição, a conversão de `[]=` vem
// antes da leitura (ou, em `??=`, antes do valor); quando alguém lê, vem depois
// do valor. Receptores genéricos, `this`, mixins e aninhamentos; o corpus/js/428
// tem as outras formas.
final log = <String>[];

class G<R, W> {
  int? value;
  G(this.value);
  int? operator [](R i) {
    log.add('read $i');
    return value;
  }

  void operator []=(W i, int? v) => log.add('write $i $v');

  void own(dynamic d) {
    this[d] ??= rhs();
  }

  int? ownValue(dynamic d) => this[d] ??= rhs();
}

class H<K extends num> extends G<Object?, K> {
  H(super.value);
  void sup(dynamic d) {
    super[d] ??= rhs();
  }

  int? supValue(dynamic d) => super[d] ??= rhs();
}

mixin M on G<num, int> {
  void mixed(dynamic d) {
    super[d] ??= rhs();
    this[d] ??= rhs();
  }
}

class A extends G<num, int> with M {
  A(super.value);
}

class I {
  final items = <int>[10, 20, 30];
  int operator [](covariant num i) {
    log.add('read $i');
    return items[i.toInt()];
  }

  void operator []=(covariant int i, covariant int v) {
    log.add('write $i $v');
    items[i] = v;
  }
}

int rhs() {
  log.add('rhs');
  return 5;
}

void t(String n, void Function() f) {
  log.clear();
  try {
    f();
  } on TypeError catch (e) {
    log.add('$e');
  }
  print('$n: ${log.join(', ')}');
}

void use(Object? o) => log.add('value $o');

Future<int> later() async {
  log.add('later');
  return 7;
}

Future<void> suspended(dynamic d) async {
  final i = I();
  log.clear();
  try {
    i[d] += await later();
  } on TypeError {
    log.add('TypeError');
  }
  print('await effect $d: ${log.join(', ')}');
  log.clear();
  try {
    use(i[d] += await later());
  } on TypeError {
    log.add('TypeError');
  }
  print('await value $d: ${log.join(', ')}');
}

Future<void> main() async {
  for (final dynamic d in <dynamic>[1, 1.5, 'x', null]) {
    for (final int? value in [null, 3]) {
      t('generic $d $value', () {
        G<num, int>(value)[d] ??= rhs();
      });
      t('generic value $d $value', () {
        use(G<num, int>(value)[d] ??= rhs());
      });
      t('nullable $d $value', () {
        G<int?, num?>(value)[d] ??= rhs();
      });
      t('covariant receiver $d $value', () {
        final G<num, num> g = G<num, int>(value);
        g[d] ??= rhs();
      });
      t('this $d $value', () => G<num, int>(value).own(d));
      t('this value $d $value', () => use(G<num, int>(value).ownValue(d)));
      t('super $d $value', () => H<int>(value).sup(d));
      t('super value $d $value', () => use(H<int>(value).supValue(d)));
      t('mixin $d $value', () => A(value).mixed(d));
      t('nested $d $value', () {
        final a = G<num, int>(value), b = G<num, int>(value);
        a[1] ??= b[d] ??= rhs();
      });
      t('nested index $d $value', () {
        final a = G<num, int>(value), b = G<num, int>(value);
        a[(b[d] ??= rhs()) as dynamic] ??= rhs();
      });
    }
    t('parentheses $d', () {
      (I()[d] += rhs());
    });
    t('arrow $d', () => I()[d] += rhs());
    t('prefix $d', () {
      ++I()[d];
    });
    t('postfix value $d', () => use(I()[d]--));
    t('cascade $d', () {
      I()
        ..[d] += rhs()
        ..[0] = 1;
    });
    t('loop $d', () {
      final i = I();
      for (i[d] += 1; i.items[1] < 23; i[d]++) {}
    });
    t('null aware cascade $d', () {
      I? i = DateTime.now().year > 0 ? I() : null;
      i?..[d] += rhs();
    });
    t('conditional $d', () {
      d == 1 ? I()[d]++ : I()[d]--;
    });
    t('typed $d', () {
      if (d is num) I()[d as dynamic] += rhs();
    });
    await suspended(d);
  }
}
