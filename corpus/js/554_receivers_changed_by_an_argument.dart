// The receiver of a call, of a write or of an index is read before the arguments, and so is each argument before the next.
int gcount = 0;

class O {
  final int id;
  int a = 0, b = 0;
  int _n = 0;
  O? next;
  int Function(Object?, Object?)? nf;
  List<int> l = [1, 2, 3];
  late int lz = id * 100;
  late final int lf;
  late int lu;
  O(this.id);
  set s(int v) {
    a = v;
    b = v;
  }

  set t(int v) => a = v;
  set u(int v) {
    if (v > 0) a = v;
    b = a + v;
  }

  int get g => a + id;
  int get h => a > 0 ? a : b;
  int get eff {
    gcount++;
    onEff?.call();
    return 0;
  }

  void nop() {}
  void nop1(int x) {}
  int sum(int x) => a + x + id;
  int twice(int x) => x + x + id;
  int swap(int x, int y) => y * 10 + x + id;
  void setAll(int x) {
    a = x;
    b = x;
  }

  O self(int x) {
    a = x;
    return this;
  }

  void Function()? onEff;
  late int Function(int, int) cb = (x, y) => id * 1000 + x * 10 + y;
  int Function(int, int) get gcb {
    print('gcb$id');
    return cb;
  }

  dynamic dcb;
  Function fcb = (x, y) => 'f$x$y';
  int operator [](int i) => id * 10 + i;
  void operator []=(int i, int v) {
    print('[$id $i]=$v');
    a = v;
  }

  int operator +(int o) => id + o;
  bool operator <(int o) => id < o;
  int operator ~() => id;
  int _p(int x) => _n = x + id;
  String toString() => 'O$id($a,$b)';
}

@pragma('vm:prefer-inline')
@pragma('dart2js:prefer-inline')
int inl(int x, int y) => y * 10 + x + x;
@pragma('dart2js:prefer-inline')
int inl2(int x, int y) {
  return x - y;
}

