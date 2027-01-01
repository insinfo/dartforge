// The position of the conversion of a `dynamic` value to the type of its context.
void t(String name, void Function() f) {
  try {
    f();
  } catch (e, s) {
    final frames = [
      for (final line in '$s'.split('\n'))
        if (RegExp(r'^#\d+ +(.*) \(.*main\.dart:(.*)\)$').firstMatch(line)
            case final m?)
          '${m[1]} ${m[2]}',
    ];
    print('$name: $e ${frames.take(1).join(' | ')}');
  }
}

class M {
  const M();
  dynamic operator -() => this;
  dynamic operator ~() => this;
  dynamic get foo => this;
  dynamic bar(int x) => this;
  dynamic operator [](int i) => this;
}

class M2 extends M {
  const M2();
  dynamic operator +(Object x) => this;
  dynamic operator -(Object x) => this;
}

dynamic d0 = const M2();
bool c = DateTime.now().year > 1;
dynamic n;
int ti0 = 0;
List<int> il = [1];
dynamic fd() => d0;
T fg<T>(T x) => x;
int ti(int x) => x;
int tn({int a = 0}) => a;

class I {
  I(int x);
}

class W {
  final dynamic w;
  W() : w = d0;
  const W.c() : w = const M2();
}

extension E on C {
  dynamic get ex => d0;
  dynamic exm() => d0;
}

