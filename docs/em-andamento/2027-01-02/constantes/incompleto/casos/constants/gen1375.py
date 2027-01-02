import sys
p=sys.argv[1]; s=open(p).read()
def chain(n,first,f,t='',k=30):
    return [f"  const {t}{n}0 = {first};"]+[f"  const {t}{n}{i} = {f(n+str(i-1))};" for i in range(1,k)]
b=["/// Two constants that have one value, by two operations: none is the other.","void oneValue() {",
"  const a = -1;","  const b = a + 0;","  const c = b + 0;",
"  const d = -0.5;","  const e = d + 0;","  const f = e + 0;",
"  const g = 'a\\n$a';","  const h = g + '';","  const i = h + '';",
"  const k = true && !false;","  const l = k || false;","  const m = l || false;",
"  const list = [a, b, c, d, e, f, g, h, i, k, l, m];",
"  print([list, const [c], const [f], const [m]]);",
"  print([",
"    identical(const [a], const [c]),","    identical(const [d], const [f]),",
"    identical(const [g], const [i]),","    identical(const [k], const [m]),",
"    identical(const [topC], const [c]),","    topList,","  ]);","}","",
"/// The other operations, and values that are not plain numbers.","void operations() {"]
b+=chain('same','true',lambda x:f"identical({x}, {x})")
b+=chain('number','same0 ? 1 : 2',lambda x:f"{x} + {x} - {x}",'num ')
b+=chain('text',"'\\n'",lambda x:f"{x} == '' ? {x} : ('${{{x}}}' as String)",'String ')
b+=chain('object','P(1, 2)',lambda x:f"same0 ? {x} : P({x}, {x})",'P ')
b+=chain('flag','same0 is bool',lambda x:f"({x} == {x}) is bool")
b+=["  print(const [same29, number29, text29, flag29]);",
"  print(identical(const [object29], const [P(1, 2)]));","}",""]
b+=["/// Empty ones behind a condition whose type does not say `bool`.","void conditions() {","  const dynamic off = false;"]
b+=["  const few0 = <Object>[];"]+[f"  const few{i} = <Object>[if (off) 0, ...few{i-1}, if (!off) ...few{i-1}];" for i in range(1,2)]
b+=[f"  const few{i} = <Object>[if (off) 0, ...few{i-1}, ...few{i-1}];" for i in range(2,30)]
b+=["  print([","    identical(few29, const <Object>[]),","    identical(topFew29, const <Object>[]),","    identical(const <Object>[...topFew29, 1], const <Object>[1]),","  ]);","}",""]
top=["const topA = -1;","const topB = topA + 0;","const topC = topB + 0;","const topList = [topC];","","const dynamic topOff = false;","const topFew0 = <Object>[];"]
top+=[f"const topFew{i} = <Object>[if (topOff) 0, ...topFew{i-1}, ...topFew{i-1}];" for i in range(1,30)]+[""]
s=s.replace("void numbers() {","\n".join(top)+"\nvoid numbers() {",1)
s=s.replace("void main() {\n","\n".join(b)+"\nvoid main() {\n",1).replace("  leaves();\n}","  leaves();\n  oneValue();\n  operations();\n  conditions();\n}")
open(p,'w').write(s)
