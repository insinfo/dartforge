// The function that a getter, a field or a variable gives is read before the arguments, also when one of them waits.
T log<T>(String s, T v) {
  print(s);
  return v;
}

Future<T> al<T>(String s, T v) async {
  print(s);
  return v;
}

int Function(int) get cb {
  print('get');
  return (int x) => x;
}

int Function(int, {int a}) get cbn {
  print('getn');
  return (int x, {int a = 0}) => x + a;
}

int Function(int) fv = (x) => x;
int g = 1;
List<int> gl = [1, 2, 3];

class K {
  int f = 1;
  int Function(int) get c {
    print('K.c');
    return (x) => x + 100;
  }

  int Function(int) h = (x) => x;
  int m(int x) => x;
  int operator [](int i) {
    print('[]$i');
    return i;
  }

  void operator []=(int i, int v) {
    print('[]=$i $v');
  }

  int operator +(int x) => x;
  static int Function(int) get sc {
    print('sc');
    return (x) => x;
  }

  static int Function(int) sf = (x) => x;
  K call2(int x) => this;
  Future<int> self() async => c(await al('arg', 1));
  Future<int> selfH() async =>
      h(await al('arg', h = (x) => 55 as dynamic) is Function ? 1 : 2);
  int get gg {
    print('gg');
    return f;
  }

  set gg(int v) {
    print('gg= $v');
    f = v;
  }
}

class D extends K {
  Future<int> sup() async => super.c(await al('arg', 1));
}

K get kk {
  print('kk');
  return K();
}

extension X on K {
  int Function(int) get xc {
    print('xc');
    return (x) => x;
  }
}

Future<void> main() async {
  print(cb(await al('arg', 7)));
  print(cbn(await al('arg', 7), a: await al('a', 1)));
  print(fv(await al('arg', () {
    fv = (x) => 99;
    return 1;
  }())));
  print(K().c(await al('arg', 1)));
  print(kk.c(await al('arg', 1)));
  print(K.sc(await al('arg', 1)));
  print(K.sf(await al('arg', () {
    K.sf = (x) => 88;
    return 1;
  }())));
  print(await K().self());
  print(await D().sup());
  print(K().xc(await al('arg', 1)));
  final k = K();
  print(k.h(await al('arg', () {
    k.h = (x) => 77;
    return 1;
  }())));
  k.h = (x) => x;
  dynamic d = k;
  print(d.c(await al('arg', 1)));
  print(d.h(await al('arg', () {
    k.h = (x) => 66;
    return 1;
  }())));
  int Function(int) lf = (x) => x;
  print(lf(await al('arg', () {
    lf = (x) => 44;
    return 1;
  }())));
  print(lf.call(await al('arg', 2)));
  print(cb.call(await al('arg', 2)));
  var x = 1;
  Future<int> cx() async {
    x = 2;
    return 10;
  }

  print(x + await cx());
  x = 1;
  print([x, await cx(), x]);
  x = 1;
  print({x: await cx(), 5: x});
  x = 1;
  print((x, await cx(), x));
  x = 1;
  print('$x ${await cx()} $x');
  x = 1;
  x += await cx();
  print(x);
  x = 1;
  print(x == await cx());
  x = 1;
  print(x < await cx());
  x = 1;
  final e = [for (var i = 0; i < 2; i++) i + await al('i$i', x)];
  print(e);
  Future<int> cg() async {
    g = 2;
    return 10;
  }

  print(g + await cg());
  g = 1;
  g += await cg();
  print(g);
  g = 1;
  print([g, await cg()]);
  g = 1;
  print(Function.apply((a, b) => '$a $b', [g, await cg()]));
  final k2 = K();
  Future<int> cf() async {
    k2.f = 5;
    return 10;
  }

  print(k2.f + await cf());
  k2.f = 1;
  k2.f += await cf();
  print(k2.f);
  print(k2.gg + await cf());
  k2.gg += await cf();
  k2.gg = await al('v', 3);
  kk.gg = await al('v', 3);
  kk.gg += await al('v', 3);
  k2[await al('i', 1)] = await al('v', 2);
  k2[await al('i', 1)] += await al('v', 2);
  kk[1] = await al('v', 2);
  kk[1] += await al('v', 2);
  print(k2[1] + await al('v', 2));
  var l = [1, 2, 3], l0 = l;
  Future<int> cl() async {
    l = [7, 8, 9];
    return 1;
  }

  l[0] = await cl();
  print('$l $l0');
  l = [1, 2, 3];
  l0 = l;
  l[0] += await cl();
  print('$l $l0');
  l = [1, 2, 3];
  print(l[await cl()]);
  l = [1, 2, 3];
  l0 = l;
  l
    ..add(await cl())
    ..add(5);
  print('$l $l0');
  var i = 0;
  Future<int> ci() async {
    i = 2;
    return 50;
  }

  l = [1, 2, 3];
  l[i] = await ci();
  print(l);
  i = 0;
  l[i] += await ci();
  print(l);
  i = 0;
  l[i++] = await ci();
  print(l);
  gl[0] = await al('v', () {
    gl = [4, 5, 6];
    return 1;
  }());
  print(gl);
  var kv = K(), kv0 = kv;
  Future<int> ck() async {
    kv = K();
    return 9;
  }

  kv.f = await ck();
  print('${kv.f} ${kv0.f}');
  kv = kv0;
  kv.f += await ck();
  print('${kv.f} ${kv0.f}');
  print(kv.m(await ck()));
  K? nk = K();
  print(nk?.c(await al('arg', 1)));
  nk = null;
  print(nk?.c(await al('never', 1)));
  bool b = true;
  Future<bool> bb() async {
    b = false;
    return true;
  }

  print(b & await bb());
  b = true;
  print(b && await bb() && !b);
  b = true;
  print(b ? await bb() : b);
  String s = 'a';
  Future<String> cs() async {
    s = 'z';
    return 'b';
  }

  print(s + await cs());
  s = 'a';
  s += await cs();
  print(s);
  int? nn;
  nn ??= await al('nn', 3);
  print(nn);
  print(nn ?? await al('no', 4));
  print(await al('p', 1) + await al('q', 2));
  print(List.generate(x = 1, (q) => q));
  final r = K()
    ..f = await al('f', 4)
    ..gg = await al('g', 5);
  print(r.f);
  print(Function.apply(cb, [await al('arg', 1)]));
  print(switch ((x, await cx(), x)) { (final p, _, final q) => '$p $q' });
  print(K().call2(await al('a', 1)).m(await al('b', 2)));
  print([
    ...[x],
    ...await al('sp', [1]),
    x
  ]);
  print(max3(x, await cx(), x));
  x = 1;
  print({x, await cx(), x});
  print(await (await al('ff', () async => 3))());
  assert(await al('as', true), 'm');
  try {
    throw await al('th', 'E');
  } catch (e) {
    print(e);
  }
  print(x is int && (await cx()) is int);
  for (final z in await al('it', [1])) {
    print(z);
  }
  print(kk.m(await al('arg', 1)));
  print(new Pt(x, await cx(), z: x));
}

String max3(a, b, c) => '$a $b $c';

class Pt {
  final a, b, z;
  Pt(this.a, this.b, {this.z});
  toString() => '$a $b $z';
}
