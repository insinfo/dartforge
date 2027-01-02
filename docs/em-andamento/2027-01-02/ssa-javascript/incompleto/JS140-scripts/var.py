import re
def n(s,a,b,c=None):
    k=len(re.findall(a,s)); print('   ',k,a[:60]); assert k; return re.sub(a,lambda m:m.expand(b),s)
for k in ('value','mine','own','ready'):
    try: s=open('r_%s.js'%k).read()
    except OSError: continue
    v={}
    F=r'\(t\$T\d+\?\?t\$R\(`\|Y<@>`\)\)\[_is\]\(([\w$]+)\)'
    U=r'\(t\$T\d+\?\?t\$R\(`\|u<@>`\)\)\[_is\]\(([\w$]+)\)'
    v['a']=n(s,F,r'(\1 instanceof async$$_Future)')
    v['b']=n(s,U,r'(typeof \1=="object"&&\g<0>)')
    v['c']=n(n(s,r'\basync\.o\b','Z$$cur'),r'\basync\.c\b','Z$$root')
    m=re.search(r'dart\$\$defineLazy\(async,\{get c\(\)',v['c'])
    v['ab']=n(n(s,F,r'(\1 instanceof async$$_Future)'),U,r'(typeof \1=="object"&&\g<0>)')
    w=re.search(r'async\$\$awaitWithTypeCheck=function\(T,value\)\{[^}]*\}',s); print(w and w[0])
    if w: v['d']=s.replace('async$$awaitWithTypeCheck=function(T,value){return ','async$$awaitWithTypeCheck=function(T,value){return typeof value!="object"?value:'); v['abd']=v['ab'].replace('async$$awaitWithTypeCheck=function(T,value){return ','async$$awaitWithTypeCheck=function(T,value){return typeof value!="object"?value:')
    i=[m.start() for m in re.finditer(r'async\.o\b|async\.c\b|get o\(|get c\(',s)]
    for p in i: print('      ',s[max(0,p-40):p+60])
    for t,x in v.items():
        if t!='c': open('w_%s_%s.js'%(k,t),'w').write(x)