class C {
  static dynamic st = d0;
  static int si = 0;
  static dynamic sm() => d0;
  dynamic f = d0;
  int i = 0;
  int? get ni => null;
  set ni(int? x) {}
  dynamic dd = d0;
  dynamic get g => d0;
  dynamic m() => d0;
  dynamic call() => d0;
  int ti(int x) => x;
  dynamic Function() get fn => () => d0;
  dynamic operator [](int i) => d0;
  void operator []=(int i, dynamic x) {}
  C? get me => this;
  void run() {
    dynamic d = d0;
    final o = this;
    C? q = this;
    final l = fd;
    final r = (d, n: d);
    t('var d', () {
      dynamic x;
      int v = d;
    });
    t('arg d', () {
      dynamic x;
      ti(d);
    });
    t('ret d', () {
      dynamic x;
      int h() {
        return d;
      }

      h();
    });
    t('var (d)', () {
      dynamic x;
      int v = (d);
    });
    t('arg (d)', () {
      dynamic x;
      ti((d));
    });
    t('ret (d)', () {
      dynamic x;
      int h() {
        return (d);
      }

      h();
    });
    t('var ((d))', () {
      dynamic x;
      int v = ((d));
    });
    t('arg ((d))', () {
      dynamic x;
      ti(((d)));
    });
    t('ret ((d))', () {
      dynamic x;
      int h() {
        return ((d));
      }

      h();
    });
    t('var o.f', () {
      dynamic x;
      int v = o.f;
    });
    t('arg o.f', () {
      dynamic x;
      ti(o.f);
    });
    t('ret o.f', () {
      dynamic x;
      int h() {
        return o.f;
      }

      h();
    });
    t('var o.g', () {
      dynamic x;
      int v = o.g;
    });
    t('arg o.g', () {
      dynamic x;
      ti(o.g);
    });
    t('ret o.g', () {
      dynamic x;
      int h() {
        return o.g;
      }

      h();
    });
    t('var o.m()', () {
      dynamic x;
      int v = o.m();
    });
    t('arg o.m()', () {
      dynamic x;
      ti(o.m());
    });
    t('ret o.m()', () {
      dynamic x;
      int h() {
        return o.m();
      }

      h();
    });
    t('var fd()', () {
      dynamic x;
      int v = fd();
    });
    t('arg fd()', () {
      dynamic x;
      ti(fd());
    });
    t('ret fd()', () {
      dynamic x;
      int h() {
        return fd();
      }

      h();
    });
    t('var fg<dynamic>(d)', () {
      dynamic x;
      int v = fg<dynamic>(d);
    });
    t('arg fg<dynamic>(d)', () {
      dynamic x;
      ti(fg<dynamic>(d));
    });
    t('ret fg<dynamic>(d)', () {
      dynamic x;
      int h() {
        return fg<dynamic>(d);
      }

      h();
    });
    t('var o[0]', () {
      dynamic x;
      int v = o[0];
    });
    t('arg o[0]', () {
      dynamic x;
      ti(o[0]);
    });
    t('ret o[0]', () {
      dynamic x;
      int h() {
        return o[0];
      }

      h();
    });
    t('var c ? d : d', () {
      dynamic x;
      int v = c ? d : d;
    });
    t('arg c ? d : d', () {
      dynamic x;
      ti(c ? d : d);
    });
    t('ret c ? d : d', () {
      dynamic x;
      int h() {
        return c ? d : d;
      }

      h();
    });
    t('var n ?? d', () {
      dynamic x;
      int v = n ?? d;
    });
    t('arg n ?? d', () {
      dynamic x;
      ti(n ?? d);
    });
    t('ret n ?? d', () {
      dynamic x;
      int h() {
        return n ?? d;
      }

      h();
    });
    t('var d!', () {
      dynamic x;
      int v = d!;
    });
    t('arg d!', () {
      dynamic x;
      ti(d!);
    });
    t('ret d!', () {
      dynamic x;
      int h() {
        return d!;
      }

      h();
    });
    t('var (x = d)', () {
      dynamic x;
      int v = (x = d);
    });
    t('arg (x = d)', () {
      dynamic x;
      ti((x = d));
    });
    t('ret (x = d)', () {
      dynamic x;
      int h() {
        return (x = d);
      }

      h();
    });
    t('var x ??= d', () {
      dynamic x;
      int v = x ??= d;
    });
    t('arg x ??= d', () {
      dynamic x;
      ti(x ??= d);
    });
    t('ret x ??= d', () {
      dynamic x;
      int h() {
        return x ??= d;
      }

      h();
    });
    t('var d + d', () {
      dynamic x;
      int v = d + d;
    });
    t('arg d + d', () {
      dynamic x;
      ti(d + d);
    });
    t('ret d + d', () {
      dynamic x;
      int h() {
        return d + d;
      }

      h();
    });
    t('var -d', () {
      dynamic x;
      int v = -d;
    });
    t('arg -d', () {
      dynamic x;
      ti(-d);
    });
    t('ret -d', () {
      dynamic x;
      int h() {
        return -d;
      }

      h();
    });
    t('var ~d', () {
      dynamic x;
      int v = ~d;
    });
    t('arg ~d', () {
      dynamic x;
      ti(~d);
    });
    t('ret ~d', () {
      dynamic x;
      int h() {
        return ~d;
      }

      h();
    });
    t('var d++', () {
      dynamic x;
      int v = d++;
    });
    t('arg d++', () {
      dynamic x;
      ti(d++);
    });
    t('ret d++', () {
      dynamic x;
      int h() {
        return d++;
      }

      h();
    });
    t('var ++d', () {
      dynamic x;
      int v = ++d;
    });
    t('arg ++d', () {
      dynamic x;
      ti(++d);
    });
    t('ret ++d', () {
      dynamic x;
      int h() {
        return ++d;
      }

      h();
    });
    t('var (o as dynamic)', () {
      dynamic x;
      int v = (o as dynamic);
    });
    t('arg (o as dynamic)', () {
      dynamic x;
      ti((o as dynamic));
    });
    t('ret (o as dynamic)', () {
      dynamic x;
      int h() {
        return (o as dynamic);
      }

      h();
    });
    t('var q?.f', () {
      dynamic x;
      int v = q?.f;
    });
    t('arg q?.f', () {
      dynamic x;
      ti(q?.f);
    });
    t('ret q?.f', () {
      dynamic x;
      int h() {
        return q?.f;
      }

      h();
    });
    t('var q?.m()', () {
      dynamic x;
      int v = q?.m();
    });
    t('arg q?.m()', () {
      dynamic x;
      ti(q?.m());
    });
    t('ret q?.m()', () {
      dynamic x;
      int h() {
        return q?.m();
      }

      h();
    });
    t('var l()', () {
      dynamic x;
      int v = l();
    });
    t('arg l()', () {
      dynamic x;
      ti(l());
    });
    t('ret l()', () {
      dynamic x;
      int h() {
        return l();
      }

      h();
    });
    t('var l.call()', () {
      dynamic x;
      int v = l.call();
    });
    t('arg l.call()', () {
      dynamic x;
      ti(l.call());
    });
    t('ret l.call()', () {
      dynamic x;
      int h() {
        return l.call();
      }

      h();
    });
    t('var o()', () {
      dynamic x;
      int v = o();
    });
    t('arg o()', () {
      dynamic x;
      ti(o());
    });
    t('ret o()', () {
      dynamic x;
      int h() {
        return o();
      }

      h();
    });
    t('var o.fn()', () {
      dynamic x;
      int v = o.fn();
    });
    t('arg o.fn()', () {
      dynamic x;
      ti(o.fn());
    });
    t('ret o.fn()', () {
      dynamic x;
      int h() {
        return o.fn();
      }

      h();
    });
    t('var switch (1) { _ => d }', () {
      dynamic x;
      int v = switch (1) { _ => d };
    });
    t('arg switch (1) { _ => d }', () {
      dynamic x;
      ti(switch (1) { _ => d });
    });
    t('ret switch (1) { _ => d }', () {
      dynamic x;
      int h() {
        return switch (1) { _ => d };
      }

      h();
    });
    t('var super.toString() as dynamic', () {
      dynamic x;
      int v = super.toString() as dynamic;
    });
    t('arg super.toString() as dynamic', () {
      dynamic x;
      ti(super.toString() as dynamic);
    });
    t('ret super.toString() as dynamic', () {
      dynamic x;
      int h() {
        return super.toString() as dynamic;
      }

      h();
    });
    t('var this.dd', () {
      dynamic x;
      int v = this.dd;
    });
    t('arg this.dd', () {
      dynamic x;
      ti(this.dd);
    });
    t('ret this.dd', () {
      dynamic x;
      int h() {
        return this.dd;
      }

      h();
    });
    t('var dd', () {
      dynamic x;
      int v = dd;
    });
    t('arg dd', () {
      dynamic x;
      ti(dd);
    });
    t('ret dd', () {
      dynamic x;
      int h() {
        return dd;
      }

      h();
    });
    t('var st', () {
      dynamic x;
      int v = st;
    });
    t('arg st', () {
      dynamic x;
      ti(st);
    });
    t('ret st', () {
      dynamic x;
      int h() {
        return st;
      }

      h();
    });
    t('var C.st', () {
      dynamic x;
      int v = C.st;
    });
    t('arg C.st', () {
      dynamic x;
      ti(C.st);
    });
    t('ret C.st', () {
      dynamic x;
      int h() {
        return C.st;
      }

      h();
    });
    t('var C.sm()', () {
      dynamic x;
      int v = C.sm();
    });
    t('arg C.sm()', () {
      dynamic x;
      ti(C.sm());
    });
    t('ret C.sm()', () {
      dynamic x;
      int h() {
        return C.sm();
      }

      h();
    });
    t('var r.\$1', () {
      dynamic x;
      int v = r.$1;
    });
    t('arg r.\$1', () {
      dynamic x;
      ti(r.$1);
    });
    t('ret r.\$1', () {
      dynamic x;
      int h() {
        return r.$1;
      }

      h();
    });
    t('var r.n', () {
      dynamic x;
      int v = r.n;
    });
    t('arg r.n', () {
      dynamic x;
      ti(r.n);
    });
    t('ret r.n', () {
      dynamic x;
      int h() {
        return r.n;
      }

      h();
    });
    t('var d.foo', () {
      dynamic x;
      int v = d.foo;
    });
    t('arg d.foo', () {
      dynamic x;
      ti(d.foo);
    });
    t('ret d.foo', () {
      dynamic x;
      int h() {
        return d.foo;
      }

      h();
    });
    t('var d.bar(1)', () {
      dynamic x;
      int v = d.bar(1);
    });
    t('arg d.bar(1)', () {
      dynamic x;
      ti(d.bar(1));
    });
    t('ret d.bar(1)', () {
      dynamic x;
      int h() {
        return d.bar(1);
      }

      h();
    });
    t('var d[1]', () {
      dynamic x;
      int v = d[1];
    });
    t('arg d[1]', () {
      dynamic x;
      ti(d[1]);
    });
    t('ret d[1]', () {
      dynamic x;
      int h() {
        return d[1];
      }

      h();
    });
    t('var o.me!.f', () {
      dynamic x;
      int v = o.me!.f;
    });
    t('arg o.me!.f', () {
      dynamic x;
      ti(o.me!.f);
    });
    t('ret o.me!.f', () {
      dynamic x;
      int h() {
        return o.me!.f;
      }

      h();
    });
    t('var "a" as dynamic', () {
      dynamic x;
      int v = "a" as dynamic;
    });
    t('arg "a" as dynamic', () {
      dynamic x;
      ti("a" as dynamic);
    });
    t('ret "a" as dynamic', () {
      dynamic x;
      int h() {
        return "a" as dynamic;
      }

      h();
    });
    t('var E(o).ex', () {
      dynamic x;
      int v = E(o).ex;
    });
    t('arg E(o).ex', () {
      dynamic x;
      ti(E(o).ex);
    });
    t('ret E(o).ex', () {
      dynamic x;
      int h() {
        return E(o).ex;
      }

      h();
    });
    t('var o.ex', () {
      dynamic x;
      int v = o.ex;
    });
    t('arg o.ex', () {
      dynamic x;
      ti(o.ex);
    });
    t('ret o.ex', () {
      dynamic x;
      int h() {
        return o.ex;
      }

      h();
    });
    t('var o.exm()', () {
      dynamic x;
      int v = o.exm();
    });
    t('arg o.exm()', () {
      dynamic x;
      ti(o.exm());
    });
    t('ret o.exm()', () {
      dynamic x;
      int h() {
        return o.exm();
      }

      h();
    });
    t('var new W().w', () {
      dynamic x;
      int v = new W().w;
    });
    t('arg new W().w', () {
      dynamic x;
      ti(new W().w);
    });
    t('ret new W().w', () {
      dynamic x;
      int h() {
        return new W().w;
      }

      h();
    });
    t('var W().w', () {
      dynamic x;
      int v = W().w;
    });
    t('arg W().w', () {
      dynamic x;
      ti(W().w);
    });
    t('ret W().w', () {
      dynamic x;
      int h() {
        return W().w;
      }

      h();
    });
    t('var [d].first', () {
      dynamic x;
      int v = [d].first;
    });
    t('arg [d].first', () {
      dynamic x;
      ti([d].first);
    });
    t('ret [d].first', () {
      dynamic x;
      int h() {
        return [d].first;
      }

      h();
    });
    t('var [d][0]', () {
      dynamic x;
      int v = [d][0];
    });
    t('arg [d][0]', () {
      dynamic x;
      ti([d][0]);
    });
    t('ret [d][0]', () {
      dynamic x;
      int h() {
        return [d][0];
      }

      h();
    });
    t('var const W.c().w', () {
      dynamic x;
      int v = const W.c().w;
    });
    t('arg const W.c().w', () {
      dynamic x;
      ti(const W.c().w);
    });
    t('ret const W.c().w', () {
      dynamic x;
      int h() {
        return const W.c().w;
      }

      h();
    });
    t('var o.f = d', () {
      dynamic x;
      int v = o.f = d;
    });
    t('arg o.f = d', () {
      dynamic x;
      ti(o.f = d);
    });
    t('ret o.f = d', () {
      dynamic x;
      int h() {
        return o.f = d;
      }

      h();
    });
    t('var o[1] = d', () {
      dynamic x;
      int v = o[1] = d;
    });
    t('arg o[1] = d', () {
      dynamic x;
      ti(o[1] = d);
    });
    t('ret o[1] = d', () {
      dynamic x;
      int h() {
        return o[1] = d;
      }

      h();
    });
    t('var d == d ? d : d', () {
      dynamic x;
      int v = d == d ? d : d;
    });
    t('arg d == d ? d : d', () {
      dynamic x;
      ti(d == d ? d : d);
    });
    t('ret d == d ? d : d', () {
      dynamic x;
      int h() {
        return d == d ? d : d;
      }

      h();
    });
    t('var n?.f ?? d', () {
      dynamic x;
      int v = n?.f ?? d;
    });
    t('arg n?.f ?? d', () {
      dynamic x;
      ti(n?.f ?? d);
    });
    t('ret n?.f ?? d', () {
      dynamic x;
      int h() {
        return n?.f ?? d;
      }

      h();
    });
    t('var !c ? d : d', () {
      dynamic x;
      int v = !c ? d : d;
    });
    t('arg !c ? d : d', () {
      dynamic x;
      ti(!c ? d : d);
    });
    t('ret !c ? d : d', () {
      dynamic x;
      int h() {
        return !c ? d : d;
      }

      h();
    });
    t('var          d', () {
      dynamic x;
      int v = d;
    });
    t('arg          d', () {
      dynamic x;
      ti(d);
    });
    t('ret          d', () {
      dynamic x;
      int h() {
        return d;
      }

      h();
    });
    t('var /* a */ d', () {
      dynamic x;
      int v = /* a */ d;
    });
    t('arg /* a */ d', () {
      dynamic x;
      ti(/* a */ d);
    });
    t('ret /* a */ d', () {
      dynamic x;
      int h() {
        return /* a */ d;
      }

      h();
    });
    t('var/ d', () {
      int v = d;
    });
    t('var/ o.g', () {
      int v = o.g;
    });
    t('var/ fd()', () {
      int v = fd();
    });
    t('final/ d', () {
      final int v = d;
    });
    t('final/ o.g', () {
      final int v = o.g;
    });
    t('final/ fd()', () {
      final int v = fd();
    });
    t('ret/ d', () {
      int h() {
        return d;
      }

      h();
    });
    t('ret/ o.g', () {
      int h() {
        return o.g;
      }

      h();
    });
    t('ret/ fd()', () {
      int h() {
        return fd();
      }

      h();
    });
    t('arrow/ d', () {
      int h() => d;
      h();
    });
    t('arrow/ o.g', () {
      int h() => o.g;
      h();
    });
    t('arrow/ fd()', () {
      int h() => fd();
      h();
    });
    t('arg/ d', () {
      ti(d);
    });
    t('arg/ o.g', () {
      ti(o.g);
    });
    t('arg/ fd()', () {
      ti(fd());
    });
    t('narg/ d', () {
      tn(a: d);
    });
    t('narg/ o.g', () {
      tn(a: o.g);
    });
    t('narg/ fd()', () {
      tn(a: fd());
    });
    t('assign/ d', () {
      int v;
      v = d;
    });
    t('assign/ o.g', () {
      int v;
      v = o.g;
    });
    t('assign/ fd()', () {
      int v;
      v = fd();
    });
    t('fset/ d', () {
      o.i = d;
    });
    t('fset/ o.g', () {
      o.i = o.g;
    });
    t('fset/ fd()', () {
      o.i = fd();
    });
    t('list/ d', () {
      <int>[1, d];
    });
    t('list/ o.g', () {
      <int>[1, o.g];
    });
    t('list/ fd()', () {
      <int>[1, fd()];
    });
    t('map/ d', () {
      <int, int>{1: d};
    });
    t('map/ o.g', () {
      <int, int>{1: o.g};
    });
    t('map/ fd()', () {
      <int, int>{1: fd()};
    });
    t('if/ d', () {
      if (d) print(1);
    });
    t('if/ o.g', () {
      if (o.g) print(1);
    });
    t('if/ fd()', () {
      if (fd()) print(1);
    });
    t('not/ d', () {
      !(d);
    });
    t('not/ o.g', () {
      !(o.g);
    });
    t('not/ fd()', () {
      !(fd());
    });
    t('rec/ d', () {
      (int, int) v = (1, d);
    });
    t('rec/ o.g', () {
      (int, int) v = (1, o.g);
    });
    t('rec/ fd()', () {
      (int, int) v = (1, fd());
    });
    t('ctor/ d', () {
      I(d);
    });
    t('ctor/ o.g', () {
      I(o.g);
    });
    t('ctor/ fd()', () {
      I(fd());
    });
    t('mcall/ d', () {
      o.ti(d);
    });
    t('mcall/ o.g', () {
      o.ti(o.g);
    });
    t('mcall/ fd()', () {
      o.ti(fd());
    });
    t('index/ d', () {
      il[d];
    });
    t('index/ o.g', () {
      il[o.g];
    });
    t('index/ fd()', () {
      il[fd()];
    });
    t('iset/ d', () {
      il[0] = d;
    });
    t('iset/ o.g', () {
      il[0] = o.g;
    });
    t('iset/ fd()', () {
      il[0] = fd();
    });
    t('op/ d', () {
      1 + (d);
    });
    t('op/ o.g', () {
      1 + (o.g);
    });
    t('op/ fd()', () {
      1 + (fd());
    });
    t('cond/ d', () {
      int v = c ? d : 1;
    });
    t('cond/ o.g', () {
      int v = c ? o.g : 1;
    });
    t('cond/ fd()', () {
      int v = c ? fd() : 1;
    });
    t('thr/ d', () {
      while (d) {}
    });
    t('thr/ o.g', () {
      while (o.g) {}
    });
    t('thr/ fd()', () {
      while (fd()) {}
    });
    t('interp/ d', () {
      int v = 1 + ti(d);
    });
    t('interp/ o.g', () {
      int v = 1 + ti(o.g);
    });
    t('interp/ fd()', () {
      int v = 1 + ti(fd());
    });
    t('for/ d', () {
      for (final int v in d) {}
    });
    t('for/ o.g', () {
      for (final int v in o.g) {}
    });
    t('for/ fd()', () {
      for (final int v in fd()) {}
    });
    t('spread/ d', () {
      [...d];
    });
    t('spread/ o.g', () {
      [...o.g];
    });
    t('spread/ fd()', () {
      [...fd()];
    });
    t('awaitless/ d', () {
      String v = d;
    });
    t('awaitless/ o.g', () {
      String v = o.g;
    });
    t('awaitless/ fd()', () {
      String v = fd();
    });
    t('static/ d', () {
      C.si = d;
    });
    t('static/ o.g', () {
      C.si = o.g;
    });
    t('static/ fd()', () {
      C.si = fd();
    });
    t('top/ d', () {
      ti0 = d;
    });
    t('top/ o.g', () {
      ti0 = o.g;
    });
    t('top/ fd()', () {
      ti0 = fd();
    });
    t('andl/ d', () {
      (d) && c;
    });
    t('andl/ o.g', () {
      (o.g) && c;
    });
    t('andl/ fd()', () {
      (fd()) && c;
    });
    t('cl/ d', () {
      ((int a) => a)(d);
    });
    t('cl/ o.g', () {
      ((int a) => a)(o.g);
    });
    t('cl/ fd()', () {
      ((int a) => a)(fd());
    });
    t('ifn/ d', () {
      o.ni ??= d;
    });
    t('ifn/ o.g', () {
      o.ni ??= o.g;
    });
    t('ifn/ fd()', () {
      o.ni ??= fd();
    });
    t('throwless/ d', () {
      assert(1 == 1);
      int v = d;
    });
    t('throwless/ o.g', () {
      assert(1 == 1);
      int v = o.g;
    });
    t('throwless/ fd()', () {
      assert(1 == 1);
      int v = fd();
    });
  }
}

void main() => C().run();
