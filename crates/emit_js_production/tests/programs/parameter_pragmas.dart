// The pragmas `dart2js:parameter:check` and `dart2js:parameter:trust` on fields, setters,
// methods and functions (JS319). `text` is a `String` that no static type shows: at `-O3`
// and `-O4` the implicit casts are left out, and only the member that asks for the check
// does it. The lines are those that both versions of dart2js answer alike.
final dynamic text = [for (final s in ['s']) s].first;

class Checked {
  @pragma('dart2js:parameter:check')
  int? held;
  @pragma('dart2js:types:check')
  int? typed;
  @pragma('dart2js:parameter:check')
  int? _shut;
  @pragma('dart2js:parameter:check')
  late int late1;
  @pragma('dart2js:parameter:check')
  late final int once;
  @pragma('dart2js:parameter:check')
  final int? fixed = 1;
  @pragma('dart2js:parameter:check')
  Object? any;
  @pragma('dart2js:parameter:check')
  static int? shared;
  Object? got;
  @pragma('dart2js:parameter:check')
  set setter(int? v) => got = v;
}

class CheckedOf<T> {
  @pragma('dart2js:parameter:check')
  T? held;
  @pragma('dart2js:parameter:check')
  T? _shut;
}

class Made {
  @pragma('dart2js:parameter:check')
  int? held;
  @pragma('dart2js:parameter:check')
  Made(this.held);
}

abstract class Shape {
  int? get held;
  set held(int? v);
}

class Round implements Shape {
  @pragma('dart2js:parameter:check')
  @override
  int? held;
}

class Trusted {
  @pragma('dart2js:parameter:trust')
  int? held;
  @pragma('dart2js:types:trust')
  int? typed;
  @pragma('dart2js:parameter:trust')
  int? _shut;
  @pragma('dart2js:parameter:trust')
  late int late1;
  Object? got;
  @pragma('dart2js:parameter:trust')
  set setter(int? v) => got = v;
}

/// Its setter is the one of [Trusted].
class Below extends Trusted {
  @override
  final int? held = 7;
  int? get setter => 8;
}

class TrustedOf<T> {
  @pragma('dart2js:parameter:trust')
  T? held;
  @pragma('dart2js:parameter:trust')
  T? _shut;
}

class Methods {
  @pragma('dart2js:parameter:check')
  Object? checked(int? v, {int? n}) => [v, n];
  @pragma('dart2js:parameter:check')
  void nothing(int? v) {}
  @pragma('dart2js:parameter:check')
  Object? bound<T extends num>(Object? v) => '$T';
  @pragma('dart2js:parameter:check')
  Object? list(List<int> v, [String s = 'a']) => '$v$s';
  @pragma('dart2js:parameter:check')
  Object? old([void done()?]) => done == null;
  Object? covariantly(covariant void done()?) => done == null;
  Object? plain(int? v) => v;
  @pragma('dart2js:never-inline')
  @pragma('dart2js:parameter:check')
  static Object? still(int? v) => v;
  @pragma('dart2js:parameter:check')
  static set stillSet(int? v) => seen = v;
}

Object? seen;
@pragma('dart2js:parameter:check')
set top(int? v) => seen = v;

extension on Methods {
  @pragma('dart2js:parameter:check')
  Object? outside(int? v) => v;
  @pragma('dart2js:parameter:check')
  set outsideSet(int? v) => seen = v;
}

@pragma('dart2js:never-inline')
@pragma('dart2js:parameter:check')
Object? called(int? v) => v;
@pragma('dart2js:never-inline')
@pragma('dart2js:parameter:check')
Object? read(int? v) => v;
Object? plain(int? v) => v;

void attempt(String what, Object? Function() body) {
  try {
    print('$what: ${body()}');
  } on TypeError {
    print('$what: TypeError');
  } catch (e) {
    print('$what: threw');
  }
}

