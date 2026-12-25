// A class of the program may be called `Never` or `Null`.
class Never {}
class Null {}
Never? n;
Null? u;
void f(Never x) => print([x] is List<String>);
void g(Null x) => print([x] is List<Object>);
void main() {
  f(Never());
  g(Null());
  print([n] is List<String?>);
  print([u] is List<String?>);
  print('${Never() is Never} ${Null() is Null} ${n is Never?} ${n is Never}');
  print([Never, Null]);
  Object? o = 1;
  print('${o is Never} ${o is Null}');
  final Null x = Null();
  print(x.toString());
}
