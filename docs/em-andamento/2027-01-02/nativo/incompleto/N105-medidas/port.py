# The functions of N435 written again, run on the unit test's own rows and on random names.
import re,random
H='0123456789abcdefABCDEF'
hx=lambda s:all(c in H for c in s)
dg=lambda s:all(c in '0123456789' for c in s)
numbered=lambda p,w:p.startswith(w) and p!=w and dg(p[len(w):])
def added(p):
    if numbered(p,'clo'): return 'C'
    if (len(p)==9 and p[0] in 'deq' and hx(p[1:])) or numbered(p,'app') or p in('','async','ent','new'): return 'D'
def part(n):
    return ''.join('_x%02x_'%ord(c) if c=='$' or (c=='_' and re.match(r'x[0-9a-fA-F]{2}[_$]',n[i+1:])) or (i==0 and added(n)) else c for i,c in enumerate(n))
def push(p):
    o='';r=p
    while '_x' in r:
        i=r.index('_x'); o+=r[:i]; d=r[i+2:i+4]
        if len(d)==2 and r[i+4:].startswith('_') and hx(d): o+=chr(int(d,16)); r=r[i+5:]
        else: o+='_'; r=r[i+1:]
    return o+r
def path(s):
    if not s.startswith('df.'): return None
    r=s[3:]; r=r[5:] if r.startswith('late.') else r
    if '.' not in r: return None
    return r.split('.',1)[1].lstrip('.') or None
def fname(s,name=''):
    b='main'+s[9:] if s.startswith('dart_main') else (path(s) or name)
    ps=b.split('$'); n=ps[0]; local=False
    for p in ps[1:]:
        if not local and len(p)>=2 and hx(p[:2]) and chr(int(p[:2],16)) in '#$%&*+-/:<=>[]^|~': n+=chr(int(p[:2],16))+p[2:]; continue
        if dg(p): continue
        a=added(p)
        if a=='D': continue
        n+='.<anonymous closure>' if a=='C' else '.'+push(p)
        local=True
    if n.startswith('ext:'): return n[4:]
    if '.' in n:
        c,m=n.split('.',1)
        if m.startswith('new') and (m[3:]=='' or m[3] in '.:'): return 'new '+c+m[3:].replace(':','.',1)
    return n.replace('.:','.',1)
src=open('target/tmp-native/spec/crates/emit_native/src/llvm/stack_trace.rs').read()
i=src.index('for (symbol, name) in ['); j=src.index('assert_eq!(function(symbol).stack_trace_name(), name);',i)
rows=re.findall(r'\(\s*"([^"]+)",\s*"([^"]+)",?\s*\)',src[i:j]); bad=0
for s,n in rows:
    if fname(s)!=n: bad+=1; print('XX',s,fname(s),n)
i=src.index('for name in [',j); ns=re.findall(r'"([^"]+)"',src[i:src.index('] {',i)])
random.seed(1); ns+=[''.join(random.choice('$_x2459aeqdclonwpt') for _ in range(random.randint(1,11))) for _ in range(200000)]
ns=[n for n in ns if n[0] not in '0123456789' and n!='new']
for n in ns:
    for pre,w in(('df.a$2edart..f','f.'),('df.late.a$2edart.C.x$app1$clo0','C.x.<anonymous closure>.'),('dart_main$clo0','main.<anonymous closure>.')):
        if fname(pre+'$'+part(n)+'$1$e331902f6')!=w+n: bad+=1; print('XX',n,part(n),fname(pre+'$'+part(n))); break
    if bad>10: break
print(len(rows),'rows',len(ns),'names',bad,'wrong')
