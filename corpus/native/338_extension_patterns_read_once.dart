// A pattern reads the member of an extension or extension type once per value
// it tests; two extensions, or two instantiations of one, are two reads.
class P<T> {
  final T v;
  P(this.v);
}

extension X<T> on P<T> {
  T get value {
    print('value $T');
    return v;
  }

  bool operator <(int o) {
    print('< $T $o');
    return o > 4;
  }
}

extension type E<T>(T r) {
  T get twice {
    print('twice $T');
    return r;
  }

  bool operator >(int o) {
    print('> $T $o');
    return false;
  }
}

extension type F<T>(T r) implements E<T> {}

extension type Num(int v) {
  bool operator <(int o) {
    print('Num < $o');
    return v < o;
  }
}

String one(P<int> p, bool guard) => switch (p) {
      P(value: 2) => 'two',
      P(value: 1) when guard => 'guarded',
      P(value: > 0 && < 9) => 'small',
      P(value: _) => 'other',
    };

String operators(P<int> p) => switch (p) {
      < 3 => 'three',
      P<num>() && < 3 => 'three of num',
      < 3 || < 5 => 'five',
      _ => 'none',
    };

String types(F<int> f) => switch (f) {
      E<int>(twice: 1) => 'one',
      F<int>(twice: 2) => 'two',
      E<num>(twice: 3) => 'three',
      > 1 => 'more',
      > 1 || F(r: 4) => 'four',
      _ => 'none',
    };

void main() {
  print(one(P(1), true));
  print(one(P(1), false));
  print(one(P(10), false));
  print(operators(P(1)));
  print(types(F(3)));
  print(types(F(4)));
  if (P(7) case P(value: _)) print('read');
  if (Num(3) case < 3 || < 4 && < 5 && < 4) print('num');
}
