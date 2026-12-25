// The `toString` of an enum can come from a mixin: the generated `Enum.value`
// takes its place only when nobody declares one.

mixin Loud on Enum {
  @override
  String toString() => '<$name>';
}

mixin Quiet on Loud {
  @override
  String toString() => 'quiet ${super.toString()}';
}

mixin Tag {
  @override
  String toString();
}

enum Mixed with Loud { one, two }

enum Twice with Loud, Quiet { three }

enum Own with Loud {
  four;

  @override
  String toString() => 'own $name, ${super.toString()}';
}

enum Plain { five }

enum Abstract with Tag { six }

Object hide(Object x) => x;

void main() {
  print(Mixed.one);
  print('${Mixed.two} ${hide(Mixed.one)} ${Mixed.one.toString()}');
  print(Mixed.values);
  print(Twice.three);
  print(Own.four);
  print([Own.four, Plain.five, hide(Plain.five).toString()]);
  print({Abstract.six: Abstract.six.toString()});
  dynamic d = Mixed.two;
  print(d.toString());
  final String Function() f = hide(Mixed.two).toString;
  print(f());
}
