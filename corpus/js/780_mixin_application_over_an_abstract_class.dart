// `class C = S with M;` over an abstract class that declares no constructor:
// the superclass still has the default one, which `C` forwards.
abstract class Base<T> {
  final values = <T>[];
  int get length => values.length;
}

mixin Extra {
  String extra = 'extra';
}

mixin Other {
  int other = 1;
}

class Mixed<T> = Base<T> with Extra;
class Fixed = Base<int> with Extra;
class Again<T> = Mixed<T> with Other;

class Child<T> extends Mixed<T> {
  Child();
  Child.named(T v) {
    values.add(v);
  }
}

/// The static type of the argument, as the type argument of a list.
List<T> typed<T>(T value) => <T>[value];

void main() {
  final mixed = Mixed<int>();
  mixed.values.add(1);
  print([mixed.length, mixed.extra, mixed is Base<int>, mixed is Base<String>]);
  print([mixed.values is List<int>, mixed.values is List<String>]);
  print([mixed.runtimeType == Mixed<int>, mixed.runtimeType == Mixed<num>]);
  print(typed(Mixed<int>()) is List<Mixed<int>>);
  print([Mixed<int>()] is List<Mixed<int>>);
  print({'a': new Mixed<int>()} is Map<String, Base<int>>);
  final fixed = Fixed()..values.add(2);
  print([fixed.values, typed(Fixed()) is List<Fixed>, typed(new Fixed()) is List<Fixed>]);
  final again = Again<String>();
  print([again.extra, again.other, again.values is List<String>]);
  print([again is Mixed<String>, again is Base<int>, again is Other]);
  final create = Mixed<double>.new;
  print([create is Mixed<double> Function(), create().values is List<double>]);
  final generic = Mixed.new;
  print([generic<bool>().values is List<bool>, typed(create()) is List<Mixed<double>>]);
  Mixed<int> inferred = Mixed();
  print([inferred.values is List<int>, Mixed().values is List<dynamic>]);
  print([Child<int>().values, Child.named('a').length, Child.named('a') is Base<String>]);
  Object o = Mixed<int>();
  print([o is Extra, o is Other, identical(Fixed.new, Fixed.new)]);
}
