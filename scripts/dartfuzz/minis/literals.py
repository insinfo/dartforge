"""literals.py DIR: one program for each literal in each place."""
import os, sys
L = {'inexact': '9007199254740993', 'seed47': '-9223372030412324863', 'exact': '9007199254740992', 'two63': '9223372036854775808', 'neg63': '-9223372036854775808', 'large': '100000000000000000001', 'hex': '0x20000000000001'}
C = {
 'ifnull_none': 'var v = d() ?? L; show(v);', 'ifnull_nonnull': 'final double e = 0.5; var v = e ?? L; show(v);', 'ifnull_double': 'double v = d() ?? L; show(v);', 'ifnull_num': 'num v = d() ?? L; show(v);',
 'ifnull_object': 'Object v = d() ?? L; show(v);', 'ifnull_dynamic': 'dynamic v = d() ?? L; show(v);', 'ifnull_num_left': 'num? n = d(); var v = n ?? L; show(v);',
 'assign_ifnull': 'double? v = d(); v ??= L; show(v);', 'assign_ifnull_num': 'num? v = d(); v ??= L; show(v);',
 'double': 'double v = L; show(v);', 'num': 'num v = L; show(v);', 'conditional': 'var v = b() ? 0.5 : L; show(v);', 'conditional_double': 'double v = b() ? 0.5 : L; show(v);', 'futureor': 'FutureOr<double> v = L; show(v);',
 'list': 'var v = <double>[L]; show(v);', 'argument': 'f(L);', 'operator': 'show(0.5 + L);', 'compare': 'show(0.5 == L);', 'switch': 'show(switch (d()) { null => L, var x => x });',
}
for c, body in C.items():
    for l, t in L.items():
        with open(os.path.join(sys.argv[1], f'lit_{c}__{l}.dart'), 'w') as f:
            f.write("import 'dart:async';\ndouble? d() => null;\nbool b() => false;\nvoid show(Object? v) => print('$v ${v is int} ${v is double}');\nvoid f(double v) => show(v);\nvoid main() { %s }\n" % body.replace('L', t))
