"""cmp.py MAIN NEW [REFERENCE]: the cells where NEW differs from MAIN, with the answer of dart2js, and the counts"""
import sys,collections
def load(f):
    d={};k=None
    for l in open(f):
        l=l.rstrip('\n')
        if l.startswith('## '): k=l[3:]; d[k]=[]
        elif k and l!='END': d[k].append(l)
    return d
a,b=load(sys.argv[1]),load(sys.argv[2]); r=load(sys.argv[3]) if len(sys.argv)>3 else {}
bad=[k for k in a if a[k]!=b.get(k)]; kind=collections.Counter()
for k in bad:
    ref=r.get(k); s='no reference' if ref is None else 'new = dart2js' if b.get(k)==ref else 'main = dart2js' if a[k]==ref else 'three answers'
    kind[s]+=1; print(f"{k} [{s}]\n  main    {' / '.join(a[k])[:260]}\n  new     {' / '.join(b.get(k,['absent']))[:260]}\n  dart2js {' / '.join(ref or [])[:260]}")
print(f'{len(bad)} differences in {len(a)} programs: {dict(kind)}')
if r: print('against dart2js: main differs in %d, new in %d'%(sum(a[k]!=r.get(k) for k in a),sum(b.get(k)!=r.get(k) for k in a)))
