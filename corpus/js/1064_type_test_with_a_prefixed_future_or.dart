import 'dart:async' as a;
bool f(Object? x) => x is a.FutureOr;
bool g(Object? x) => x is a.FutureOr<dynamic>;
void main() {
  print('${f(1)} ${f(null)} ${g('hi')}');
}
