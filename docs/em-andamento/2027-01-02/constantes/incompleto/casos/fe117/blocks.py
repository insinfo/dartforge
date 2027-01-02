# the blocks of crates/emit_js/tests/rejection/cfe_3_6_2.txt from the tables; 3.6.2 and 3.14.5 agree on each line
import json,re
src=open('forms.py').read(); ns={}
exec("W='true ? null : (%s)'\nPLACE={"+src.split("PLACE={")[1].split("\n}\n")[0]+"\n}",ns); PLACE=ns['PLACE']
PRE=src.split("PRE='''")[1].split("'''")[0].rstrip("\n").split("\n")
# the constants for the web and for a native target are the same here
A=json.load(open('w/table.json')); B=json.load(open('w2/table.json'))
skip={'g','p','[?1]','undefinedName','external','void','super.hashCode','this','this.hashCode','-C()','li!','dyn!','C.undefinedName','s.undefinedName',"'a'.undefinedName",'math.pi.undefinedName','int.hashCode','identical<int>(1, 1)','[...?ns]',"[...'a']",'{...dyn}','fin','d.Future<int>','d.Future<int>.value','X(1).xg','X(fin).xg'}
def verdicts(p):
    o=[]
    for T in (A,B):
        if p not in T: continue
        for n,f in enumerate(T['_forms']):
            a,b=[str(n) in T[p][t]["why"] for t in ("3.6.2","3.14.5")]
            w=T[p]["3.14.5"]["why"].get(str(n),"")
            if f in skip and f!='fin' or a!=b or "Undefined name" in w or 'd.' in f and p in('relational','mapkey'): continue
            if "isn't defined" in w or "Member not found" in w: continue
            o.append((f,a))
    return o
base=dict(verdicts('variable'))
some={"1 ~/ 0","'a'.isEmpty","C(dyn)","fn(1)","fin","C.sf","() => 1","[1, 1]","{1, 1}","v = 1","C.plain()","li[0]","s.isEmpty"}
out=[];tot=0
for p in "variable default initializer0 field0 relational local initializer field assert0 super0 creation list annotation enum mapkey constpat".split():
    V=verdicts(p); full=p in("variable","default","initializer0","relational")
    V=[(f,r) for f,r in V if full or f in some or f in base and base[f]!=r and p in("field0","constpat","mapkey") and len(f)<22]
    if not full and p in("initializer","field"): V=[(f,r) for f,r in V if f in some]
    for bad in (False,True):
        L=[PLACE[p](n,f) for n,(f,r) in enumerate(V) if r==bad]
        if not L: continue
        P=[l for l in PRE]
        body=P+L+["void main() {}"]; tot+=len(L)
        if bad: out.append("=== every "+" ".join(str(len(P)+1+i) for i in range(len(L))))
        else: out.append("=== accepted")
        out+=body
open('blocks.txt','w').write("\n".join(out)+"\n"); print(tot,len("\n".join(out)))
