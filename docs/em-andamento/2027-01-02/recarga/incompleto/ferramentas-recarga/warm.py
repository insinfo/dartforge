# The same edits with the closure, and the members of a class that leaves, already run before the edit.
import re
for n in ['function_gone','function_arity','function_to_getter','function_parameter_type','function_result_type','variable_gone','variable_to_getter','class_gone','class_renamed','field_gone','switch_case_gone','function_default','function_body']:
    for v in (1,2):
        t=open(f'p/{n}_v{v}.dart').read()
        if v==1: t=t.replace("  print('ready ","  closures.first();\n  print('ready ")
        open(f'p/w_{n}_v{v}.dart','w').write(t)
L=[n for n in ['function_gone','function_arity','function_to_getter','function_parameter_type','function_result_type','variable_gone','variable_to_getter','class_gone','class_renamed','field_gone','switch_case_gone','function_default','function_body']]
# A constructor with another signature and another set of fields, called by old text.
import subprocess
exec(open('extra.py').read().split("P={")[0])
P={'constructor_changed':("class F { int b; F(this.b); int sum() => b; }\nF make(int b) => F(b);\nvoid start() { final f = () => F(3).sum(); f(); kept.add(f); kept.add(() => F(3).sum()); }\n","class F { int a; int b; F(this.a, this.b); int sum() => a * 100 + b; }\nObject? fresh() => F(1, 2).sum();\n"),
'constructor_same_call':("class F { int b; F(this.b); int sum() => b; }\nvoid start() { final f = () => F(3).sum(); f(); kept.add(f); kept.add(() => F(3).sum()); }\n","class F { int a = 1; int b; F(this.b); int sum() => a * 100 + b; }\nObject? fresh() => F(2).sum();\n"),
'gone_calls_new':("int inner() => 1;\nint outer() => inner() + 10;\nvoid start() { final f = () => outer(); f(); kept.add(f); }\n","int inner() => 2;\nObject? fresh() => inner();\n"),
}
for n,(a,b) in P.items():
    open(f'p/w_{n}_v1.dart','w').write(H+K+a+V1); open(f'p/w_{n}_v2.dart','w').write(H+K+b+V2); L.append(n)
open('EDITS4','w').write('\n'.join('w_'+n for n in L)+'\n')
