// A value whose static type is `T extends dynamic` has the members of `dynamic`: what
// the program does with it is decided, and its arguments are checked, when it runs.

class Box {
  int v;
  int? w;
  Box(this.v);
  Object? operator <(int other) => 'less $v $other';
  int operator +(int other) => v + other;
  int operator [](int i) => v + i;
  void operator []=(int i, int x) => v = i + x;
}

class Holder<T extends dynamic> {
  T value;
  Holder(this.value);
  Object? plus() => value + 1;
  Object? text() => value + 'x';
  Object? write(Object? x) => value.v = x;
}

Object? add<T extends dynamic>(T a, Object? b) => a + b;
Object? one<T extends dynamic>(T a) => a + 1;
Object? text<T extends dynamic>(T a) => a + 'x';
Object? times<T extends dynamic>(T a) => a * 'x';
Object? less<T extends dynamic>(T a, Object? b) => a < b;
Object? at<T extends dynamic>(T a, Object? i) => a[i];
Object? put<T extends dynamic>(T a, Object? i, Object? x) => a[i] = x;
Object? putAdd<T extends dynamic>(T a, Object? x) => a[0] += x;
Object? write<T extends dynamic>(T a, Object? x) => a.v = x;
Object? writeAdd<T extends dynamic>(T a, Object? x) => a.v += x;
Object? increment<T extends dynamic>(T a) => a.v++;
Object? decrement<T extends dynamic>(T a) => --a.v;
Object? fill<T extends dynamic>(T a, Object? x) => a.w ??= x;
Object? maybe<T extends dynamic>(T a, Object? x) => a?.v = x;
Object? chain<X extends dynamic, T extends X>(T a) => a + 'x';
Object? chainWrite<X extends dynamic, T extends X>(T a) => a.v = 9;

int next(int x) => x + 1;
bool yes = true;
Object? orOne<T extends dynamic>(T a) => next(a ?? 1);
Object? thisOrOne<T extends dynamic>(T a) => next(yes ? a : 1);
Object? picked<T extends dynamic>(T a) => next(switch (yes) { true => a, false => 1 });

void show(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name no such member');
  } catch (e) {
    print('$name ${e is Error ? 'error' : e}');
  }
}

void main() {
  final values = <String, Object? Function()>{
    'int': () => 7,
    'double': () => 2.5,
    'String': () => 's',
    'null': () => null,
    'bool': () => true,
    'list': () => <int>[4],
    'Box': () => Box(3),
  };
  values.forEach((name, make) {
    show('$name one', () => one(make()));
    show('$name text', () => text(make()));
    show('$name times', () => times(make()));
    show('$name add', () => add(make(), 2));
    show('$name add text', () => add(make(), 'y'));
    show('$name less', () => less(make(), 8));
    show('$name less text', () => less(make(), 'y'));
    show('$name at', () => at(make(), 0));
    show('$name at text', () => at(make(), 'y'));
    show('$name put', () => put(make(), 0, 5));
    show('$name put text', () => put(make(), 0, 'y'));
    show('$name put add', () => putAdd(make(), 5));
    show('$name write', () => write(make(), 5));
    show('$name write text', () => write(make(), 'y'));
    show('$name write add', () => writeAdd(make(), 5));
    show('$name increment', () => increment(make()));
    show('$name decrement', () => decrement(make()));
    show('$name fill', () => fill(make(), 5));
    show('$name fill text', () => fill(make(), 'y'));
    show('$name maybe', () => maybe(make(), 5));
    show('$name chain', () => chain(make()));
    show('$name chain write', () => chainWrite(make()));
    show('$name holder plus', () => Holder(make()).plus());
    show('$name holder text', () => Holder(make()).text());
    show('$name holder write', () => Holder(make()).write(5));
    show('$name or one', () => orOne(make()));
    show('$name this or one', () => thisOrOne(make()));
    show('$name picked', () => picked(make()));
  });
}
