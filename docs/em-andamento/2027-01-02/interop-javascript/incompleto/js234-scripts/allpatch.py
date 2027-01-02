"""simpatch.py DIR: applies the patches of sdk_patches.rs and sdk_patches/v3_14.rs, in order, to the files of both SDKs and says which own patches of 3.14 do not find their text, and how often each patch of a chosen switch does."""
import re,sys
D=sys.argv[1]+'/crates/emit_js/src/'
L={'3.6.2':'$DISK/tools/dart/3.6.2/dart-sdk/lib/','3.14.5':'$DISK/dart-sdk-src/sdk-3.14.5/sdk/lib/'}
def lit(s,i):
    m=re.match(r'r(#*)"',s[i:])
    if m:
        h=m.group(1); j=i+m.end(); k=s.index('"'+h,j); return s[j:k],k+1+len(h)
    assert s[i]=='"'; i+=1; o=[]
    while s[i]!='"':
        if s[i]=='\\':
            c=s[i+1]
            if c=='\n':
                i+=2
                while s[i] in ' \t\n': i+=1
                continue
            if c=='x': o.append(chr(int(s[i+2:i+4],16))); i+=4; continue
            if c=='u': k=s.index('}',i); o.append(chr(int(s[i+3:k],16))); i=k+1; continue
            o.append({'n':'\n','t':'\t','r':'\r','0':'\0'}.get(c,c)); i+=2
        else: o.append(s[i]); i+=1
    return ''.join(o),i+1
def skip(s,i):
    while True:
        m=re.match(r'\s+|//[^\n]*\n',s[i:])
        if not m: return i
        i+=m.end()
def consts(s):
    c={}
    for m in re.finditer(r'const (\w+): (?:&str|Option<&str>) =\s*(Some\()?',s):
        i=skip(s,m.end())
        if s[i] in 'r"': c[m.group(1)]=lit(s,i)[0]
    return c
def table(s,c):
    m=re.search(r'const PATCHES: [^=]*=\s*&\[',s); i=m.end(); out=[]
    while True:
        i=skip(s,i)
        if s[i]==']': return out
        if s[i]==',': i+=1; continue
        assert s[i]=='(',s[i:i+80]; i+=1; f=[]
        while True:
            i=skip(s,i)
            if s[i]==')': i+=1; break
            if s[i]==',': i+=1; continue
            if s.startswith('Some(',i):
                i=skip(s,i+5)
                if s[i] in 'r"': v,i=lit(s,i)
                else:
                    m=re.match(r'[\w:]+',s[i:]); v=c[m.group(0).split('::')[-1]]; i+=m.end()
                i=skip(s,i); assert s[i]==')'; i+=1; f.append(v); continue
            if s.startswith('None',i): i+=4; f.append(None); continue
            if re.match(r'r#*"|"',s[i:]): v,i=lit(s,i); f.append(v); continue
            if s.startswith('concat!(',i):
                i+=8; v=''
                while True:
                    i=skip(s,i)
                    if s[i]==')': i+=1; break
                    if s[i]==',': i+=1; continue
                    m=re.match(r'(\w+)!\(\)',s[i:])
                    if m: i+=m.end(); v+='<'+m.group(1)+'>'; continue
                    x,i=lit(s,i); v+=x
                f.append(v); continue
            m=re.match(r'[\w:]+',s[i:]); f.append(c.get(m.group(0).split('::')[-1],'?'+m.group(0))); i+=m.end()
        assert len(f)==4,f
        out.append(f)
a=open(D+'sdk_patches.rs',encoding='utf-8').read(); b=open(D+'sdk_patches/v3_14.rs',encoding='utf-8').read()
c=consts(a); c.update(consts(b)); A=table(a,c); B=table(b,c)
bad=0
for v,l in L.items():
    T={}
    for n,(sw,f,o,w) in enumerate(A+(B if v=='3.14.5' else [])):
        if o.startswith('?') or f.startswith('?'): print('unresolved',f[:60],o[:40]); continue
        if f not in T:
            try: T[f]=open(l+f,encoding='utf-8').read().replace('\r\n','\n')
            except OSError: T[f]=''
        k=T[f].count(o)
        if k==1: T[f]=T[f].replace(o,w,1)
        if k!=1: print(v,n,sw,f.split('/')[-1],k,repr(o[:80]))
        if sw and any(x in sw for x in sys.argv[2:]): print(v,sw,f.split('/')[-1],k)
print(len(A),len(B),'bad',bad)
