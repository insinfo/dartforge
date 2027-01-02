import 'dart:math' as math;
T pick<T extends num>(T a, T b) => a > b ? a : b;
typedef Op = int Function(int, int);
enum ByName { top(math.max), own(pick); const ByName(this.run); final Op run; }
enum Named { top(run: math.max), own(run: pick<int>); const Named({required this.run}); final Op run; }
enum Redirect { top.of(math.min); const Redirect(this.run); const Redirect.of(Op f) : this(f); final Op run; }
class Plain { const Plain(this.run); final Op run; }
const plain = Plain(math.max);
const Op alone = math.max;
String t(String n, Op Function() f) { try { return '$n ${f()(3, 4)}'; } catch (e) { return '$n threw ${e.runtimeType}'; } }
void main() {
  print(t('enum', () => ByName.top.run));
  print(t('enum own', () => ByName.own.run));
  print(t('enum named', () => Named.top.run));
  print(t('enum explicit', () => Named.own.run));
  print(t('enum redirect', () => Redirect.top.run));
  print(t('class', () => plain.run));
  print(t('const', () => alone));
  print(t('new', () => Plain(math.max).run));
}
