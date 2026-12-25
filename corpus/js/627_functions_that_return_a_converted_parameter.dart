// A function whose body is one of its parameters is not that parameter when the
// return type converts it: a generic function is instantiated and an object
// with a `call` is torn off, at every optimization level. The same conversions
// in the other places where a value could pass through unchanged.
X top<X>(X x) => x;

typedef OnInt = int Function(int);
typedef Same = X Function<X>(X);

class Callable {
  int call(int x) => x + 1;
}

class Generic {
  X call<X>(X x) => x;
}

class Service {
  static OnInt instantiated(Same f) => f;
  static OnInt tornOff(Callable c) => c;
  OnInt method(Same f) => f;
  OnInt operator [](Same f) => f;
}

OnInt instantiated(Same f) => f;
OnInt inParentheses(Same f) => ((f));
OnInt inBlock(Same f) {
  return f;
}

OnInt tornOff(Callable c) => c;
Function asFunction(Callable c) => c;
OnInt both(Generic c) => c;
Object unchanged(Callable c) => c;
Same same(Same f) => f;
OnInt? nullable(Same? f) => f;

// The cast is trusted at -O3; what follows it is not a cast.
Function castThenTornOff(Object o) => o as Callable;
OnInt castThenTornOffInt(Object o) => (o as Callable);
OnInt castThenInstantiated(Object o) => o as Same;
Same castOnly(Object o) => o as Same;

// Through a field, a getter, a setter and the constructors.
class Holder {
  final Same same;
  final Callable callable;
  final Generic generic;
  OnInt written = top;
  Holder(this.same, this.callable, this.generic);
  OnInt get instantiated => same;
  OnInt get tornOff => callable;
  Function get function => callable;
  OnInt get both => generic;
  OnInt get ofThis => this.same;
  OnInt method() => same;
  OnInt methodOfCallable() => callable;
  set write(Same f) => written = f;
  set writeCallable(Callable c) => written = c;
}

class Initialized {
  final OnInt f;
  final Function g;
  Initialized(Same f, Callable g)
      : f = f,
        g = g;
  Initialized.redirected(Same f, Callable g) : this.plain(f, g);
  Initialized.plain(this.f, this.g);
}

class Derived extends Initialized {
  Derived(Same f, Callable g) : super.plain(f, g);
}

// Through the operators and the literals. What is converted is the whole
// expression, whose two sides have one type.
OnInt ifNull(Same? f, Same g) => f ?? g;
OnInt ifNullCallable(Callable? f, Callable g) => f ?? g;
OnInt conditional(bool b, Same f, Same g) => b ? f : g;
OnInt conditionalCallable(bool b, Callable f, Callable g) => b ? f : g;
Function conditionalFunction(bool b, Callable f, Callable g) => b ? f : g;
OnInt switched(int i, Same f, Same g) => switch (i) { 0 => f, _ => g };
OnInt switchedCallable(int i, Callable f, Callable g) =>
    (switch (i) { 0 => (f), _ => ((g)) });
OnInt nested(bool b, Callable f, Callable g) => ((b ? (f) : g));
OnInt nullAsserted(Same? f) => f!;
OnInt callableNullAsserted(Callable? f) => (f!);

OnInt promoted(Object c) => c is Callable ? c : (throw c);

List<OnInt> list(Same f, Callable c) =>
    [f, c, if (f == f) f, for (var i = 0; i < 1; i++) c];
Map<String, OnInt> map(Same f, Callable c) => {'f': f, 'c': c};
(OnInt, {Function c}) record(Same f, Callable c) => (f, c: c);
OnInt assigned(Same f) {
  OnInt g;
  return g = f;
}

OnInt letLocal(Same f) {
  OnInt g = f;
  return g;
}

// Through a default value and through an argument.
OnInt byDefault([OnInt f = top]) => f;
OnInt byNamedDefault({OnInt f = top}) => f;
OnInt pass(OnInt f) => f;
OnInt passed(Same f) => pass(f);
OnInt passedCallable(Callable c) => pass(c);

