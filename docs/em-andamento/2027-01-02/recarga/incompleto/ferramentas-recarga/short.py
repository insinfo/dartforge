import sys,os
rows=[l.strip() for f in sys.argv[3:] for l in open(f) if l.strip()]
a,b=sys.argv[1:3]
def rd(n,t):
    p=f'out/{n}.{t}'
    if not os.path.exists(p): return None
    d=[]
    for l in open(p,errors='replace').read().split('\n'):
        l=l.split('#')[0].rstrip()[:90]
        if l and not l.startswith(('#','[reload]','exit','reload true','  ')): d.append(l)
    return d
ok=0
for n in rows:
    x,y=rd(n,a),rd(n,b)
    if x is None or y is None: print(f'## {n}: not run ({a if x is None else b})'); continue
    k=lambda v:{' '.join(l.split('  ')[0:1]).strip() if '  ' in l else l.split()[0]:l for l in v}
    X,Y=k(x),k(y)
    diff=[(q,X.get(q),Y.get(q)) for q in dict.fromkeys([*X,*Y]) if X.get(q)!=Y.get(q)]
    if not diff: ok+=1; print(f'== {n}'); continue
    print('##',n)
    g={}
    for q,i,j in diff:
        v=lambda s:(s or '-')[len(q):].strip() if s else '-'
        g.setdefault((v(i),v(j)),[]).append(q)
    for (i,j),q in g.items(): print(f'   {",".join(q)}: VM {i} | ours {j}')
print(ok,'equal')
