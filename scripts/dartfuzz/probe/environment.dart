// Environment constructors called without `const`, in every place of an expression.
import 'dart:typed_data';

int x = 7;
int? n = 3;
List<int> l = [1];
double d = 0.5;
void t(String name, Object? Function() f) {
  Object? r;
  try {
    r = 'value ${f()}';
  } catch (e) {
    r = 'threw $e';
  }
  print('$name: $r');
}

class C {
  @pragma('vm:always-consider-inlining')
  Float64List? inlined() => (bool.fromEnvironment('a')) ? null : Float64List.fromList(<double>[-d]);
  Object call(int a) {
    print(bool.hasEnvironment('a') ? Duration() : Duration());
    return a;
  }
}

String side(String s) {
  print('evaluated $s');
  return s;
}

Object? unused() {
  bool.fromEnvironment('a');
  return 1;
}

Object? unusedVariable() {
  var v = bool.fromEnvironment('a');
  return 2;
}

Object? printed() {
  print(!bool.fromEnvironment('Rq') ? x : x);
  return 3;
}

Object? printedDuration() {
  print(bool.hasEnvironment('Rq') ? Duration() : Duration());
  return 4;
}

void main() {
  t('value', () => bool.fromEnvironment('a'));
  t('has', () => bool.hasEnvironment('a'));
  t('int', () => int.fromEnvironment('a'));
  t('string', () => String.fromEnvironment('a'));
  t('string length', () => String.fromEnvironment('a').length);
  t('int added', () => int.fromEnvironment('a') + 1);
  t('unused', unused);
  t('unused variable', unusedVariable);
  t('not', () => !bool.fromEnvironment('a'));
  t('condition of the same', () => bool.fromEnvironment('a') ? x : x);
  t('condition', () => bool.fromEnvironment('a') ? x : n);
  t('condition not', () => !bool.fromEnvironment('a') ? x : n);
  t('condition has', () => bool.hasEnvironment('a') ? x : n);
  t('condition constants', () => bool.fromEnvironment('a') ? 1 : 2);
  t('condition new', () => bool.fromEnvironment('a') ? Duration() : Duration());
  t('condition closure', () => bool.fromEnvironment('a') ? side('one') : side('two'));
  t('if', () {
    if (bool.fromEnvironment('a')) return side('then');
    return side('else');
  });
  t('if not', () {
    if (!bool.fromEnvironment('a')) return side('then');
    return side('else');
  });
  t('while', () {
    while (bool.fromEnvironment('a')) {
      side('body');
    }
    return 'after';
  });
  t('and', () => bool.fromEnvironment('a') && x > 0);
  t('and right', () => x > 0 && bool.fromEnvironment('a'));
  t('or', () => bool.fromEnvironment('a') || x > 0);
  t('or right', () => x < 0 || bool.fromEnvironment('a'));
  t('equal', () => bool.fromEnvironment('a') == (x > 0));
  t('if null', () => (bool.fromEnvironment('a') as bool?) ?? true);
  t('argument', () => side(String.fromEnvironment('a')));
  t('list', () => [bool.fromEnvironment('a')]);
  t('interpolated', () => 'v${int.fromEnvironment('a')}');
  t('name evaluated', () => bool.fromEnvironment(side('a')));
  t('name throws', () => bool.fromEnvironment((null as dynamic) as String));
  t('default evaluated', () => int.fromEnvironment('a', defaultValue: side('b').length));
  t('method', () => C().inlined());
  t('call', () => C()(1));
  t('printed', printed);
  t('printed duration', printedDuration);
}
