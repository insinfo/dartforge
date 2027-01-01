// A constant of type `dynamic` is checked where a `String` is expected, also when its value
// is known.
const dynamic x = 1;
const dynamic s = 'a';
bool get b {
  String s = x;
  return true;
}
String get c => x;
String get d {
  return x;
}
String top = x;
String fine = s;
class K {
  static String f = x;
  static String get g => x;
}
void t(String what, Object? Function() f) {
  try {
    print('$what ${f()}');
  } on TypeError {
    print('$what TypeError');
  }
}
void main() {
  t('local', () => b);
  t('arrow', () => c);
  t('return', () => d);
  t('top', () => top);
  t('static', () => K.f);
  t('static getter', () => K.g);
  t('fine', () => fine);
}
