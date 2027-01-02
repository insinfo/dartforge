// A one-line getter or setter converts a `dynamic` value to what it declares, or to
// what the operator or the field takes, also when the compiler writes its body at the
// call and the receiver is seen with a wider type. A small function does the same by
// the types of its parameters, not by those of its arguments.
class Box<T> {
  dynamic raw;
  num n = 0;
  List<dynamic> list = [1];
  T get value => raw;
  T? get maybeValue => raw;
  List<T> get values => raw;
  int get length => raw.length;
  int? get maybe => raw;
  Object get some => raw;
  Object? get any => raw;
  bool get flag => raw;
  String get text => raw;
  int Function(int) get fn => raw;
  set number(dynamic v) => n = v;
  set typed(dynamic v) => raw = v;
  set maybeList(dynamic v) => list = v;
}

class Child extends Box<String> {}

class Limit {
  bool operator <(int other) => true;
  bool operator ==(Object other) => other is int;
  int get hashCode => 1;
}

class Operators {
  final Limit _limit = Limit();
  final dynamic _raw;
  final bool _flag = true;
  final int _n = 1;
  Operators(this._raw);
  bool get less => _limit < _raw;
  bool get nested => (_limit < _raw) == true;
  bool get equal => _limit == _raw;
  bool get both => _flag & _raw;
  bool get number => _n < _raw;
}

class Cell<T> {
  T _v;
  T open;
  Cell(this._v) : open = _v;
  set own(dynamic x) => _v = x;
  set ownThis(dynamic x) => this._v = x;
  set ownOpen(dynamic x) => open = x;
}

class Holder<T> {
  final Cell<T> _cell;
  Holder(this._cell);
  set deep(dynamic x) => _cell._v = x;
}

@pragma('dart2js:never-inline')
bool isPositive(int x) => x > 0;

@pragma('dart2js:prefer-inline')
bool positive(dynamic b) => isPositive(b);

@pragma('dart2js:prefer-inline')
bool positiveOf(dynamic Function() read) => isPositive(read());

String word() => 'x';

typedef Predicate = bool Function(int);

bool accept(Object? x) {
  print('accept $x');
  return true;
}

class Check {
  bool call(int x) => x > 1;
}

class WideCheck extends Check {
  bool call(Object? x) => accept(x);
}

@pragma('dart2js:prefer-inline')
bool apply(Predicate f, dynamic x) => f(x);

@pragma('dart2js:prefer-inline')
bool applyNot(Predicate f, dynamic x) => !apply(f, x);

@pragma('dart2js:prefer-inline')
bool applyFirst(Predicate f, dynamic x) {
  if (f(x)) return false;
  return f(2);
}

@pragma('dart2js:prefer-inline')
bool applyObject(Check f, dynamic x) => f(x);

@pragma('dart2js:prefer-inline')
bool applyAny(Function f, dynamic x) => f(x);

@pragma('dart2js:prefer-inline')
bool applyNever(bool Function(Never) f, dynamic x) => f(x);

void show(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on TypeError {
    print('$name TypeError');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  for (final v in <dynamic>[
    1,
    'abc',
    null,
    true,
    1.5,
    [1],
    <int>[1]
  ]) {
    final b = Box<int>()..raw = v;
    Box<num> wide = b;
    final Box<Object?> c = Child()..raw = v;
    final Box<dynamic> d = Box<int>()..raw = v;
    show('value', () => b.value);
    show('wide', () => wide.value);
    show('child', () => c.value);
    show('dynamic', () => d.value);
    show('child maybe', () => c.maybeValue);
    show('dynamic list', () => d.values);
    // dart2js: a member of `null` throws a `TypeError`.
    if (v != null) show('length', () => b.length);
    show('maybe', () => b.maybe);
    show('some', () => b.some);
    show('any', () => b.any);
    show('flag', () => b.flag ? 1 : 2);
    show('not', () => !b.flag);
    show('text', () => b.text);
    show('fn', () => b.fn(1));
    show('number', () {
      b.number = v;
      return b.n;
    });
    show('number value', () => b.number = v);
    show('typed', () {
      b.typed = v;
      return b.raw;
    });
    show('list', () {
      b.maybeList = v;
      return b.list;
    });
    final o = Operators(v);
    show('less', () => o.less);
    show('nested', () => o.nested);
    show('equal', () => o.equal);
    show('both', () => o.both);
    show('number', () => o.number);
    show('positive', () => positive(v));
    show('apply', () => apply(accept, v));
    show('apply object', () => applyObject(WideCheck(), v));
    show('apply any', () => applyAny(accept, v));
  }

  final cell = Cell<int>(7);
  final Cell<Object?> seen = cell;
  show('own', () => seen.own = 'text');
  show('own this', () => seen.ownThis = 'text');
  show('own open', () => seen.ownOpen = 'text');
  final Cell<dynamic> unknown = cell;
  show('own', () => unknown.own = 'text');
  show('deep', () => Holder<Object?>(cell).deep = 'text');
  print('${cell._v} ${cell.open}');
  seen.own = 8;
  seen.ownOpen = 9;
  print('${cell._v} ${cell.open}');

  // The argument is no `dynamic`, and the type of the callback would accept it.
  show('string', () => apply(accept, 'x'));
  show('string not', () => applyNot(accept, 'x'));
  show('string first', () => applyFirst(accept, 'x'));
  show('string object', () => applyObject(WideCheck(), 'x'));
  show('string never', () => applyNever(accept, 'x'));
  show('result', () => positiveOf(word));
}
