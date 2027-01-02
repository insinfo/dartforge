import sys,os
rows=[l.strip() for f in ('EDITS','EDITS2') for l in open(f) if l.strip()]
tags=sys.argv[1:] or ['vm36','vm314']
def rd(n,t):
    p=f'out/{n}.{t}'
    return open(p,errors='replace').read().strip().split('\n') if os.path.exists(p) else ['(not run)']
norm=lambda ls:[l.split('#')[0].rstrip()[:150] for l in ls if l and not l.startswith('#') and '[reload]' not in l]
for n in rows:
    a=norm(rd(n,tags[0]))
    print('##',n); print('\n'.join('  '+x for x in a))
    for t in tags[1:]:
        b=norm(rd(n,t))
        if [x for x in a if not x.startswith(('exit','reload'))]!=[x for x in b if not x.startswith(('exit','reload'))]: print('  --',t,'DIFFERS'); print('\n'.join('  | '+x for x in b))
