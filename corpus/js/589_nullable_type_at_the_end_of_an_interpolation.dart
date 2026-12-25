// The `?` before the `}` of an interpolation belongs to the type of `is` and `as`.
class A { int? v = 1; A? get a => this; A call() => this; List<int>? l; @override String toString() => 'A'; }
T id<T>(T x) => x;
void main() {
  Object? x = 1;
  Object f = () => 1;
  A? a = A();
  print('${f is Function} ${f is Function?}');
  print('${f is int Function()}, ${f as int Function()?}'.isEmpty);
  print('${x is dynamic} ${x is Null}');
  print('${id<int>}'.isEmpty);
  print('${a!} ${a.v!} ${a.l?[0]} ${a..v = 2} ${a?..v = 3}');
  print('${x is int && x < 2} ${x is int? || false}');
  print('${x == 1 ? x is int? : 2}');
  print('${(x is int?) ? 1 : 2} ${x is int? ? 1 : 2} ${x is int ? 1 : 2}');
  print('${[x is int?]} ${{x is int?}} ${{'a': x as int?}}');
  print('${() => x is int?}'.isEmpty);
  print('${x is List<int?>?}${x is (int?,)?}');
  print('''${x is int?}''' '${x as Object?}');
  print("${'${x is int?}' == 'true'}");
  print('${x == 1 ? "b${x as int?}" : 'a'} ${x is! int?}');
}
