T same<T extends num>(T x) => x;
int own(int x) => x;
Object? seen(Object? v) => v;
void show(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : 'another error'}');
  }
}
void main() {
  show('bound refused', () => (seen(same) as dynamic)<String>('a'));
  show('bound by default', () => (seen(same) as dynamic)('a'));
  show('dynamic call with a text', () => (seen(own) as dynamic)('-3'));
}
