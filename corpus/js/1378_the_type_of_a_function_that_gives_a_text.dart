// A program that needs the type `String Function()`, which the compiler needs too, for the
// `toString` of the objects that have no declaration of it. N420.
enum E { a }

String text() => 'text';

class Holder<T> {
  T value;
  Holder(this.value);
}

void main() {
  print(<String Function()>[text].length);
  final Object o = text;
  print([o is String Function(), (o as String Function())()]);
  print(Holder<String Function()>(text).value());
  final dynamic type = int;
  print([type.toString is String Function(), type.toString()]);
  final dynamic named = (1, name: 2);
  final dynamic other = (other: 1);
  print([named.toString is String Function(), named.toString()]);
  print([other.toString is String Function(), other.toString()]);
  final dynamic value = E.a;
  print([value.toString is String Function(), value.toString()]);
  final texts = <String Function()>[type.toString, named.toString, text];
  print([for (final f in texts) f()]);
}
