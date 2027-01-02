// A getter or a setter with a short body, which a compiler may write in the place
// of its call, checks what it reads of another object through a wider static type:
// a field, a getter or the result of an operator.
typedef Sink<T> = void Function(T);

class Base<T> {
  Base(this.field);
  Sink<T>? field;
  Sink<T>? get getter => field;
}

class Holder {
  Holder(this.base, this.masks);
  final Base<num> base;
  final Masks<num> masks;
  Object? get field => base.field;
  Object? get getter => base.getter;
  Object? get operator => masks & 1;
  Object? get comparison => masks < 1;
  set last(Sink<num> f) => masks.holder.last = f;
}

class Masks<T> {
  final holder = Last<Sink<T>>();
  Sink<T> operator &(int i) => (T x) {};
  Sink<T> operator <(int i) => (T x) {};
}

class Last<T> {
  T? last;
}

void step(String name, Object? Function() f) {
  try {
    f();
    print('$name: done');
  } on TypeError {
    print('$name: error');
  }
}

void main() {
  for (final h in [
    Holder(Base<num>((num x) {}), Masks<num>()),
    Holder(Base<int>((int x) {}), Masks<int>()),
  ]) {
    final name = h.masks is Masks<int> ? 'int' : 'right';
    step('$name held field', () => h.field);
    step('$name held getter', () => h.getter);
    step('$name held operator', () => h.operator);
    step('$name held comparison', () => h.comparison);
    step('$name held setter', () {
      h.last = (num x) {};
      return null;
    });
  }
}
