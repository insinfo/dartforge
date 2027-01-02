import re
s=open('o2-b.js',encoding='utf-8').read()
i=s.index('L$o2.mod = function'); head,prog=s[:i],s[i:]
M='modulo floorDivide leftShift rightShift toInt floor compareTo clamp abs substring'.split()
def calls(t,f):
    # EXPR[$m](args) where EXPR is a name or a parenthesis
    return re.sub(r'(\w+|\(x - k\))\[\$(%s)\]\(([^()]*)\)'%'|'.join(M),lambda m:f(m[1].strip('()') if m[1][0]=='(' else m[1],m[2],m[3]),t)
cl=lambda m:'JSString' if m=='substring' else 'JSNumber'
c=head+''.join(f'var N${m} = _interceptors.{cl(m)}.prototype[${m}];\n' for m in M)+calls(prog,lambda x,m,a:f'N${m}.call({x}{", "+a if a else ""})')
open('o2-c.js','w',encoding='utf-8').write(c)
# static twins: the text of the methods with `this` as a parameter, and the calls among them direct
a=head.index('_interceptors.JSNumber = class'); b=head.index('\n};\n',a); body=head[a:b]
names={}
tw=''
for m in re.finditer(r'^  (get )?\[(\$[\w$]+)\]\(([^)]*)\) \{\n(.*?)\n  \}(?=\n  (?:get )?\[|\Z)',body,re.S|re.M):
    n='S'+m[2]; names[m[2]]=(n,bool(m[1])); tw+=f'function {n}(this{", "+m[3] if m[3] else ""}) {{\n{m[4]}\n}}\n'
def direct(t,names):
    for k,(n,g) in names.items():
        q=re.escape(k)
        if g: t=re.sub(r'(\$this|\b\w+|\([^()]*(?:\([^()]*\))?[^()]*\))\[%s\]'%q,lambda m:f'{n}({m[1]})',t)
    while True:
        o=t
        t=re.sub(r'(\$this|\b\w+|\([^()]*\)|S\$\w+\([^()]*\))\[(%s)\]\(([^()]*)\)'%'|'.join(re.escape(k) for k,(n,g) in names.items() if not g),lambda m:f'{names[m[2]][0]}({m[1]}{", "+m[3] if m[3] else ""})',t)
        if t==o: return t
tw=re.sub(r'\bthis\b','$this',tw); tws=direct(tw,names)
print(re.findall(r'.*\[\$.*',tws)[:20])
sub='function S$substring($this, start, end = null) {\n  if (start == null) dart.argumentError(start);\n  end = core.RangeError.checkValidRange(start, end, $this.length);\n  return $this.substring(start, end);\n}\n'
st=calls(prog,lambda x,m,a:f'S${m}({x}{", "+a if a else ""})')
open('o2-s.js','w',encoding='utf-8').write(head+tws+sub+st)
# the operators on `this` and on a checked number as JavaScript has them
t=tws
for k,o in (('lessThan','<'),('greaterThan','>'),('lessOrEquals','<='),('greaterOrEquals','>=')):
    t=re.sub(r'(?<!function )S\$%s\(([^(),]+), ([^(),]+)\)'%k,r'(\1 %s \2)'%o,t)
t=t.replace("typeof result === 'number' ? result > 0 : S$greaterThan(result, 0)",'result > 0').replace("typeof result === 'number' ? result > 0 : (result > 0)",'result > 0')
open('o2-t.js','w',encoding='utf-8').write(head+t+sub+st)
u=open('o2-t.js',encoding='utf-8').read(); i=u.index('function S$compareTo')
u=u[:i]+u[i:].replace('  if (other == null) dart.argumentError(other);\n','').replace('  if (b == null) dart.argumentError(b);\n','').replace('  if (lowerLimit == null) dart.argumentError(lowerLimit);\n  if (upperLimit == null) dart.argumentError(upperLimit);\n','')
open('o2-u.js','w',encoding='utf-8').write(u)
j=u.index('L$o2.mod = function'); p=re.sub(r't\$0\.length === t\$2 \|\| _js_helper\.throwConcurrentModificationError\(t\$0\), ','',u[j:])
open('o2-v.js','w',encoding='utf-8').write(u[:j]+p)
# the forms of dart2js for a count that is not negative, and a divisor that is positive
w=(u[:j]+p).replace('S$leftShift(','S$P__interceptors__shlPositive(').replace('S$rightShift(x','S$P__interceptors__shrUnsigned(x').replace('function S$P__interceptors__shlPositive($this, other) {\n  if (other < 0)','function S$leftShift($this, other) {\n  if (other < 0)')
w=w.replace('''  if (S$P__interceptors__isInt32($this, $this) && S$P__interceptors__isInt32($this, other) && !(0 === other) && !(-1 === other)) {''','''  if (($this | 0) === $this && other >= 1) {''')
open('o2-w.js','w',encoding='utf-8').write(w)