/// Writes by a type and by `dynamic`.
void write(String what, Object o, void Function() typed, void Function(dynamic) untyped, Object? Function() value) {
  attempt(what, () {
    typed();
    return value();
  });
  attempt('$what, dynamic', () {
    untyped(o);
    return value();
  });
}

void main() {
  final c = Checked();
  write('field', c, () => c.held = text, (d) => d.held = text, () => c.held);
  write('types', c, () => c.typed = text, (d) => d.typed = text, () => c.typed);
  write('private', c, () => c._shut = text, (d) => d._shut = text, () => c._shut);
  write('late', c, () => c.late1 = text, (d) => d.late1 = text, () => c.late1);
  write('late final', c, () => c.once = text, (d) => d.once = text, () => c.once);
  write('Object?', c, () => c.any = text, (d) => d.any = text, () => c.any);
  write('setter', c, () => c.setter = text, (d) => d.setter = text, () => c.got);
  attempt('??=', () => c.held ??= text);
  attempt('good', () {
    c.held = 1;
    c._shut = 2;
    c.late1 = 3;
    c.once = 4;
    c.setter = 5;
    return [c.held, c._shut, c.late1, c.once, c.got, c.fixed];
  });
  attempt('static', () {
    Checked.shared = text;
    return Checked.shared;
  });
  attempt('constructor', () => Made(text).held);
  final Shape round = Round();
  write('interface', round, () => round.held = text, (d) => d.held = text, () => round.held);
  final CheckedOf<Object> of = CheckedOf<int>();
  write('T', of, () => of.held = 's', (d) => d.held = 's', () => of.held);
  write('T private', of, () => of._shut = 's', (d) => d._shut = 's', () => of._shut);

  final t = Trusted();
  attempt('trusted', () {
    (t as dynamic).held = text;
    (t as dynamic).typed = text;
    (t as dynamic)._shut = text;
    (t as dynamic).late1 = text;
    (t as dynamic).setter = text;
    return [(t as dynamic).held, (t as dynamic).typed, (t as dynamic)._shut, (t as dynamic).late1, t.got];
  });
  final dynamic below = Below();
  attempt('trusted below', () {
    below.held = text;
    below.setter = text;
    return [below.held, below.setter, below.got];
  });
  final TrustedOf<Object> tof = TrustedOf<int>();
  write('trusted T', tof, () => tof.held = 's', (d) => d.held = 1.5, () => tof.held);
  write('trusted T private', tof, () => tof._shut = 's', (d) => d._shut = 1.5, () => tof._shut);

  final m = Methods();
  final dynamic d = m;
  attempt('method', () => m.checked(text, n: 1));
  attempt('method named', () => m.checked(1, n: text));
  attempt('method dynamic', () => d.checked(text));
  attempt('method torn', () => (m.checked as dynamic)(text));
  attempt('method apply', () => Function.apply(m.checked, [1], {#n: text}));
  attempt('method good', () => m.checked(1));
  attempt('empty method', () {
    m.nothing(text);
    return 'done';
  });
  attempt('bound', () => d.bound<String>(1));
  attempt('list', () => m.list(text));
  attempt('optional', () => m.list([1], text));
  attempt('optional wrong', () => d.list([1], 1));
  attempt('old form', () => m.old());
  attempt('old form covariant', () => m.covariantly(null));
  attempt('old form wrong', () => d.old(text));
  attempt('plain method', () => m.plain(text));
  attempt('extension', () => m.outside(text));
  attempt('static method', () => Methods.still(text));
  attempt('static setter', () {
    Methods.stillSet = text;
    return seen;
  });
  attempt('top setter', () {
    top = text;
    return seen;
  });
  attempt('extension setter', () {
    m.outsideSet = text;
    return seen;
  });
  attempt('static method dynamic', () => (Methods.still as dynamic)(text));
  attempt('function only called', () => called(text));
  attempt('function also read', () => read(text));
  attempt('function dynamic', () => (read as dynamic)(text));
  attempt('plain function', () => (plain as dynamic)(text));
}