@pragma('dart2js:prefer-inline')
OnInt preferInline(Same f) => f;
@pragma('dart2js:prefer-inline')
OnInt preferInlineCallable(Callable c) => c;
@pragma('dart2js:prefer-inline')
OnInt preferInlineNested(Same f) => pass(f);

extension on Callable {
  OnInt get tornOff => this;
  Function function() => this;
}

extension type Wrapped(Same f) {
  OnInt get instantiated => f;
}

Iterable<OnInt> yields(Same f, Callable c) sync* {
  yield f;
  yield c;
}

void show(String name, Object? f) => print('$name ${f is OnInt} ${f is Same} '
    '${f is Callable} ${f is Generic} ${f == null}');

void main() {
  final callable = Callable(), generic = Generic(), service = Service();
  show('instantiated', instantiated(top));
  show('in parentheses', inParentheses(top));
  show('in a block', inBlock(top));
  show('static', Service.instantiated(top));
  show('method', service.method(top));
  show('operator', service[top]);
  show('torn off', tornOff(callable));
  show('static torn off', Service.tornOff(callable));
  show('Function', asFunction(callable));
  show('both', both(generic));
  show('unchanged', unchanged(callable));
  show('same', same(top));
  show('nullable', nullable(top));
  show('cast, Function', castThenTornOff(callable));
  show('cast, torn off', castThenTornOffInt(callable));
  show('cast, instantiated', castThenInstantiated(top));
  show('cast only', castOnly(top));

  final holder = Holder(top, callable, generic);
  show('getter', holder.instantiated);
  show('getter torn off', holder.tornOff);
  show('getter Function', holder.function);
  show('getter both', holder.both);
  show('getter of this', holder.ofThis);
  show('method of a field', holder.method());
  show('method of a callable', holder.methodOfCallable());
  show('initializer', holder.written);
  holder.write = top;
  show('setter', holder.written);
  holder.writeCallable = callable;
  show('setter torn off', holder.written);
  for (final i in [
    Initialized(top, callable),
    Initialized.redirected(top, callable),
    Derived(top, callable),
  ]) {
    show('constructor f', i.f);
    show('constructor g', i.g);
  }

  X other<X>(X x) => x;
  show('??', ifNull(top, other));
  show('?? right', ifNull(null, other));
  show('?? callable', ifNullCallable(callable, Callable()));
  show('?? callable right', ifNullCallable(null, callable));
  show('conditional', conditional(true, top, other));
  show('conditional else', conditional(false, top, other));
  show('conditional callable', conditionalCallable(true, callable, Callable()));
  show('conditional Function', conditionalFunction(false, callable, callable));
  show('switch 0', switched(0, top, other));
  show('switch 1', switched(1, top, other));
  for (final f in list(top, callable)) show('list', f);
  for (final f in map(top, callable).values) show('map', f);
  final r = record(top, callable);
  show('record', r.$1);
  show('record named', r.c);
  show('switch callable', switchedCallable(0, callable, callable));
  show('switch callable 1', switchedCallable(1, callable, callable));
  show('nested', nested(true, callable, callable));
  show('null asserted', nullAsserted(top));
  show('callable null asserted', callableNullAsserted(callable));
  show('promoted', promoted(callable));
  show('assigned', assigned(top));
  show('local variable', letLocal(top));
  show('default', byDefault());
  show('default given', byDefault(top));
  show('named default', byNamedDefault());
  show('named default given', byNamedDefault(f: top));
  show('passed', passed(top));
  show('passed callable', passedCallable(callable));
  show('inline', preferInline(top));
  show('inline callable', preferInlineCallable(callable));
  show('inline nested', preferInlineNested(top));
  show('extension torn off', callable.tornOff);
  show('extension Function', callable.function());
  show('extension type', Wrapped(top).instantiated);
  for (final f in yields(top, callable)) show('yield', f);

  OnInt local(Same f) => f;
  show('local', local(top));
  show('closure', ((Same f) => f)(top));
  final OnInt Function(Same) typed = (f) => f;
  show('typed closure', typed(top));
  print([
    instantiated(top)(1),
    tornOff(callable)(1),
    both(generic)(1),
    castThenTornOffInt(callable)(1),
    holder.tornOff(1),
    conditional(true, top, other)(1),
    pass(callable)(1),
  ]);
}