void main() {
  O p = O(1), q = O(2), r = p;
  void back() {
    r = p;
  }

  O sw() {
    r = q;
    return q;
  }

  int iv() {
    r = q;
    return 3;
  }

  void st(String n) {
    print('$n $p $q ${identical(r, p)}');
    r = p;
    p.a = p.b = q.a = q.b = 0;
  }

  r.s = iv();
  st('s');
  r.t = iv();
  st('t');
  r.u = iv();
  st('u');
  r.a = iv();
  st('a');
  r.a += iv();
  st('a+=');
  r.s = (r = q).a + 5;
  st('s=');
  r.a = r.b = iv();
  st('ab');
  r.setAll(iv());
  st('setAll');
  print(r.sum(iv()));
  st('sum');
  print(r.twice(iv()));
  st('twice');
  print(r.swap(iv(), r.id));
  st('swap');
  print(r.swap(r.id, iv()));
  st('swap2');
  r.nop1(iv());
  st('nop1');
  print(r.self(iv()));
  st('self');
  print(r._p(iv()));
  st('_p');
  print(r[iv()]);
  st('[]');
  r[iv()] = 4;
  st('[]=');
  r[r.id] = iv();
  st('[]=2');
  r[iv()] += r.id;
  st('[]+=');
  print(r + iv());
  st('+');
  print(r < iv());
  st('<');
  print(r.g + iv() + r.g);
  st('g');
  print(r.h + iv() + r.h);
  st('h');
  print(r.cb(iv(), 5));
  st('cb');
  print(r.gcb(iv(), 5));
  st('gcb');
  r.nf = (a, b) => 7;
  print(r.nf!(iv(), 5));
  st('nf');
  int x = 1;
  int ch() {
    x = 2;
    return 20;
  }

  r.dcb = (a, b) => '$a $b';
  print(r.cb(x, ch()));
  x = 1;
  print(r.gcb(x, ch()));
  x = 1;
  print(r.dcb(x, ch()));
  x = 1;
  print(r.fcb(x, ch()));
  x = 1;
  print((r.cb)(x, ch()));
  x = 1;
  print(r.cb.call(x, ch()));
  x = 1;
  print(r.fcb(x, iv()));
  st('fcb');
  print(inl(x, ch()));
  x = 1;
  print(inl(ch(), x));
  x = 1;
  print(inl2(x, ch()));
  x = 1;
  print(inl2(x, x = 9));
  x = 1;
  print(r.swap(x, ch()));
  x = 1;
  print(r.twice(x) + ch() + r.twice(x));
  x = 1;
  O? n = p;
  O? m() {
    n = null;
    return null;
  }

  int nn() {
    n = null;
    return 4;
  }

  n?.a = nn();
  print('$p $n');
  n = p;
  print(n?.sum(nn()));
  n = p;
  n?.s = nn();
  print('$p $n');
  n = p;
  print(n?.swap(1, nn()));
  n = p;
  n?.a += nn();
  print('$p $n');
  n = p;
  n?.next ??= m();
  print('$p $n');
  n = p;
  n
    ?..a = nn()
    ..b = 8;
  print('$p $n');
  p.a = 0;
  p.onEff = () {
    r = q;
    x = 50;
  };
  r.l = [1, 2, 3];
  q.l = [7, 8, 9];
  var l = p.l;
  p.onEff = () {
    l = q.l;
    x = 50;
  };
  l[p.eff] = 5;
  print('$l ${p.l}');
  l = p.l;
  print(l[p.eff] + l[0]);
  l = p.l;
  print(l[0] + l[p.eff]);
  l = p.l;
  l[0] = p.eff;
  print('$l ${p.l}');
  l = p.l;
  l[p.eff] += 5;
  print('$l ${p.l}');
  l = p.l;
  x = 1;
  print(x + p.eff);
  x = 1;
  print([x, p.eff, x]);
  x = 1;
  print(inl(x, p.eff));
  x = 1;
  print(r.swap(x, p.eff));
  x = 1;
  print(r.cb(x, p.eff));
  x = 1;
  print(x == p.eff + 1);
  x = 1;
  print(x << p.eff);
  x = 1;
  print(x % (p.eff + 7));
  x = 1;
  print(x ~/ (p.eff + 1));
  x = 1;
  print(x.remainder(p.eff + 7));
  x = 1;
  gcount = 0;
  const cl = [1, 2];
  try {
    cl[p.eff] = p.eff;
  } on UnsupportedError {
    print('immutable $gcount');
  }
  x = 1;
  l = [1, 2, 3];
  l = p.l;
  l.length = l.length - 1 + p.eff;
  print('$l ${p.l}');
  l = p.l;
  l.add(p.eff);
  print('$l ${p.l}');
  l = p.l;
  l
    ..add(x)
    ..add(p.eff)
    ..add(1);
  print('$l ${p.l}');
  l = p.l;
  l.first = p.eff;
  print('$l ${p.l}');
  r = p;
  r.lf = iv();
  print(p.lf);
  r = p;
  r.lu = iv();
  print(p.lu);
  r = p;
  print(r.lz + iv() + r.lz);
  r = p;
  print(r.lz = iv());
  print('${p.lz} ${q.lz}');
  String s = 'abc';
  int sc() {
    s = 'xyz';
    return 1;
  }

  print(s[sc()]);
  s = 'abc';
  print(s.substring(sc()));
  s = 'abc';
  print(s.codeUnitAt(sc()));
  s = 'abc';
  print(s.startsWith(s = 'a'));
  s = 'abc';
  print(s * (sc() + 1));
  s = 'abc';
  print(s.indexOf(s = 'c'));
  s = 'abc';
  print(s == (s = 'abd'));
  s = 'abc';
  print(s.compareTo(s = 'abd'));
  s = 'abc';
  print(s.padLeft(sc() + 4));
  s = 'a';
  print(s + (s = 'b') + s);
  bool bb = true;
  bool bc() {
    bb = false;
    return true;
  }

  print([bb, bc(), bb]);
  bb = true;
  print(bb && bc() && bb);
  bb = true;
  print(bb == bc());
  bb = true;
  print(bb != bc());
  Object ob = 1;
  int oc() {
    ob = 'z';
    return 1;
  }

  print(ob == oc());
  ob = 1;
  print(identical(ob, oc()));
  ob = 1;
  print([ob is int, oc(), ob is int]);
  ob = 1;
  print((ob as int) + oc());
  ob = 1;
  print(ob.toString() + oc().toString() + ob.toString());
  ob = 1;
  print(Object.hash(ob, oc()) == Object.hash(1, 1));
  Map<int, String> mp = {1: 'a'};
  int mc() {
    mp = {1: 'z'};
    return 1;
  }

  print(mp[mc()]);
  mp = {1: 'a'};
  var om = mp;
  mp[mc()] = 'k';
  print('$om $mp');
  mp = om;
  mp[1] = mp.length.toString() + mc().toString() + mp[1]!;
  print('$om $mp');
  mp = om;
  print(mp.putIfAbsent(mc() + 1, () => mp[1]!));
  print('$om $mp');
  int? ni = 1;
  int? nc() {
    ni = null;
    return 2;
  }

  print(ni == nc());
  ni = 1;
  print((ni ?? 0) + (nc() ?? 0) + (ni ?? 0));
  ni = null;
  int? ns() {
    ni = 5;
    return null;
  }

  print(ni ?? ns() ?? ni);
  double d = 2.25;
  int dc() {
    d = 3.25;
    return 2;
  }

  print(d * dc());
  d = 2.25;
  print(d / dc());
  d = 2.25;
  print(d % dc());
  d = 7.25;
  print(d ~/ dc());
  d = 2.25;
  print(-d + dc() * d);
  d = 2.7;
  print([d.toInt(), dc(), d.floor()]);
  d = 2.25;
  print(d.clamp(dc(), d));
  d = 2.25;
  print(d > dc() ? d : -d);
}
