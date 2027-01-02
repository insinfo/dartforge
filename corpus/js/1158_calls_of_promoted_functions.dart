// A local function that the flow knows not to be null is called as a function of its
// type: a generic argument becomes the function of the parameter, and the type arguments
// of the call are those that are inferred.
T identity<T>(T x) => x;
T twiceOf<T>(T x, T Function(T) f) => f(f(x));
typedef Take = void Function(int Function(int));
void show(int Function(int) f) => print(f(42));
void whileLoop(Take? take) {
  while (take != null) {
    take(identity);
    break;
  }
}

void early(Take? take) {
  if (take == null) return;
  take(identity);
}

void afterThrow(Take? take) {
  if (take == null) throw 'x';
  take(identity);
}

void banged(Take? take) {
  take!;
  take(identity);
}

void assigned(Take? take) {
  take ??= show;
  take(identity);
}

void forLoop(Take? take) {
  for (; take != null; take = null) {
    take(identity);
  }
}

void tested(Object o) {
  if (o is Take) o(identity);
}

void dynamicTested(dynamic d) {
  if (d is Take) d(identity);
}

void and(Take? take) {
  final ok = take != null && run(() => 1) == 1;
  if (ok) take(identity);
}

void ternary(Take? take) => take == null ? null : take(identity);
void closure(Take? take) {
  if (take == null) return;
  final f = () => take(identity);
  f();
}

void switched(Object o) {
  switch (o) {
    case Take t:
      t(identity);
  }
}

void casted(Object o) {
  o as Take;
  o(identity);
}

void generic(T Function<T>(T)? f) {
  if (f == null) return;
  final int x = f(1);
  print(x);
  print(f('a'));
}

void named(void Function({int? a, required int b})? f) {
  if (f == null) return;
  f(b: 2);
  f(b: 3, a: 1);
}

int run(int Function() f) => f();

class F {
  F(this._take, this.other);
  final Take? _take;
  Take? other;
  void field() {
    if (_take != null) _take(identity);
  }

  void early() {
    if (_take == null) return;
    _take(identity);
    this._take(identity);
  }

  void copied() {
    final t = other;
    if (t == null) return;
    t(identity);
  }
}

void ofObject(F f) {
  if (f._take == null) return;
  f._take(identity);
}

late final Take top = show;
void main() {
  whileLoop(show);
  early(show);
  afterThrow(show);
  banged(show);
  assigned(null);
  forLoop(show);
  tested(show);
  dynamicTested(show);
  and(show);
  ternary(show);
  closure(show);
  switched(show);
  casted(show);
  generic(identity);
  named(({int? a, required int b}) => print('$a $b'));
  final f = F(show, show);
  f.field();
  f.early();
  f.copied();
  ofObject(f);
  top(identity);
}
