"""same.py OLD NEW: the + and - lines of two diffs, per file; prints those that only one has."""
import sys,collections
def read(p):
    f=None; d=collections.defaultdict(collections.Counter)
    for l in open(p,encoding='utf-8',errors='surrogateescape'):
        if l.startswith('diff --git'): f=l.split(' b/')[-1].strip(); head=True
        elif l.startswith('@@'): head=False
        elif not head and l[:1] in '+-': d[f][l.rstrip('\n')]+=1
    return d
a,b=read(sys.argv[1]),read(sys.argv[2])
for f in sorted(set(a)|set(b)):
    x,y=a[f]-b[f],b[f]-a[f]
    if x or y:
        print('  ',f,'only old',sum(x.values()),'only new',sum(y.values()))
        if len(sys.argv)>3:
            for l in x: print('     old',l)
            for l in y: print('     new',l)
