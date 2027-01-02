"""cells.py MODE...: the lines of each mode that differ from the VM, grouped by cell."""
import sys,glob,os,collections
H=os.path.dirname(os.path.abspath(__file__))
def read(m,f):
    try: L=open(f'{H}/out/{f}.{m}').read().splitlines()
    except OSError: return None,{}
    r=collections.OrderedDict(); cell='';last=None;n=collections.Counter()
    for l in L[1:]:
        if l.startswith('== '): cell=l[3:]; n.clear(); continue
        # A value printed by the member comes before its line.
        k=l.split(':')[0] if ':' in l else ' '.join(l.split()[:2]) if (' type ' in l or ' same ' in l) else None
        if k is None: last=(last or '')+l+' | '; continue
        r[cell,k]=(last or '')+l[len(k):].strip(': '); last=None
    return L[0],r
files=sorted(os.path.basename(f)[:-5] for f in glob.glob(H+'/p/*.dart'))
if sys.argv[1:2]==['-v']: verbose=True; sys.argv.pop(1)
else: verbose=False
for m in sys.argv[1:]:
    tot=collections.Counter()
    for f in files:
        _,v=read('vm',f); e,o=read(m,f)
        if e is None: continue
        bad=collections.defaultdict(list)
        for k in v:
            if o.get(k)!=v[k]: bad[k[0]].append((k[1],v[k],o.get(k)))
        print(f'{m} {f}: {e}, {sum(map(len,bad.values()))} of {len(v)} differ')
        for c,b in bad.items():
            if verbose:
                for x in b: print(f'    {c:10} {x[0]:28} VM {x[1]}   {m} {x[2]}')
            else: print(f'    {c:10} '+', '.join(x[0] for x in b)[:200])
