// A parameter that only an interface makes covariant: the class checks it before the
// inherited implementation runs, whatever is declared on the way, and the torn-off
// method has the type of what the class checks.
class Box<T> {
  T put(num x, {T? value}) {
    print('entered');
    return value ?? 7 as T;
  }

  T both(num x, T value) => value;
}

abstract class Checked {
  int put(covariant int x, {int? value});

  int both(covariant int x, int value);
}

abstract class CheckedAny {
  int put(covariant Object? x, {int? value});
}

class Direct extends Box<int> implements Checked {}

// An abstract declaration between the class and the implementation.
abstract class Bridge<T> extends Box<T> {
  @override
  T put(num x, {T? value});
}

class Bridged extends Bridge<int> implements Checked {}

class Redeclared extends Box<int> implements CheckedAny {
  @override
  int put(num x, {int? value});
}

mixin Puts<T> on Box<T> {
  @override
  T put(num x, {T? value});
}

class Mixed extends Bridge<int> with Puts<int> implements CheckedAny {}

class Plain extends Bridge<int> {}

void main() {
  for (final c in <Checked>[Direct(), Bridged()]) {
    print(c.put(1));
    print(c.put is int Function(Object?, {Object? value}));
    print(c.both is int Function(Object?, Object?));
  }
  for (final c in <CheckedAny>[Redeclared(), Mixed()]) {
    try {
      c.put(null);
    } on TypeError {
      print('rejected');
    }
    print(c.put is int Function(Object?, {Object? value}));
  }
  print(Plain().put is int Function(num, {Object? value}));
  print(Plain().put is int Function(Object?));
}
