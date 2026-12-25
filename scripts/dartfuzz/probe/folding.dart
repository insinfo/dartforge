// UP85: -0 in a text, folded by the compiler or made at run time. Every line has the same number.
int? never = -0;
double? neverDouble = -0.0;
double? neverLarge = 9223372036854775808;
int? changed = -0;
double? changedLarge = 9223372036854775808;
final int fixed = -0;
int f(int a) => -a;
@pragma('dart2js:noInline')
int g(int a) => -a;
void main(List<String> args) {
  if (args.length > 5) changed = 1;
  if (args.length > 5) changedLarge = 1;
  int y = -0, n = 0;
  const c = -0;
  print('never $never');
  print('never double $neverDouble');
  print('never large $neverLarge');
  print('changed $changed');
  print('changed large $changedLarge');
  print('final $fixed');
  print('local $y');
  print('const $c');
  print('literal ${-0}');
  print('negated ${-n}');
  print('multiplied ${n * -1}');
  print('inlined ${f(0)}');
  print('called ${g(0)}');
  print('toString ${y.toString()} ${c.toString()} ${never.toString()} ${changed.toString()}');
  print(never);
  print(c);
  print(y);
}
