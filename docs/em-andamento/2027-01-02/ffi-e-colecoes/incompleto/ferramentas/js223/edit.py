"""Writes `#["name"]` for `#.name` in the runtime texts whose receiver is always a value of JavaScript: what the world keeps for the others is then measured."""
import re,os,sys
KEEP=set('onListen onResume onCancel moveNext current _hashCode length toString iterator dartIterator'.split())
names=[l.split()[0] for l in open(sys.argv[1]).read().split('\n')[1:] if l]
js=[n for n in names if n not in KEEP]; open('js-only.txt','w').write('\n'.join(sorted(js))+'\n')
base='sdk/lib/'; n=0
def strings(t,i):
    d=0; out=[]
    while i<len(t):
        c=t[i]
        if c in'\'"':
            raw=t[i-1]=='r'; q=t[i:i+3] if t[i:i+3] in("'''",'"""') else c; j=i+len(q)
            while t[j:j+len(q)]!=q: j+=2 if (t[j]=='\\' and not raw) else 1
            if d==1: out.append((i+len(q),j,q))
            i=j+len(q); continue
        if c=='(': d+=1
        elif c==')':
            d-=1
            if d==0: return out
        i+=1
    return out
for d in('_internal/js_dev_runtime','_internal/js_shared'):
    for r,_,fs in os.walk(base+d):
        for f in fs:
            if not f.endswith('.dart'): continue
            p=os.path.join(r,f); t=open(p).read(); E=[]
            for m in re.finditer(r'\bJS(?:<[^(]*>)?\(',t):
                for a,b,q in strings(t,m.end()-1)[1:]:
                    k='"' if q in("'","'''") else "'"
                    for w in re.finditer(r'(?<=#)\.([A-Za-z_]\w*)\b',t[a:b]):
                        if w[1] in js: E.append((a+w.start(),a+w.end(),'[%s%s%s]'%(k,w[1],k)))
            for a,b,x in sorted(set(E),reverse=True): t=t[:a]+x+t[b:]; n+=1
            if E: open(p,'w').write(t)
print('edited',n,'names',len(js))
