// The private members that main.dart mixes in, and the code that uses them.
class Base {
  num _value = 1;
  num get read => _value;
  void write(num v) {
    _value = v;
  }
}

mixin Narrow on Base {
  final int _value = 2;
}

mixin ReadOnly on Base {
  int get _value => 3;
}

mixin WriteOnly on Base {
  set _value(Object? v) {
    super._value = 4;
  }
}

class Method {
  num _f(int value) => value;
  num callF() => _f(5);
}

mixin Flexible {
  int _f(num value, [int delta = 1]) => value.toInt() + delta;
}

// `covariant` of the overridden member, which the mixin does not write.
class CovariantBase {
  num _f(covariant num value) => value;
  num callF(num value) => _f(value);
}

mixin Inherited {
  int _f(int value) => value + 1;
}

mixin Explicit {
  int _f(covariant int value) => value + 2;
}

class CovariantPublic {
  num f(covariant num value) => value;
}

class CovariantAgain extends CovariantPublic {
  num f(num value) => value;
}

mixin InheritedPublic {
  int f(int value) => value + 3;
}

class CovariantField {
  covariant num _field = 0.5;
  covariant num field = 0.5;
  void put(num v) {
    _field = v;
    field = v;
  }

  num get both => _field + field;
}

mixin Accessors {
  int stored = 0;
  int get _field => stored;
  set _field(int v) {
    stored = v;
  }

  int get field => stored;
  set field(int v) {
    stored = v;
  }
}

mixin NarrowField {
  int _field = 10;
  int field = 20;
}

class CovariantGeneric {
  int _all<T>(covariant Iterable<T> values) => values.length;
  int all<T>(Iterable<T> values) => _all<T>(values);
}

mixin OfLists {
  int _all<T>(List<T> values) => values.length + 100;
}

class Generic<T> {
  T get _item => throw 0;
  T get item => _item;
}

mixin Supply<T> {
  T get _item => 8 as T;
}

abstract class Contract {
  int get _id;
  int get id => _id;
}

mixin Required {
  int get _id;
}

mixin class Provided {
  int get _id => 9;
}

mixin ViaInterface implements Contract {}

mixin First {
  num get _n => 0;
  num get result => _n;
}

mixin Last {
  int get _n => 10;
}

// Nobody outside this library can write the members that are missing.
class Forward {
  dynamic noSuchMethod(Invocation invocation) => 11;
}

mixin Missing {
  int get _missing;
  set _missing(int v);
  int _missingMethod(int a, {int b = 1});
  int get missing => _missing;
  void setMissing() {
    _missing = 1;
  }

  int callMissing() => _missingMethod(1, b: 2);
}

mixin Unrelated {
  String get _name => 'lib';
  String get fromLib => _name;
}
