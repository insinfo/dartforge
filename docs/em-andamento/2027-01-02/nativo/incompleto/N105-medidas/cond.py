# writes the program of every form of condition with every form of value
vals=[('local','d'),('getter','o.g'),('call','fd()'),('parenthesized','(d)'),('cast','d as dynamic'),('index','l[0]'),('conditional','c ? d : d'),('null','null as dynamic')]
forms=[('if','if (@) print(1);'),('else if','if (!c) {} else if (@) print(1);'),('while','while (@) {}'),('do','do {} while (@);'),('for','for (; @;) {}'),
('conditional','print(@@ ? 1 : 2);'),('and left','print(@@ && c);'),('and right','print(c && @@);'),('or left','print(@@ || c);'),('or right','print(!c || @@);'),('not','print(!(@));'),
('if of a list','print([if (@) 1]);'),('for of a list','print([for (; @;) 1]);'),('if-case guard','if (o case W() when @) print(1);'),('if-case of a list','print([if (o case W() when @) 1]);'),
('switch guard','switch (o) { case W() when @: print(1); }'),('switch expression guard','print(switch (o) { W() when @ => 1, _ => 2 });')]
out=['''// The position of the error of a condition that is not a `bool`: that of its value.
// @dart=3.6
class W {
  dynamic get g => 1;
}

dynamic fd() => 1;

void t(String name, void Function() f) {
  try {
    f();
  } catch (e, s) {
    final line = RegExp(r'main\\.dart:(\\d+:\\d+)').firstMatch('$s');
    print('$name: $e ${line?[1]}');
  }
}

void main() {
  final dynamic d = 1;
  final o = W();
  final List<dynamic> l = [1];
  final c = DateTime.now().year > 2000;''']
out[0]=out[0].replace('// @dart=3.6\n','')
for fn,f in forms:
  for vn,v in vals:
    x=f.replace('@@','('+v+')' if (' ' in v) else v).replace('@',v)
    out.append("  t('%s, %s', () {\n    %s\n  });"%(fn,vn,x))
out.append('}')
open('target/tmp-native/spec/crates/cli/tests/fixtures/stack_trace_conditions.dart','w').write('\n'.join(out)+'\n')
